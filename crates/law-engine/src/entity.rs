use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::path::{Path, PathBuf};

use ast_grep_language::{LanguageExt, SupportLang};
use law_config::Seal;
use law_model::{Entities, EntitySpec, Rule, Span};

use crate::engine::Sink;
use crate::fault::Fault;
use crate::scope::ScopeMatcher;
use crate::seal::Sealer;
use crate::source::Source;

const CLASS: &str = "class_definition";
const DECORATED: &str = "decorated_definition";
const DEFINITION: &str = "definition";
const NAME: &str = "name";
const PYPROJECT: &str = "pyproject.toml";
const TOOL: &str = "[tool.law.entities]";
const TABLE: &str = "[entities]";

/// An `entity` rule with its scope: the modules whose classes and folders are entities.
#[derive(Clone)]
pub struct EntityRule {
    rule: Rule,
    spec: EntitySpec,
    scope: ScopeMatcher,
}

/// What the modules of a scope hold that is an entity: each class with the places it is written, each folder.
#[derive(Default)]
struct Found {
    classes: BTreeMap<String, Vec<(PathBuf, Span)>>,
    folders: BTreeSet<PathBuf>,
}

/// The `entity` engine: the classes that bear a nature's surname and the folders of a layer, against the registry the
/// project's configuration holds and the seal signs. An entity unlisted is a finding, and so is a listed one that is
/// gone, so the registry stays true.
///
/// Only a class at the top level of a module is read, and a folder is an entity when it holds a Python module itself;
/// what a run is asked for by path is never judged, as the registry is the whole project's.
pub struct EntityEngine {
    rules: Vec<EntityRule>,
    entities: Entities,
    config: PathBuf,
    seal: Option<Seal>,
}

impl EntityRule {
    /// A rule judging the classes and folders of the modules in its scope.
    #[must_use]
    pub fn new(rule: &Rule, spec: &EntitySpec, scope: ScopeMatcher) -> Self {
        Self {
            rule: rule.clone(),
            spec: spec.clone(),
            scope,
        }
    }

    fn classes(&self, path: &Path, text: &str, found: &mut Found) {
        if !self.spec.surnames.iter().any(|surname| text.contains(surname.as_str())) {
            return;
        }
        let tree = SupportLang::Python.ast_grep(text);
        tree.root()
            .children()
            .filter_map(|node| match node.kind().as_ref() {
                DECORATED => node.field(DEFINITION),
                _ => Some(node),
            })
            .filter(|node| node.kind() == CLASS)
            .filter_map(|class| class.field(NAME))
            .filter(|name| {
                self.spec
                    .surnames
                    .iter()
                    .any(|surname| name.text().ends_with(surname.as_str()))
            })
            .for_each(|name| {
                found
                    .classes
                    .entry(name.text().into_owned())
                    .or_default()
                    .push((path.to_owned(), Source::span(&name)));
            });
    }

    /// Whether a folder is below the root of a layer.
    fn layered(&self, dir: &Path) -> bool {
        dir.ancestors()
            .skip(1)
            .any(|above| self.spec.layers.iter().any(|layer| layer.matches(above)))
    }

    /// Every entity of the project: the modules of the scope read, their folders sorted out.
    fn found(&self, root: &Path, files: &[PathBuf], sink: &mut Sink) -> Found {
        let mut found = Found::default();
        files.iter().filter(|path| self.scope.admits(path)).for_each(|path| {
            match fs::read_to_string(root.join(path)) {
                Ok(text) => self.classes(path, &text, &mut found),
                Err(error) => sink.faults.push(Fault::io(path, &error)),
            }
            found
                .folders
                .extend(path.parent().filter(|dir| self.layered(dir)).map(Path::to_owned));
        });
        found
    }
}

impl EntityEngine {
    /// The engine over its rules, the registry of the configuration at `config` (from the root), and the seal that
    /// signs it.
    #[must_use]
    pub fn new(rules: Vec<EntityRule>, entities: Entities, config: PathBuf, seal: Option<Seal>) -> Self {
        Self {
            rules,
            entities,
            config,
            seal,
        }
    }

    /// The table the registry is written under in the configuration.
    fn header(&self) -> &'static str {
        if self.config.file_name().is_some_and(|name| name == PYPROJECT) {
            TOOL
        } else {
            TABLE
        }
    }

    /// How the owner signs again, after what a finding says is done: the seal's own words.
    fn signed(&self) -> String {
        self.seal
            .as_ref()
            .map(|seal| format!("; {}", Sealer::resign(seal)))
            .unwrap_or_default()
    }

    /// Every entity the rules find in the files given, each from the root: what a registry would list today.
    pub fn found(&self, root: &Path, files: &[PathBuf], sink: &mut Sink) -> Entities {
        self.rules
            .iter()
            .map(|rule| rule.found(root, files, sink))
            .fold(Entities::default(), |mut all, found| {
                all.classes.extend(found.classes.into_keys());
                all.folders.extend(found.folders);
                all
            })
    }

    /// The findings of its rules over the files given, each from the root: an entity the registry lacks, an entry of
    /// the registry that is no entity.
    pub fn check(&self, root: &Path, files: &[PathBuf], sink: &mut Sink) {
        for rule in &self.rules {
            let found = rule.found(root, files, sink);
            for (name, places) in found
                .classes
                .iter()
                .filter(|(name, _)| !self.entities.classes.contains(*name))
            {
                let detail = format!(
                    "class `{name}` is not a declared entity: add it to `classes` in `{}`{}",
                    self.header(),
                    self.signed()
                );
                for (path, span) in places {
                    sink.report(&rule.rule, path, span.clone(), Some(&detail), None);
                }
            }
            for dir in found.folders.iter().filter(|dir| !self.entities.folders.contains(*dir)) {
                let detail = format!(
                    "folder `{}` is not a declared entity: add it to `folders` in `{}`{}",
                    dir.display(),
                    self.header(),
                    self.signed()
                );
                sink.report(&rule.rule, dir, Sink::origin(), Some(&detail), None);
            }
            let mut stale = |key: &str, what: &str, name: String| {
                let detail = format!(
                    "`{name}` in `{key}` names no {what} of the project: remove it from `{}`{}",
                    self.header(),
                    self.signed()
                );
                sink.report(&rule.rule, &self.config, Sink::origin(), Some(&detail), None);
            };
            self.entities
                .classes
                .iter()
                .filter(|name| !found.classes.contains_key(*name))
                .for_each(|name| stale("classes", "entity class", name.clone()));
            self.entities
                .folders
                .iter()
                .filter(|dir| !found.folders.contains(*dir))
                .for_each(|dir| stale("folders", "entity folder", dir.display().to_string()));
        }
    }
}
