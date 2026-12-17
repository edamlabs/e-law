use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::path::{Component, Path, PathBuf};

use law_model::{Language, Layout, LayoutAspect, LayoutSpec, Position, Rule, Span};

use crate::engine::{FileEngine, Sink};
use crate::scope::ScopeMatcher;
use crate::source::{Source, Syntax};

const SRC: &str = "src";
const MOD: &str = "mod";
const CRATE: &str = "crate";
const ANY: &str = "*";
const USE: &str = "use_declaration";
const ARGUMENT: &str = "argument";
const PATH: &str = "path";
const NAME: &str = "name";
const LIST: &str = "list";
const SCOPED: &str = "scoped_identifier";
const LISTED: &str = "scoped_use_list";
const USES: &str = "use_list";
const ALIASED: &str = "use_as_clause";
const WILDCARD: &str = "use_wildcard";
const SELF: &str = "self";
const MANIFEST: &str = "Cargo.toml";
const PACKAGE: &str = "package";
const NAME_KEY: &str = "name";
const DEPENDENCIES: [&str; 2] = ["dependencies", "build-dependencies"];

/// A `layout` rule with its scope.
#[derive(Clone)]
pub struct LayoutRule {
    rule: Rule,
    aspect: LayoutAspect,
    scope: ScopeMatcher,
}

/// The `layout` engine: the crates a project's layouts name, each file judged by where it sits in its crate's `src/`
/// — a top-level module the layout does not declare, a `use crate::<module>` its import table does not allow.
pub struct LayoutEngine {
    rules: Vec<LayoutRule>,
    layouts: BTreeMap<String, Layout>,
}

/// Where a file sits in a crate a layout names: the layout's name, and the path below the crate's `src/`.
struct Seat<'a> {
    layout: (&'a str, &'a Layout),
    rest: &'a Path,
}

impl LayoutRule {
    /// A rule judging one aspect of the crates of the layouts handed to the engine.
    #[must_use]
    pub fn new(rule: &Rule, spec: &LayoutSpec, scope: ScopeMatcher) -> Self {
        Self {
            rule: rule.clone(),
            aspect: spec.aspect,
            scope,
        }
    }
}

impl<'a> Seat<'a> {
    /// The layout whose crate holds the path, when one does: a `src/` directly below a directory the glob names.
    fn of(layouts: &'a BTreeMap<String, Layout>, path: &'a Path) -> Option<Self> {
        layouts.iter().find_map(|(name, layout)| {
            path.ancestors()
                .skip(1)
                .find(|dir| {
                    dir.file_name().is_some_and(|last| last == SRC)
                        && dir.parent().is_some_and(|krate| layout.crates.matches(krate))
                })
                .and_then(|src| path.strip_prefix(src).ok())
                .map(|rest| Self {
                    layout: (name.as_str(), layout),
                    rest,
                })
        })
    }

    /// The top-level module the file belongs to: `x` for `x.rs` and for everything below `x/`.
    fn module(&self) -> Option<String> {
        let first = self.rest.components().find_map(|part| match part {
            Component::Normal(name) => Some(Path::new(name)),
            _ => None,
        })?;
        first.file_stem().map(|stem| stem.to_string_lossy().into_owned())
    }

    /// Whether the file is the entry of its module — `x.rs` or `x/mod.rs` — which is where the module is declared.
    fn entry(&self) -> bool {
        let parts = self.rest.components().count();
        parts == 1 || (parts == 2 && self.rest.file_stem().is_some_and(|stem| stem == MOD))
    }
}

impl LayoutEngine {
    /// The engine over its rules and the layouts of the project.
    #[must_use]
    pub fn new(rules: Vec<LayoutRule>, layouts: BTreeMap<String, Layout>) -> Self {
        Self { rules, layouts }
    }

    /// The segments of a `use` path, from its leftmost one, up to the list it ends in, if any.
    fn chain(node: &Syntax<'_>) -> Vec<String> {
        match node.kind().as_ref() {
            SCOPED => node
                .field(PATH)
                .map(|path| Self::chain(&path))
                .into_iter()
                .flatten()
                .chain(node.field(NAME).map(|name| name.text().into_owned()))
                .collect(),
            LISTED | ALIASED => node.field(PATH).map(|path| Self::chain(&path)).unwrap_or_default(),
            WILDCARD => node
                .children()
                .find(Syntax::is_named)
                .map(|inner| Self::chain(&inner))
                .unwrap_or_default(),
            _ => vec![node.text().into_owned()],
        }
    }

    /// The modules of the crate a `use` argument reads, each with the node that reads it.
    fn heads<'n>(node: &Syntax<'n>, out: &mut Vec<(String, Syntax<'n>)>) {
        let chain = Self::chain(node);
        match (chain.first().map(String::as_str), node.kind().as_ref()) {
            (Some(CRATE), _) if chain.len() > 1 => out.push((chain[1].clone(), node.clone())),
            (Some(CRATE), LISTED) => node
                .field(LIST)
                .into_iter()
                .flat_map(|list| list.children().filter(Syntax::is_named).collect::<Vec<_>>())
                .for_each(|item| {
                    let head = Self::chain(&item).into_iter().next();
                    out.extend(head.filter(|head| head != SELF).map(|head| (head, item.clone())));
                }),
            (_, USES) => node
                .children()
                .filter(Syntax::is_named)
                .for_each(|item| Self::heads(&item, out)),
            _ => {}
        }
    }

    fn modules(rule: &LayoutRule, seat: &Seat<'_>, source: &Source<'_>, sink: &mut Sink) {
        let (name, layout) = seat.layout;
        let found = seat
            .module()
            .filter(|_| !layout.modules.is_empty())
            .filter(|module| seat.entry() && !layout.modules.contains(module));
        if let Some(module) = found {
            let detail = format!(
                "`{module}` is no top-level module of layout `{name}`, which holds {}",
                layout.modules.join(", ")
            );
            sink.report(&rule.rule, source.path, Sink::origin(), Some(&detail), None);
        }
    }

    fn imports(rule: &LayoutRule, seat: &Seat<'_>, source: &Source<'_>, sink: &mut Sink) {
        let (name, layout) = seat.layout;
        let Some(module) = seat.module() else { return };
        let Some(allowed) = layout.imports.get(&module) else {
            return;
        };
        if allowed.iter().any(|reads| reads == ANY) {
            return;
        }
        let mut reads = Vec::new();
        source
            .root
            .root()
            .dfs()
            .filter(|node| node.kind() == USE)
            .filter_map(|node| node.field(ARGUMENT))
            .for_each(|argument| Self::heads(&argument, &mut reads));
        reads
            .into_iter()
            .filter(|(head, _)| *head != module && layout.modules.contains(head) && !allowed.contains(head))
            .for_each(|(head, node)| {
                let detail = format!(
                    "`{module}` reads `crate::{head}`, which its row of layout `{name}` does not allow: {}",
                    if allowed.is_empty() {
                        "it reads nothing of the crate".to_owned()
                    } else {
                        format!("it reads {}", allowed.join(", "))
                    }
                );
                sink.report(&rule.rule, source.path, Source::span(&node), Some(&detail), None);
            });
    }
}

impl LayoutEngine {
    /// The package name of a manifest, from its text.
    fn package(text: &str) -> Option<String> {
        text.parse::<toml::Table>()
            .ok()?
            .get(PACKAGE)?
            .get(NAME_KEY)?
            .as_str()
            .map(str::to_owned)
    }

    /// The crates a manifest depends on, by the name each is declared under, with the line it is declared on.
    fn dependencies(text: &str) -> Vec<(String, u32)> {
        let table = text.parse::<toml::Table>().unwrap_or_default();
        DEPENDENCIES
            .iter()
            .filter_map(|section| table.get(*section)?.as_table())
            .flat_map(|section| section.keys())
            .map(|name| {
                let line = text
                    .lines()
                    .position(|line| line.trim_start().starts_with(name.as_str()))
                    .map_or(1, |row| u32::try_from(row + 1).unwrap_or(1));
                (name.clone(), line)
            })
            .collect()
    }

    fn at(line: u32) -> Span {
        let start = Position { line, column: 1 };
        Span {
            start,
            end: start,
            bytes: 0..0,
        }
    }

    /// The findings of the rules that judge the project whole — the modules every crate of a layout must have, the
    /// crates its manifest may depend on — over the directories and Rust files of a walk, each from the root.
    pub fn crates(&self, root: &Path, dirs: &[PathBuf], files: &[PathBuf], sink: &mut Sink) {
        let manifests: BTreeMap<&PathBuf, String> = dirs
            .iter()
            .filter_map(|dir| {
                fs::read_to_string(root.join(dir).join(MANIFEST))
                    .ok()
                    .map(|text| (dir, text))
            })
            .collect();
        let names: BTreeSet<String> = manifests.values().filter_map(|text| Self::package(text)).collect();
        let held: BTreeSet<&Path> = files.iter().map(PathBuf::as_path).collect();
        for rule in self.rules.iter().filter(|rule| rule.aspect.whole()) {
            for (name, layout) in &self.layouts {
                for (dir, text) in manifests.iter().filter(|(dir, _)| layout.crates.matches(dir)) {
                    let manifest = dir.join(MANIFEST);
                    if !rule.scope.admits(&manifest) {
                        continue;
                    }
                    let own = Self::package(text);
                    match rule.aspect {
                        LayoutAspect::Required => layout
                            .required
                            .iter()
                            .filter(|module| {
                                let src = dir.join(SRC);
                                !held.contains(src.join(format!("{module}.rs")).as_path())
                                    && !held.contains(src.join(module).join("mod.rs").as_path())
                            })
                            .for_each(|module| {
                                let detail = format!("`{module}` is required of every crate of layout `{name}`, and this one has none");
                                sink.report(&rule.rule, &manifest, Sink::origin(), Some(&detail), None);
                            }),
                        _ => layout.depends.iter().for_each(|allowed| {
                            Self::dependencies(text)
                                .into_iter()
                                .filter(|(dep, _)| names.contains(dep) && Some(dep) != own.as_ref())
                                .filter(|(dep, _)| !allowed.iter().any(|ok| ok == ANY || ok == dep))
                                .for_each(|(dep, line)| {
                                    let detail = format!(
                                        "this crate depends on `{dep}`, which layout `{name}` does not let it: it may depend on {}",
                                        if allowed.is_empty() { "no crate of the project".to_owned() } else { allowed.join(", ") }
                                    );
                                    sink.report(&rule.rule, &manifest, Self::at(line), Some(&detail), None);
                                });
                        }),
                    }
                }
            }
        }
    }
}

impl FileEngine for LayoutEngine {
    fn admits(&self, path: &Path) -> bool {
        self.rules.iter().any(|rule| rule.scope.admits(path))
    }

    fn reads(&self, language: Language) -> bool {
        language == Language::Rust
    }

    fn check(&self, source: &Source<'_>, sink: &mut Sink) {
        let Some(seat) = Seat::of(&self.layouts, source.path) else {
            return;
        };
        self.rules
            .iter()
            .filter(|rule| rule.scope.admits(source.path))
            .for_each(|rule| match rule.aspect {
                LayoutAspect::Modules => Self::modules(rule, &seat, source, sink),
                LayoutAspect::Imports => Self::imports(rule, &seat, source, sink),
                LayoutAspect::Required | LayoutAspect::Depends => {}
            });
    }
}
