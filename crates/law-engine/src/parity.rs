use std::collections::BTreeSet;
use std::path::{Path, PathBuf};
use std::sync::Arc;

use ast_grep_language::{LanguageExt, SupportLang};
use law_model::{Of, ParitySpec, Rule};

use crate::engine::{FileEngine, Sink};
use crate::fault::Fault;
use crate::listing::Listing;
use crate::outline::{Binding, Class, Outline};
use crate::scope::ScopeMatcher;
use crate::source::Source;
use crate::walk::PYTHON;

const DUNDER: &str = "__";
const INIT: &str = "__init__";
const BESIDE: &str = "module beside it";
const MIRRORED: &str = "module of the tree it mirrors";
const STEMMED: &str = "module of the layer it stands for";
const MODELS: &str = "models";
const MAPPINGS: [&str; 4] = ["Mapping", "MutableMapping", "dict", "MappingProxyType"];

/// What a judgment carries down the sub-branches: the file's outline, the listing the entries come from, and the
/// classes already on the way down.
struct Walk<'a, 'b> {
    outline: &'a Outline,
    listing: &'a Listing<'b>,
    seen: Vec<String>,
}

/// A `parity` rule with its scope: the files that declare names.
pub struct ParityRule {
    rule: Rule,
    scope: ScopeMatcher,
    spec: ParitySpec,
}

/// The `parity` engine: the names each declaring file's classes hold against the modules beside the file, or the files
/// of a glob, listed once per judged file.
pub struct ParityEngine {
    rules: Vec<ParityRule>,
    root: PathBuf,
}

impl ParityRule {
    fn here(path: &Path) -> &Path {
        path.parent().unwrap_or_else(|| Path::new(""))
    }

    fn dir(path: &Path) -> &str {
        Self::here(path)
            .file_name()
            .and_then(|name| name.to_str())
            .unwrap_or_default()
    }

    fn stem(path: &Path) -> &str {
        path.file_stem().and_then(|stem| stem.to_str()).unwrap_or_default()
    }

    /// The directory a file under `src/<pkg>/models/` mirrors: the same path with `models` taken out; a file
    /// elsewhere mirrors its own directory.
    fn mirrored(path: &Path) -> PathBuf {
        let parts: Vec<_> = Self::here(path).components().collect();
        parts
            .iter()
            .enumerate()
            .filter(|(at, part)| !(*at == 2 && part.as_os_str() == MODELS))
            .map(|(_, part)| part.as_os_str())
            .collect()
    }

    /// The directory a file `src/<pkg>/<dir>/<stem>.py` stands for: `src/<pkg>/<stem>/`.
    fn layer(path: &Path) -> PathBuf {
        path.components()
            .take(2)
            .map(std::path::Component::as_os_str)
            .chain(std::iter::once(path.file_stem().unwrap_or_default()))
            .collect()
    }

    fn named(dir: &Path, path: &Path, files: &[PathBuf], own: bool) -> BTreeSet<String> {
        let own = own.then(|| path.file_stem()).flatten();
        files
            .iter()
            .filter(|file| file.extension().is_some_and(|extension| extension == PYTHON))
            .filter_map(|file| {
                let mut parts = file.strip_prefix(dir).ok()?.components();
                let first = parts.next()?.as_os_str();
                let entry = if parts.next().is_some() {
                    first
                } else {
                    Path::new(first).file_stem()?
                };
                entry.to_str().map(str::to_owned)
            })
            .filter(|entry| entry != INIT && own.is_none_or(|own| entry.as_str() != own))
            .collect()
    }

    fn entries(&self, path: &Path, listing: &Listing<'_>, faults: &mut Vec<Fault>) -> BTreeSet<String> {
        let spec = &self.spec.entries;
        let mut found = match &spec.glob {
            Some(glob) => listing
                .files(&Listing::prefix(glob.as_str()), faults)
                .iter()
                .filter(|file| glob.matches(file))
                .filter_map(|file| file.file_stem().and_then(|stem| stem.to_str()).map(str::to_owned))
                .collect(),
            None if spec.stem => {
                let dir = Self::layer(path);
                Self::named(&dir, path, &listing.files(&dir, faults), false)
            }
            None if spec.mirror => {
                let dir = Self::mirrored(path);
                Self::named(&dir, path, &listing.files(&dir, faults), false)
            }
            None => Self::named(Self::here(path), path, &listing.files(Self::here(path), faults), true),
        };
        found.retain(|entry| !spec.exclude.contains(entry));
        found
    }

    /// The words of an annotation: its names, dotted ones whole.
    fn words(annotation: Option<&str>) -> impl Iterator<Item = &str> {
        annotation
            .unwrap_or_default()
            .split(|char: char| !(char.is_alphanumeric() || char == '_' || char == '.'))
            .filter(|word| !word.is_empty())
    }

    /// An annotation without the keys of its mappings: a mapping (by its last dotted segment) is judged by its values,
    /// the first type argument being an index, never a branch; nested mappings recurse.
    fn valued(annotation: &str) -> String {
        let mut out = String::new();
        let mut rest = annotation;
        while let Some(open) = rest.find('[') {
            let (head, tail) = rest.split_at(open);
            let name = head
                .rsplit(|char: char| !(char.is_alphanumeric() || char == '_' || char == '.'))
                .next()
                .unwrap_or_default();
            let (inner, after) = Self::bracketed(tail);
            let keyed = MAPPINGS.contains(&name.rsplit('.').next().unwrap_or_default());
            let args = if keyed {
                Self::comma(inner).map_or(inner, |at| &inner[at + 1..])
            } else {
                inner
            };
            out.push_str(head);
            out.push('[');
            out.push_str(&Self::valued(args));
            out.push(']');
            rest = after;
        }
        out.push_str(rest);
        out
    }

    /// The text inside the bracket `tail` opens, and what follows its closing; an unclosed one runs to the end.
    fn bracketed(tail: &str) -> (&str, &str) {
        let mut depth = 0usize;
        let close = tail.char_indices().find(|&(_, char)| {
            depth = match char {
                '[' => depth + 1,
                ']' => depth.saturating_sub(1),
                _ => depth,
            };
            depth == 0
        });
        close.map_or((&tail[1..], ""), |(at, _)| (&tail[1..at], &tail[at + 1..]))
    }

    /// The first comma of an argument list that is not inside a nested bracket.
    fn comma(args: &str) -> Option<usize> {
        let mut depth = 0usize;
        args.char_indices().find_map(|(at, char)| {
            depth = match char {
                '[' => depth + 1,
                ']' => depth.saturating_sub(1),
                _ => depth,
            };
            (char == ',' && depth == 0).then_some(at)
        })
    }

    /// The class of the same file an annotation names, if any.
    fn local<'a>(outline: &'a Outline, annotation: Option<&str>) -> Option<&'a Arc<Class>> {
        Self::words(annotation).find_map(|word| outline.classes.get(word))
    }

    /// Whether an attribute is lent: its annotation names a class imported from outside the project's package (a
    /// dependency's entity built at the root), and none of the package's own; or a class of the same file, not empty,
    /// whose every attribute is itself lent (a category a dependency provides whole). A lent attribute stands for
    /// nothing of ours, so no module is owed for it. A mapping is judged by its values alone (`valued`): its key is an
    /// index, so a project's own enum there makes no branch.
    fn lent(outline: &Outline, annotation: Option<&str>, seen: &mut Vec<String>) -> bool {
        let judged = annotation.map(Self::valued);
        let annotation = judged.as_deref();
        let package = outline
            .path
            .components()
            .nth(1)
            .and_then(|part| part.as_os_str().to_str())
            .unwrap_or_default();
        let origins: Vec<&str> = Self::words(annotation)
            .filter_map(|word| word.split('.').next())
            .filter_map(|head| outline.imports.get(head).map(String::as_str))
            .collect();
        let foreign =
            |module: &&str| !module.starts_with('.') && module.split('.').next().is_some_and(|top| top != package);
        (!origins.is_empty() && origins.iter().all(foreign))
            || Self::local(outline, annotation).is_some_and(|class| Self::whole(outline, class, seen))
    }

    /// Whether every attribute of a local class is lent, and it has one. `seen` breaks a class that holds itself.
    fn whole(outline: &Outline, class: &Class, seen: &mut Vec<String>) -> bool {
        let held = class
            .bindings
            .iter()
            .filter(|binding| !Self::dunder(&binding.name))
            .count();
        let fresh = !seen.contains(&class.name);
        fresh && held > 0 && {
            seen.push(class.name.clone());
            let all = class
                .bindings
                .iter()
                .filter(|binding| !Self::dunder(&binding.name))
                .all(|binding| Self::lent(outline, binding.annotation.as_deref(), seen));
            seen.pop();
            all
        }
    }

    fn dunder(name: &str) -> bool {
        name.starts_with(DUNDER) && name.ends_with(DUNDER)
    }

    fn names<'a>(&self, outline: &Outline, class: &'a Class) -> Vec<&'a Binding> {
        let valued = self.spec.names.of == Of::Members;
        let attributes = self.spec.names.of == Of::Attributes;
        class
            .bindings
            .iter()
            .filter(|binding| !Self::dunder(&binding.name))
            .filter(|binding| !(attributes && Self::lent(outline, binding.annotation.as_deref(), &mut Vec::new())))
            .filter(|binding| binding.valued || !valued)
            .collect()
    }

    fn key(&self, name: &str) -> String {
        match self.spec.names.of {
            Of::Attributes => name.to_owned(),
            Of::Members => name.to_lowercase(),
        }
    }

    /// The entries of a sub-branch: the modules and packages of `dir`, the rule's exclusions left out.
    fn below(&self, dir: &Path, path: &Path, listing: &Listing<'_>, faults: &mut Vec<Fault>) -> BTreeSet<String> {
        let mut found = Self::named(dir, path, &listing.files(dir, faults), false);
        found.retain(|entry| !self.spec.entries.exclude.contains(entry));
        found
    }

    /// A class judged against the entries given; in stem mode, an attribute naming an entry and typed by a class
    /// of the same file is a sub-branch, judged against the entry's own folder under `dir`, and so on down.
    fn judged(&self, walk: &mut Walk<'_, '_>, class: &Class, entries: &BTreeSet<String>, dir: &Path, sink: &mut Sink) {
        let outline = walk.outline;
        let path = outline.path.as_path();
        let relation = self.spec.relation;
        let names = self.names(outline, class);
        let held: BTreeSet<String> = names.iter().map(|binding| self.key(&binding.name)).collect();
        let target = self.spec.entries.glob.as_ref().map_or_else(
            || {
                match (self.spec.entries.stem, self.spec.entries.mirror) {
                    (true, _) => STEMMED,
                    (false, true) => MIRRORED,
                    (false, false) => BESIDE,
                }
                .to_owned()
            },
            |glob| format!("file of {}", glob.as_str()),
        );
        if relation.names() {
            names
                .iter()
                .filter(|binding| !entries.contains(&self.key(&binding.name)))
                .for_each(|binding| {
                    let detail = format!("{} names no {target}", binding.name);
                    sink.report(&self.rule, path, binding.span.clone(), Some(&detail), None);
                });
        }
        if relation.entries() {
            entries.iter().filter(|entry| !held.contains(*entry)).for_each(|entry| {
                let detail = format!("{} has no {} for {entry}", class.name, self.spec.names.of.singular());
                sink.report(&self.rule, path, class.span.clone(), Some(&detail), None);
            });
        }
        if self.spec.entries.stem {
            names
                .iter()
                .filter(|binding| entries.contains(&binding.name))
                .filter_map(|binding| {
                    let sub = Self::local(outline, binding.annotation.as_deref())?;
                    Some((sub, dir.join(&binding.name)))
                })
                .for_each(|(sub, below)| {
                    // ### A class that holds itself would descend forever.
                    if !walk.seen.contains(&sub.name) {
                        let inner = self.below(&below, path, walk.listing, &mut sink.faults);
                        walk.seen.push(sub.name.clone());
                        self.judged(walk, sub, &inner, &below, sink);
                        walk.seen.pop();
                    }
                });
        }
    }

    fn file(&self, outline: &Outline, classes: &[&Arc<Class>], listing: &Listing<'_>, sink: &mut Sink) {
        let path = outline.path.as_path();
        let name = self.spec.names.class.of(Self::dir(path), Self::stem(path));
        let mut judged = classes
            .iter()
            .filter(|class| class.name.eq_ignore_ascii_case(&name))
            .peekable();
        if judged.peek().is_none() {
            let detail = format!("no class named {name}");
            sink.report(&self.rule, path, Sink::origin(), Some(&detail), None);
        }
        judged.for_each(|class| {
            let entries = self.entries(path, listing, &mut sink.faults);
            let dir = Self::layer(path);
            let mut walk = Walk {
                outline,
                listing,
                seen: vec![class.name.clone()],
            };
            self.judged(&mut walk, class, &entries, &dir, sink);
        });
    }

    /// A rule judging the names of the classes of every file in its scope.
    #[must_use]
    pub fn new(rule: &Rule, spec: &ParitySpec, scope: ScopeMatcher) -> Self {
        Self {
            rule: rule.clone(),
            scope,
            spec: spec.clone(),
        }
    }
}

impl ParityEngine {
    fn declared(outline: &Outline) -> Vec<&Arc<Class>> {
        outline
            .every
            .iter()
            .filter(|class| {
                outline
                    .classes
                    .get(&class.name)
                    .is_some_and(|own| Arc::ptr_eq(own, class))
            })
            .collect()
    }

    fn judge(&self, outline: &Outline, listing: &Listing<'_>, sink: &mut Sink) {
        let classes = Self::declared(outline);
        self.rules
            .iter()
            .filter(|rule| rule.scope.admits(&outline.path))
            .for_each(|rule| rule.file(outline, &classes, listing, sink));
    }

    /// The engine over its rules, its entries listed from the project root handed in.
    #[must_use]
    pub fn new(rules: Vec<ParityRule>, root: PathBuf) -> Self {
        Self { rules, root }
    }

    /// The findings of its rules over the files of one case, each a path and its text, listed among themselves only.
    pub fn case(&self, files: &[(&Path, &str)], sink: &mut Sink) {
        let paths: Vec<PathBuf> = files.iter().map(|(path, _)| (*path).to_owned()).collect();
        let listing = Listing::Case(&paths);
        files
            .iter()
            .filter(|(path, _)| self.admits(path))
            .for_each(|(path, text)| {
                let tree = SupportLang::Python.ast_grep(text);
                self.judge(&Outline::new(path, &tree.root()), &listing, sink);
            });
    }
}

impl FileEngine for ParityEngine {
    fn admits(&self, path: &Path) -> bool {
        self.rules.iter().any(|rule| rule.scope.admits(path))
    }

    fn check(&self, source: &Source<'_>, sink: &mut Sink) {
        self.judge(
            &Outline::new(source.path, &source.root.root()),
            &Listing::Disk(&self.root),
            sink,
        );
    }
}
