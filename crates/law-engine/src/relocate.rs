use std::collections::BTreeMap;
use std::ops::Range;
use std::path::{Path, PathBuf};
use std::sync::OnceLock;

use ast_grep_language::{LanguageExt, SupportLang};
use law_model::{Edit, Finding, Fix, Profile, RuleId, Safety};
use rayon::prelude::*;

use crate::ancestry::Ancestry;
use crate::digraph::Graph;
use crate::literal::Literal;
use crate::mention::Others;
use crate::source::Syntax;

const IMPORT: &str = "import_statement";
pub(crate) const FROM: &str = "import_from_statement";
const ALIASED: &str = "aliased_import";
pub(crate) const RELATIVE: &str = "relative_import";
const ATTRIBUTE: &str = "attribute";
const IDENTIFIER: &str = "identifier";
const STRING: &str = "string";
const TYPE: &str = "type";
const NAME: &str = "name";
const ALIAS: &str = "alias";
pub(crate) const MODULE: &str = "module_name";
const OBJECT: &str = "object";
const DOT: char = '.';
const QUOTES: [char; 2] = ['"', '\''];
const TRIPLE: [&str; 2] = ["\"\"\"", "'''"];
const PREFIXES: &str = "rRuU";
const CRLF: &str = "\r\n";
const LF: &str = "\n";
const JOINT: &str = "; ";
/// What the line starts with that says a moved module is also named in a file that is not Python.
pub const ALSO: &str = ": also named in ";
const PYTHON: &str = "py";
const PACKAGE: &str = "__init__";
const UNDERSCORE: char = '_';

/// Why a module cannot be moved with every import of it rewritten exactly: the house writes no relative import, and
/// the engine does not guess what one meant.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub(crate) enum Refusal {
    /// A relative import of the module.
    #[error("{}:{line}: a relative import of the module cannot be rewritten", path.display())]
    Relative { path: PathBuf, line: usize },
    /// A relative import inside the module, which means something else one folder deeper.
    #[error("{}:{line}: a relative import in the module changes meaning where it moves", path.display())]
    Within { path: PathBuf, line: usize },
    /// A move that puts a module where a folder of the same name would hide what is under it: `a.py` beside `a/`.
    #[error("{}: a module of the name hides the folder the move makes", path.display())]
    Shadowed { path: PathBuf },
    /// Two moves of one fix that rewrite the same import.
    #[error("{}: the moves rewrite one import twice", path.display())]
    Tangled { path: PathBuf },
    /// A module of the graph that could not be read.
    #[error("{}: unreadable", path.display())]
    Unread { path: PathBuf },
    /// A module no source root names, or whose new place no root names.
    #[error("{}: no dotted name under a source root, before or after the move", path.display())]
    Unnamed { path: PathBuf },
}

/// What reads a file of the project, by its path from the root.
pub(crate) type Reader<'a> = &'a (dyn Fn(&Path) -> Option<String> + Sync);

/// What rewrites the project for a module moved: the import graph, the resolver that built it, what reads a file, the
/// Python files the run saw — every one, whether or not it imports anything of the module, for a string may name it
/// alone — and, where the project is on disk, its root, under which the non-Python files that mention the module are
/// read. The strings and the others are read once, at the first move asked.
pub(crate) struct Relocation<'a> {
    graph: &'a Graph,
    ancestry: &'a Ancestry,
    read: Reader<'a>,
    files: &'a [PathBuf],
    root: Option<&'a Path>,
    literals: OnceLock<Vec<Literal>>,
    others: OnceLock<Others>,
}

/// One module moving.
struct Moving<'a> {
    by: &'a Relocation<'a>,
    from: &'a Path,
    to: &'a Path,
}

/// What is found writing about the module in one file: edits, and the dotted names a plain `import` binds there,
/// which attribute chains and string annotations spell the module by.
#[derive(Default)]
struct Found {
    edits: Vec<(Range<usize>, String)>,
    chains: Vec<(String, String)>,
}

/// An item of a `from` import that names the module: the item, the dotted name it gives, the name it binds.
type Named<'a> = (Syntax<'a>, String, String);

/// Where the modules a rule flags are moved to.
pub(crate) enum Way {
    /// A module over its measure becomes a package, `<dir>/<name>.py` to `<dir>/<name>/<kind>.py`, `<kind>` the kind
    /// of the profile whose home it sits in.
    Package(Vec<Profile>),
    /// A module whose name holds underscores goes into the folders they stand for: `a_b.py` to `a/b.py`.
    Split,
    /// Every module under a folder goes under a sibling folder of that name: `<dir>/<name>/` to
    /// `<dir>/<under>/<name>/`.
    Nest(String),
}

/// A rule whose fix moves modules, where to, and the safety of the fix.
pub(crate) struct Relocating {
    pub(crate) rule: RuleId,
    pub(crate) safety: Safety,
    pub(crate) way: Way,
}

/// The rules that move modules.
pub(crate) struct Relocator {
    rules: Vec<Relocating>,
}

/// A finding whose fix was not made: which, where, and why.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct Refused {
    pub(crate) rule: RuleId,
    pub(crate) safety: Safety,
    pub(crate) path: PathBuf,
    pub(crate) why: Refusal,
}

impl Relocating {
    /// Where a module in a home goes: `<dir>/<name>/<kind>.py`; none when it is already a `<kind>.py` or a package's
    /// `__init__`.
    fn package(profiles: &[Profile], path: &Path) -> Option<PathBuf> {
        let kind = profiles
            .iter()
            .find(|profile| profile.home.iter().any(|glob| glob.matches(path)))?
            .kind
            .as_str();
        let stem = path.file_stem()?.to_str()?;
        (stem != kind && stem != PACKAGE).then(|| path.with_extension("").join(kind).with_extension(PYTHON))
    }

    /// Where a module whose name holds underscores goes, each word a folder but the last; none when a word is empty
    /// (`_private`, `a__b`) or the entry is no module.
    pub(crate) fn split(path: &Path) -> Option<PathBuf> {
        let stem = path.file_stem()?.to_str()?;
        let words: Vec<&str> = stem.split(UNDERSCORE).collect();
        let (last, folders) = words.split_last()?;
        (path.extension().is_some_and(|extension| extension == PYTHON)
            && !folders.is_empty()
            && words.iter().all(|word| !word.is_empty()))
        .then(|| {
            path.parent()
                .unwrap_or_else(|| Path::new(""))
                .join(folders.iter().collect::<PathBuf>())
                .join(last)
                .with_extension(PYTHON)
        })
    }

    /// Every module of the folder at `dir` and where it goes under `under`.
    fn nest(dir: &Path, under: &str, files: &[PathBuf]) -> Vec<(PathBuf, PathBuf)> {
        let parent = dir.parent().unwrap_or_else(|| Path::new(""));
        let name = dir.file_name().unwrap_or_default();
        files
            .iter()
            .filter(|file| file.extension().is_some_and(|extension| extension == PYTHON))
            .filter_map(|file| file.strip_prefix(dir).ok().map(|inside| (file, inside)))
            .map(|(file, inside)| (file.clone(), parent.join(under).join(name).join(inside)))
            .collect()
    }

    /// The modules a finding at `path` moves, and where each goes; none when the entry cannot be moved.
    fn moves(&self, path: &Path, files: &[PathBuf]) -> Vec<(PathBuf, PathBuf)> {
        let one = |to: Option<PathBuf>| to.map(|to| (path.to_owned(), to)).into_iter().collect();
        match &self.way {
            Way::Package(profiles) => one(Self::package(profiles, path)),
            Way::Split => one(Self::split(path)),
            Way::Nest(under) => Self::nest(path, under, files),
        }
    }
}

impl Relocator {
    /// The relocator over the rules that move.
    pub(crate) fn new(rules: Vec<Relocating>) -> Self {
        Self { rules }
    }

    /// Whether no rule moves.
    pub(crate) fn is_empty(&self) -> bool {
        self.rules.is_empty()
    }

    /// Whether any of the findings is one a rule that moves modules found.
    pub(crate) fn wants(&self, findings: &[Finding]) -> bool {
        findings
            .iter()
            .any(|finding| self.rules.iter().any(|rule| rule.rule == finding.rule))
    }

    /// The fix of every finding of a rule that moves, where its module can be moved; those that cannot, refused.
    pub(crate) fn attach(&self, relocation: &Relocation<'_>, findings: &mut [Finding]) -> Vec<Refused> {
        findings
            .iter_mut()
            .filter_map(|finding| {
                let rule = self.rules.iter().find(|rule| rule.rule == finding.rule)?;
                let moves = rule.moves(&finding.path, relocation.files);
                if moves.is_empty() {
                    return None;
                }
                match relocation.moves(&moves) {
                    Ok(edits) => {
                        finding.message.extend(
                            moves
                                .iter()
                                .flat_map(|(from, _)| relocation.mentions(from))
                                .flat_map(|mention| [LF, ALSO].into_iter().map(str::to_owned).chain([mention])),
                        );
                        finding.fix = Some(Fix {
                            safety: rule.safety,
                            edits,
                        });
                        None
                    }
                    Err(why) => Some(Refused {
                        rule: rule.rule.clone(),
                        safety: rule.safety,
                        path: finding.path.clone(),
                        why,
                    }),
                }
            })
            .collect()
    }
}

impl<'a> Relocation<'a> {
    /// The relocation over a graph, its resolver, a reader and the Python files the run saw; `root` is where the
    /// project lies on disk, none for one in memory.
    pub(crate) fn new(
        graph: &'a Graph,
        ancestry: &'a Ancestry,
        read: Reader<'a>,
        files: &'a [PathBuf],
        root: Option<&'a Path>,
    ) -> Self {
        Self {
            graph,
            ancestry,
            read,
            files,
            root,
            literals: OnceLock::new(),
            others: OnceLock::new(),
        }
    }

    fn literals(&self) -> &[Literal] {
        self.literals.get_or_init(|| {
            self.files
                .par_iter()
                .filter_map(|path| (self.read)(path).map(|text| Literal::all(path, &text)))
                .flatten()
                .collect()
        })
    }

    /// The first line of each non-Python file of the project that names the module at `from`, by a dotted name or by
    /// its path: `path:line`.
    pub(crate) fn mentions(&self, from: &Path) -> Vec<String> {
        self.root
            .map(|root| self.others.get_or_init(|| Others::new(root)))
            .map_or_else(Vec::new, |others| others.mentions(&self.ancestry.spellings(from), from))
    }

    /// The folders a move makes that a module of the same name beside them would hide.
    fn shadows(&self, from: &Path, to: &Path) -> Result<(), Refusal> {
        let floor = from.parent().map_or(0, |parent| parent.components().count());
        let shadow = to
            .parent()
            .into_iter()
            .flat_map(Path::ancestors)
            .take_while(|dir| dir.components().count() > floor)
            .map(|dir| dir.with_extension(PYTHON))
            .find(|module| module != from && (self.read)(module).is_some());
        shadow.map_or(Ok(()), |path| Err(Refusal::Shadowed { path }))
    }

    /// The edits of several moves at once: each module's, the replacements pooled and ordered, the moves after them;
    /// none when two moves rewrite the same bytes of a file differently.
    pub(crate) fn moves(&self, moves: &[(PathBuf, PathBuf)]) -> Result<Vec<Edit>, Refusal> {
        let mut replaced: BTreeMap<PathBuf, Vec<(Range<usize>, String)>> = BTreeMap::new();
        let mut renames = Vec::new();
        for (from, to) in moves {
            self.shadows(from, to)?;
            for edit in self.edits(from, to)? {
                match edit {
                    Edit::Replace { path, bytes, text } => replaced.entry(path).or_default().push((bytes, text)),
                    other => renames.push(other),
                }
            }
        }
        let mut edits = Vec::new();
        for (path, mut ones) in replaced {
            ones.sort_by_key(|(bytes, _)| (bytes.start, bytes.end));
            ones.dedup();
            if ones.windows(2).any(|pair| pair[1].0.start < pair[0].0.end) {
                return Err(Refusal::Tangled { path });
            }
            edits.extend(ones.into_iter().map(|(bytes, text)| Edit::Replace {
                path: path.clone(),
                bytes,
                text,
            }));
        }
        edits.extend(renames);
        Ok(edits)
    }

    /// The edits that move the module at `from` to `to` and rewrite, exactly, every import of it in the project and
    /// every string that is its dotted name: the replacements, file by file, then the move.
    pub(crate) fn edits(&self, from: &Path, to: &Path) -> Result<Vec<Edit>, Refusal> {
        let module = self
            .graph
            .at(from)
            .ok_or_else(|| Refusal::Unnamed { path: from.to_owned() })?;
        let moving = Moving { by: self, from, to };
        moving.within()?;
        let nodes = self.graph.nodes();
        let mut found: BTreeMap<PathBuf, Vec<(Range<usize>, String)>> = BTreeMap::new();
        for importer in self.graph.importers(module) {
            let path = &nodes[importer].path;
            found
                .entry(path.clone())
                .or_default()
                .extend(moving.importer(path, nodes[importer].within())?);
        }
        for literal in self.literals() {
            if let Some(edit) = moving.literal(literal)? {
                found.entry(literal.path.clone()).or_default().push(edit);
            }
        }
        let mut edits: Vec<Edit> = found
            .into_iter()
            .flat_map(|(path, mut replaced)| {
                replaced.sort_by_key(|(bytes, _)| (bytes.start, bytes.end));
                replaced.dedup();
                replaced.into_iter().map(move |(bytes, text)| Edit::Replace {
                    path: path.clone(),
                    bytes,
                    text,
                })
            })
            .collect();
        edits.push(Edit::Move {
            from: from.to_owned(),
            to: to.to_owned(),
        });
        Ok(edits)
    }
}

impl Moving<'_> {
    fn text(&self, path: &Path) -> Result<String, Refusal> {
        (self.by.read)(path).ok_or_else(|| Refusal::Unread { path: path.to_owned() })
    }

    fn line(text: &str, at: usize) -> usize {
        text[..at].matches(LF).count() + 1
    }

    fn reaches(&self, module: &str) -> bool {
        self.by
            .ancestry
            .project(module, |path| self.by.graph.at(path).is_some())
            .is_some_and(|path| path == self.from)
    }

    fn rename(&self, written: &str) -> Result<String, Refusal> {
        self.by
            .ancestry
            .respelled(written, self.from, self.to)
            .ok_or_else(|| Refusal::Unnamed {
                path: self.from.to_owned(),
            })
    }

    fn origin(module: &Syntax<'_>) -> String {
        module.text().split_whitespace().collect()
    }

    fn items<'a>(node: &Syntax<'a>) -> Vec<(Syntax<'a>, Syntax<'a>, String)> {
        node.field_children(NAME)
            .filter_map(|item| {
                let (name, binding) = match &*item.kind() {
                    ALIASED => (item.field(NAME)?, item.field(ALIAS)?.text().into_owned()),
                    _ => (item.clone(), item.text().into_owned()),
                };
                Some((item.clone(), name, binding))
            })
            .collect()
    }

    /// The module's own relative imports, which would mean something else one folder deeper.
    fn within(&self) -> Result<(), Refusal> {
        let text = self.text(self.from)?;
        let tree = SupportLang::Python.ast_grep(&text);
        let relative = tree
            .root()
            .dfs()
            .filter(|node| node.kind() == FROM)
            .find(|node| node.field(MODULE).is_some_and(|module| module.kind() == RELATIVE));
        relative.map_or(Ok(()), |node| {
            Err(Refusal::Within {
                path: self.from.to_owned(),
                line: Self::line(&text, node.range().start),
            })
        })
    }

    fn plain(&self, node: &Syntax<'_>, found: &mut Found) -> Result<(), Refusal> {
        for (item, name, _) in Self::items(node) {
            let written: String = name.text().split_whitespace().collect();
            if self.reaches(&written) {
                let renamed = self.rename(&written)?;
                found.edits.push((name.range(), renamed.clone()));
                if item.kind() != ALIASED {
                    found.chains.push((written, renamed));
                }
            }
        }
        Ok(())
    }

    fn separator(text: &str, at: usize) -> String {
        let start = text[..at].rfind(LF).map_or(0, |line| line + 1);
        let prefix = &text[start..at];
        let eol = if text.contains(CRLF) { CRLF } else { LF };
        if prefix.trim().is_empty() {
            format!("{eol}{prefix}")
        } else {
            JOINT.to_owned()
        }
    }

    /// A `from` import that takes the module as a name: it takes it from the new package instead, `from a.b.m import
    /// kind as m`; the statement alone is replaced, one among others splits in two, each name moved leaving it and
    /// the new statement following it.
    fn split(
        &self,
        path: &Path,
        text: &str,
        node: &Syntax<'_>,
        moved: &[Named<'_>],
        found: &mut Found,
    ) -> Result<(), Refusal> {
        let news = moved
            .iter()
            .map(|(_, full, binding)| {
                let renamed = self.rename(full)?;
                let (parent, last) = renamed
                    .rsplit_once(DOT)
                    .ok_or_else(|| Refusal::Unnamed { path: path.to_owned() })?;
                Ok(if last == binding {
                    format!("from {parent} import {last}")
                } else {
                    format!("from {parent} import {last} as {binding}")
                })
            })
            .collect::<Result<Vec<String>, Refusal>>()?;
        let range = node.range();
        let separator = Self::separator(text, range.start);
        let ranges: Vec<Range<usize>> = Self::items(node).iter().map(|(item, ..)| item.range()).collect();
        if moved.len() == ranges.len() {
            found.edits.push((range, news.join(&separator)));
            return Ok(());
        }
        let gone = |at: usize| moved.iter().any(|(item, ..)| item.range() == ranges[at]);
        let last = (0..ranges.len()).rev().find(|&at| !gone(at)).unwrap_or_default();
        for at in (0..last).filter(|&at| gone(at)) {
            found
                .edits
                .push((ranges[at].start..ranges[at + 1].start, String::new()));
        }
        if let Some(end) = ranges.last().filter(|_| last + 1 < ranges.len()) {
            found.edits.push((ranges[last].end..end.end, String::new()));
        }
        found
            .edits
            .push((range.end..range.end, format!("{separator}{}", news.join(&separator))));
        Ok(())
    }

    fn from(&self, path: &Path, text: &str, within: &str, node: &Syntax<'_>, found: &mut Found) -> Result<(), Refusal> {
        let Some(module) = node.field(MODULE) else {
            return Ok(());
        };
        let Some(base) = Ancestry::anchored(within, &Self::origin(&module)) else {
            return Ok(());
        };
        let moved: Vec<Named<'_>> = Self::items(node)
            .into_iter()
            .map(|(item, name, binding)| {
                let name = name.text().into_owned();
                let full = if base.is_empty() {
                    name
                } else {
                    format!("{base}{DOT}{name}")
                };
                (item, full, binding)
            })
            .filter(|(_, full, _)| self.reaches(full))
            .collect();
        let whole = self.reaches(&base);
        if module.kind() == RELATIVE && (whole || !moved.is_empty()) {
            return Err(Refusal::Relative {
                path: path.to_owned(),
                line: Self::line(text, node.range().start),
            });
        }
        if whole {
            found.edits.push((module.range(), self.rename(&base)?));
            Ok(())
        } else if moved.is_empty() {
            Ok(())
        } else {
            self.split(path, text, node, &moved, found)
        }
    }

    fn spelled(node: &Syntax<'_>) -> Option<String> {
        match &*node.kind() {
            IDENTIFIER => Some(node.text().into_owned()),
            ATTRIBUTE => {
                let object = Self::spelled(&node.field(OBJECT)?)?;
                Some(format!("{object}{DOT}{}", node.field(ATTRIBUTE)?.text()))
            }
            _ => None,
        }
    }

    fn chained(node: &Syntax<'_>, chains: &[(String, String)], found: &mut Found) {
        let whole = Self::spelled(node);
        let object = node.field(OBJECT).filter(|object| object.kind() == IDENTIFIER);
        found.edits.extend(chains.iter().filter_map(|(written, renamed)| {
            let bytes = match (&whole, &object) {
                (Some(name), _) if name == written => Some(node.range()),
                (_, Some(object)) if !written.contains(DOT) && object.text() == written.as_str() => {
                    Some(object.range())
                }
                _ => None,
            };
            bytes.map(|bytes| (bytes, renamed.clone()))
        }));
    }

    /// A string annotation, its dotted names that begin with a name a plain `import` bound rewritten.
    fn quoted(node: &Syntax<'_>, chains: &[(String, String)], found: &mut Found) {
        let text = node.text();
        let Some(open) = text.find(QUOTES) else {
            return;
        };
        if !text[..open].chars().all(|letter| PREFIXES.contains(letter)) {
            return;
        }
        let width = if TRIPLE.iter().any(|triple| text[open..].starts_with(triple)) {
            3
        } else {
            1
        };
        let start = open + width;
        let Some(inside) = text.get(start..text.len().saturating_sub(width).max(start)) else {
            return;
        };
        let base = node.range().start + start;
        let mut at = 0;
        while at < inside.len() {
            let rest = &inside[at..];
            let run = rest
                .find(|letter: char| !(letter.is_alphanumeric() || letter == '_' || letter == DOT))
                .unwrap_or(rest.len());
            let token = &rest[..run];
            let spelled = chains.iter().find(|(written, _)| {
                token
                    .strip_prefix(written.as_str())
                    .is_some_and(|tail| tail.is_empty() || tail.starts_with(DOT))
            });
            if let Some((written, renamed)) = spelled {
                found
                    .edits
                    .push((base + at..base + at + written.len(), renamed.clone()));
            }
            at += if run == 0 {
                rest.chars().next().map_or(1, char::len_utf8)
            } else {
                run
            };
        }
    }

    /// The edits in one importer: its import statements, then the attribute chains and annotation strings that spell
    /// by a name a plain `import` of the module bound.
    fn importer(&self, path: &Path, within: &str) -> Result<Vec<(Range<usize>, String)>, Refusal> {
        let text = self.text(path)?;
        let tree = SupportLang::Python.ast_grep(&text);
        let root = tree.root();
        let mut found = Found::default();
        for node in root.dfs() {
            match &*node.kind() {
                IMPORT => self.plain(&node, &mut found)?,
                FROM => self.from(path, &text, within, &node, &mut found)?,
                _ => {}
            }
        }
        let mut chains = std::mem::take(&mut found.chains);
        chains.sort();
        chains.dedup();
        if !chains.is_empty() {
            for node in root.dfs() {
                match &*node.kind() {
                    ATTRIBUTE => Self::chained(&node, &chains, &mut found),
                    STRING if node.ancestors().any(|above| above.kind() == TYPE) => {
                        Self::quoted(&node, &chains, &mut found);
                    }
                    _ => {}
                }
            }
        }
        Ok(found.edits)
    }

    /// A string literal whose whole value is the module's dotted name, or that name followed by a dotted tail of
    /// identifiers: the name replaced, the tail kept. A name of one segment is never taken for one: `"cache"` is a
    /// word, not a path.
    fn literal(&self, literal: &Literal) -> Result<Option<(Range<usize>, String)>, Refusal> {
        let ends = literal
            .value
            .match_indices(DOT)
            .map(|(at, _)| at)
            .chain([literal.value.len()]);
        ends.map(|end| &literal.value[..end])
            .find(|name| name.contains(DOT) && self.reaches(name))
            .map(|name| {
                let start = literal.bytes.start;
                Ok((start..start + name.len(), self.rename(name)?))
            })
            .transpose()
    }
}
