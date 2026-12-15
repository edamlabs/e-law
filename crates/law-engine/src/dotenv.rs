use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::path::{Path, PathBuf};

use ast_grep_language::{LanguageExt, SupportLang};
use law_model::{Check, DotenvSpec, Position, Rule, Span};

use crate::engine::Sink;
use crate::fault::Fault;
use crate::lines::Lines;
use crate::scope::ScopeMatcher;
use crate::source::Syntax;

const CLASS: &str = "class_definition";
const BASES: &str = "superclasses";
const BODY: &str = "body";
const STATEMENT: &str = "expression_statement";
const ASSIGNMENT: &str = "assignment";
const LEFT: &str = "left";
const RIGHT: &str = "right";
const TYPE: &str = "type";
const IDENTIFIER: &str = "identifier";
const KEYWORD: &str = "keyword_argument";
const NAME: &str = "name";
const VALUE: &str = "value";
const CONTENT: &str = "string_content";
const SETTINGS: &str = "Settings";
const PREFIX: &str = "env_prefix";
const ALIASES: [&str; 2] = ["validation_alias", "alias"];
const DOTENV: &str = ".env";
const EXAMPLE: &str = ".example";
const SECTION: &str = "#####";
const FOREIGN: &str = "(foreign)";
const CONFIG: &str = "config";
const COMMENT: char = '#';
const NEAR_PERMILLE: usize = 500;
const NEAR_TYPO: usize = 2;

/// A `dotenv` rule with its scope: the files that hold the settings classes.
pub struct DotenvRule {
    rule: Rule,
    scope: ScopeMatcher,
    clusters: bool,
}

/// The `dotenv` engine: the keys of the project's dotenv files (`.env`, `.env.example`, `.env.*.example`, at the
/// project root) against the environment names the settings classes declare, read off the parse and never imported.
///
/// A setting is an upper-case annotated attribute of a class with a base named `*Settings*`; its environment name is
/// its string `validation_alias` or `alias` (every string of an `AliasChoices(…)`), else the attribute prefixed by the
/// class's own `env_prefix='…'` string, compared in upper case. A prefix or an alias written any other way is not
/// read: the attribute name stands. A project with no such class has nothing to judge.
pub struct DotenvEngine {
    rules: Vec<DotenvRule>,
}

/// One key of a dotenv file: where it sits and what it is called.
struct Key<'a> {
    name: &'a str,
    row: usize,
    column: usize,
}

/// A line of a dotenv file: a section header (its name, the foreign kind or not), a key (commented or not), blank, or
/// anything else.
enum Line<'a> {
    Section { name: &'a str, foreign: bool },
    Key(Key<'a>),
    Blank,
    Other,
}

impl DotenvRule {
    /// A rule judging the dotenv files against the settings the files of its scope declare.
    #[must_use]
    pub fn new(rule: &Rule, scope: ScopeMatcher) -> Self {
        Self {
            rule: rule.clone(),
            scope,
            clusters: matches!(rule.check, Check::Dotenv(DotenvSpec { clusters: true })),
        }
    }

    /// The cluster a settings file declares: the segment under `config/` (its stem when it is the file), else the
    /// file's own stem, in capitals — `src/pkg/infra/config/infra.py` is `INFRA`, `src/pkg/infra/settings.py` `SETTINGS`.
    fn cluster(path: &Path) -> String {
        let parts: Vec<&str> = path.iter().filter_map(|part| part.to_str()).collect();
        parts
            .iter()
            .position(|part| *part == CONFIG)
            .and_then(|at| parts.get(at + 1))
            .map_or_else(
                || path.file_stem().and_then(|stem| stem.to_str()).unwrap_or_default(),
                |part| part.strip_suffix(".py").unwrap_or(part),
            )
            .to_ascii_uppercase()
    }

    fn strings(node: &Syntax<'_>) -> Vec<String> {
        node.dfs()
            .filter(|leaf| leaf.kind() == CONTENT)
            .map(|leaf| leaf.text().into_owned())
            .collect()
    }

    fn keyword<'a>(node: &Syntax<'a>, names: &[&str]) -> Vec<Syntax<'a>> {
        node.dfs()
            .filter(|call| call.kind() == KEYWORD)
            .filter(|call| {
                call.field(NAME)
                    .is_some_and(|name| names.contains(&name.text().as_ref()))
            })
            .filter_map(|call| call.field(VALUE))
            .collect()
    }

    fn prefix(body: &Syntax<'_>) -> String {
        body.named_children()
            .flat_map(|statement| Self::keyword(&statement, &[PREFIX]))
            .flat_map(|value| Self::strings(&value))
            .next()
            .unwrap_or_default()
    }

    fn names(class: &Syntax<'_>) -> Vec<String> {
        let Some(body) = class.field(BODY) else {
            return Vec::new();
        };
        let prefix = Self::prefix(&body);
        body.named_children()
            .filter(|statement| statement.kind() == STATEMENT)
            .filter_map(|statement| statement.named_children().find(|child| child.kind() == ASSIGNMENT))
            .filter(|assignment| assignment.field(TYPE).is_some())
            .filter_map(|assignment| {
                let left = assignment.field(LEFT).filter(|left| left.kind() == IDENTIFIER)?;
                let name = left.text().into_owned();
                let upper = name
                    .chars()
                    .all(|char| char.is_ascii_uppercase() || char.is_ascii_digit() || char == '_');
                let aliased: Vec<String> = assignment
                    .field(RIGHT)
                    .iter()
                    .flat_map(|right| Self::keyword(right, &ALIASES))
                    .flat_map(|value| Self::strings(&value))
                    .collect();
                upper.then(|| {
                    if aliased.is_empty() {
                        vec![format!("{prefix}{name}")]
                    } else {
                        aliased
                    }
                })
            })
            .flatten()
            .map(|name| name.to_ascii_uppercase())
            .collect()
    }

    /// Every environment name the settings declare, with the cluster that declares it.
    fn declared(&self, root: &Path, files: &[PathBuf], sink: &mut Sink) -> BTreeMap<String, String> {
        files
            .iter()
            .filter(|path| self.scope.admits(path))
            .filter_map(|path| {
                fs::read_to_string(root.join(path))
                    .map_err(|error| sink.faults.push(Fault::io(path, &error)))
                    .ok()
                    .map(|text| (Self::cluster(path), text))
            })
            .flat_map(|(cluster, text)| {
                let tree = SupportLang::Python.ast_grep(&text);
                tree.root()
                    .dfs()
                    .filter(|node| node.kind() == CLASS)
                    .filter(|class| class.field(BASES).is_some_and(|bases| bases.text().contains(SETTINGS)))
                    .flat_map(|class| Self::names(&class))
                    .map(|name| (name, cluster.clone()))
                    .collect::<Vec<_>>()
            })
            .collect()
    }

    /// The setting nearest a key: the one that shares most of its words, else a typo of it away.
    fn nearest<'a>(key: &str, declared: &'a BTreeMap<String, String>) -> Option<&'a str> {
        let words: BTreeSet<&str> = key.split('_').collect();
        let overlap = |name: &str| {
            let theirs: BTreeSet<&str> = name.split('_').collect();
            1000 * words.intersection(&theirs).count() / words.union(&theirs).count()
        };
        declared
            .keys()
            .map(|name| (overlap(name), strsim::levenshtein(key, name), name.as_str()))
            .filter(|(overlap, distance, _)| *overlap >= NEAR_PERMILLE || *distance <= NEAR_TYPO)
            .min_by_key(|(overlap, distance, _)| (std::cmp::Reverse(*overlap), *distance))
            .map(|(.., name)| name)
    }

    fn judge(&self, path: &Path, text: &str, declared: &BTreeMap<String, String>, sink: &mut Sink) {
        if self.clusters {
            self.judge_clusters(path, text, declared, sink);
            return;
        }
        let rows = Lines::new(text);
        let mut section: Option<bool> = None;
        text.lines()
            .enumerate()
            .for_each(|(row, line)| match Line::read(line, row, false) {
                Line::Section { foreign, .. } => section = Some(foreign),
                Line::Key(key) => {
                    let span = Self::span(&rows, &key);
                    if section.is_none() {
                        let detail = format!("`{}` sits under no `{SECTION} NAME {SECTION}` section", key.name);
                        sink.report(&self.rule, path, span.clone(), Some(&detail), None);
                    }
                    if section != Some(true) && !declared.contains_key(&key.name.to_ascii_uppercase()) {
                        let near = Self::nearest(&key.name.to_ascii_uppercase(), declared)
                            .map(|name| format!("; nearest: `{name}`"))
                            .unwrap_or_default();
                        let detail = format!("`{}` names no setting{near}", key.name);
                        sink.report(&self.rule, path, span, Some(&detail), None);
                    }
                }
                Line::Blank | Line::Other => {}
            });
    }

    /// The file by its clusters: each section a cluster or foreign, each key under the cluster that declares it, no
    /// other line than the first comment, a section, a key or a blank. A key no setting declares, or under no section,
    /// is the keys' rule's to find.
    fn judge_clusters(&self, path: &Path, text: &str, declared: &BTreeMap<String, String>, sink: &mut Sink) {
        let rows = Lines::new(text);
        let mut section: Option<(&str, bool)> = None;
        text.lines()
            .enumerate()
            .for_each(|(row, line)| match Line::read(line, row, true) {
                Line::Section { name, foreign } => {
                    let bare = name.trim().strip_suffix(FOREIGN).unwrap_or(name).trim();
                    let plain = !bare.is_empty()
                        && bare
                            .chars()
                            .all(|char| char.is_ascii_uppercase() || char.is_ascii_digit() || char == '_' || char == ' ')
                        && (foreign || !bare.contains(' '));
                    if !plain {
                        let detail = format!(
                            "`{SECTION} {} {SECTION}` is no `{SECTION} CLUSTER {SECTION}` nor `{SECTION} NAME {FOREIGN} {SECTION}`",
                            name.trim()
                        );
                        sink.report(&self.rule, path, Self::row_span(&rows, row, line), Some(&detail), None);
                    }
                    section = Some((bare, foreign));
                }
                Line::Key(key) => {
                    let owner = declared.get(&key.name.to_ascii_uppercase());
                    if let (Some((under, false)), Some(owner)) = (section, owner)
                        && under != owner
                    {
                        let detail = format!("`{}` is declared by `{owner}`, and sits under `{under}`", key.name);
                        sink.report(&self.rule, path, Self::span(&rows, &key), Some(&detail), None);
                    }
                }
                Line::Other if row > 0 || !line.trim_start().starts_with(COMMENT) => {
                    let detail = "a line that is no key, no section and not the file's first comment".to_owned();
                    sink.report(&self.rule, path, Self::row_span(&rows, row, line), Some(&detail), None);
                }
                Line::Blank | Line::Other => {}
            });
    }

    fn row_span(rows: &Lines<'_>, row: usize, line: &str) -> Span {
        let start = rows.start(row);
        let at = |column: usize| Position {
            line: u32::try_from(row + 1).unwrap_or(u32::MAX),
            column: u32::try_from(column + 1).unwrap_or(u32::MAX),
        };
        Span {
            start: at(0),
            end: at(line.len()),
            bytes: start..start + line.len(),
        }
    }

    fn span(rows: &Lines<'_>, key: &Key<'_>) -> Span {
        let start = rows.start(key.row) + key.column;
        let at = |column: usize| Position {
            line: u32::try_from(key.row + 1).unwrap_or(u32::MAX),
            column: u32::try_from(column + 1).unwrap_or(u32::MAX),
        };
        Span {
            start: at(key.column),
            end: at(key.column + key.name.len()),
            bytes: start..start + key.name.len(),
        }
    }
}

impl Line<'_> {
    fn key(name: &str) -> bool {
        name.chars()
            .next()
            .is_some_and(|first| first.is_ascii_alphabetic() || first == '_')
            && name.chars().all(|char| char.is_ascii_alphanumeric() || char == '_')
    }

    /// The line read; `loose` also reads a key commented with a space after the hash (`# KEY=value`).
    fn read(line: &str, row: usize, loose: bool) -> Line<'_> {
        let indent = line.len() - line.trim_start().len();
        let body = line.trim();
        if body.is_empty() {
            return Line::Blank;
        }
        if let Some(inner) = body
            .strip_prefix(SECTION)
            .and_then(|rest| rest.trim_start_matches('#').strip_suffix(SECTION))
            .filter(|inner| !inner.trim_matches('#').trim().is_empty())
        {
            return Line::Section {
                name: inner,
                foreign: inner.contains(FOREIGN),
            };
        }
        let (commented, rest) = body.strip_prefix(COMMENT).map_or((false, body), |rest| (true, rest));
        let spaced = if commented && loose {
            rest.len() - rest.trim_start().len()
        } else {
            0
        };
        let rest = &rest[spaced..];
        let at = indent + usize::from(commented) + spaced;
        match rest.split_once('=') {
            Some((name, _)) if Self::key(name) && (!commented || name == name.to_ascii_uppercase()) => {
                Line::Key(Key { name, row, column: at })
            }
            _ => Line::Other,
        }
    }
}

impl DotenvEngine {
    /// The engine over its rules.
    #[must_use]
    pub fn new(rules: Vec<DotenvRule>) -> Self {
        Self { rules }
    }

    fn files(root: &Path, sink: &mut Sink) -> Vec<PathBuf> {
        let mut found: Vec<PathBuf> = fs::read_dir(root)
            .map_err(|error| sink.faults.push(Fault::io(Path::new(""), &error)))
            .into_iter()
            .flatten()
            .filter_map(Result::ok)
            .filter(|entry| entry.file_type().is_ok_and(|kind| kind.is_file()))
            .map(|entry| PathBuf::from(entry.file_name()))
            .filter(|name| {
                name.to_str().is_some_and(|name| {
                    name == DOTENV || (name.starts_with(&format!("{DOTENV}.")) && name.ends_with(EXAMPLE))
                })
            })
            .collect();
        found.sort();
        found
    }

    /// The findings of its rules over the dotenv files at the project root, the settings read from the Python files
    /// given, each from the root.
    pub fn check(&self, root: &Path, python: &[PathBuf], sink: &mut Sink) {
        let dotenv = Self::files(root, sink);
        for rule in &self.rules {
            let declared = rule.declared(root, python, sink);
            for path in dotenv.iter().filter(|_| !declared.is_empty()) {
                match fs::read_to_string(root.join(path)) {
                    Ok(text) => rule.judge(path, &text, &declared, sink),
                    Err(error) => sink.faults.push(Fault::io(path, &error)),
                }
            }
        }
    }
}
