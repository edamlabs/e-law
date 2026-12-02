use std::collections::HashMap;
use std::error::Error;
use std::fmt;
use std::iter;
use std::ops::Range;
use std::path::Path;

use ast_grep_config::{CombinedScan, GlobalRules, RuleConfig, SerializableRuleConfig};
use ast_grep_core::NodeMatch;
use ast_grep_core::tree_sitter::StrDoc;
use ast_grep_language::{LanguageExt, SupportLang};
use law_model::{Edit, Fix, FixPolicy, Language, PatternSpec, Rule, Safety};
use serde_json::Value;

use crate::engine::{FileEngine, Sink};
use crate::fault::Fault;
use crate::relocate::{Relocating, Way};
use crate::scope::ScopeMatcher;
use crate::source::{Source, Tree};

const ID: &str = "id";
const LANGUAGE: &str = "language";
const IMPORTS: &str = "imports";
const RENAME: &str = "rename";
const IMPORT: &str = "import_statement";
const FROM: &str = "import_from_statement";
const FUTURE: &str = "future_import_statement";
const COMMENT: &str = "comment";
const STATEMENT: &str = "expression_statement";
const STRING: &str = "string";
const MODULE: &str = "module_name";
const NAME: &str = "name";
const DOT: char = '.';
const IGNORE: &str = "ast-grep-ignore";
const MUTED: &str = "Ast-grep-ignore";

/// A `pattern` rule compiled by ast-grep once, with its scope and the safety of its fix.
pub struct PatternRule {
    rule: Rule,
    scope: ScopeMatcher,
    config: RuleConfig<SupportLang>,
    safety: Option<Safety>,
    suffix: Option<String>,
    imports: Vec<(String, String)>,
}

/// An ast-grep rule compiled to tell which stretches of a Python text it matches: for an engine that judges by another
/// tool's diagnostics and spares the ones standing inside what the rule matches.
pub struct Covering {
    config: RuleConfig<SupportLang>,
}

/// The `pattern` engine: every admitted rule of a file run in one ast-grep scan.
pub struct PatternEngine {
    rules: Vec<PatternRule>,
    index: HashMap<String, usize>,
}

impl PatternRule {
    fn compile(rule: &Rule, spec: &PatternSpec) -> Result<RuleConfig<SupportLang>, Fault> {
        let bad = |message: String| Fault::BadPattern {
            rule: rule.id.clone(),
            message,
        };
        let mut value = serde_json::to_value(spec).map_err(|error| bad(error.to_string()))?;
        if let Value::Object(map) = &mut value {
            map.remove(IMPORTS);
            map.remove(RENAME);
            map.insert(ID.to_owned(), Value::from(rule.id.as_str()));
            map.insert(LANGUAGE.to_owned(), Value::from(rule.language.name()));
        }
        let serializable: SerializableRuleConfig<SupportLang> =
            serde_json::from_value(value).map_err(|error| bad(error.to_string()))?;
        RuleConfig::try_from(serializable, &GlobalRules::default()).map_err(|error| bad(Self::chain(&error)))
    }

    fn chain(error: &(dyn Error + 'static)) -> String {
        iter::successors(Some(error), |&error| error.source())
            .map(ToString::to_string)
            .collect::<Vec<_>>()
            .join(": ")
    }

    fn safety(rule: &Rule, spec: &PatternSpec) -> Result<Option<Safety>, Fault> {
        match (&rule.fix, spec.fix.is_some(), spec.rename.is_some()) {
            (FixPolicy::Safe, true, false) | (FixPolicy::Safe, false, true) => Ok(Some(Safety::Safe)),
            (FixPolicy::Unsafe, true, false) | (FixPolicy::Unsafe, false, true) => Ok(Some(Safety::Unsafe)),
            (FixPolicy::None { .. }, false, false) => Ok(None),
            _ => Err(Fault::FixMismatch { rule: rule.id.clone() }),
        }
    }

    fn imports(rule: &Rule, spec: &PatternSpec) -> Result<Vec<(String, String)>, Fault> {
        spec.imports
            .iter()
            .map(|name| {
                name.rsplit_once(DOT)
                    .map(|(module, name)| (module.to_owned(), name.to_owned()))
                    .ok_or_else(|| Fault::BadPattern {
                        rule: rule.id.clone(),
                        message: format!("`{name}` is no `module.Name` to import"),
                    })
            })
            .collect()
    }

    /// Whether a module of the file binds the name already, by `from module import name`.
    fn bound(source: &Source<'_>, module: &str, name: &str) -> bool {
        source.root.root().children().any(|node| {
            node.kind() == FROM
                && node
                    .field(MODULE)
                    .is_some_and(|written| written.text().split_whitespace().collect::<String>() == module)
                && node.field_children(NAME).any(|item| item.text() == name)
        })
    }

    /// Where the import of a name goes and what is written there: at the end of the last import of the leading
    /// block, else at the end of the docstring, else before the first statement, beside any comments above it. The
    /// leading block stops at the first statement that is no import, so the import is above every constant.
    fn import(source: &Source<'_>, module: &str, name: &str) -> Option<(usize, String)> {
        let line = format!("from {module} import {name}");
        let mut docstring = None;
        let mut last = None;
        let mut first = None;
        for node in source.root.root().children() {
            let kind = node.kind();
            match &*kind {
                COMMENT => {}
                IMPORT | FROM | FUTURE => last = Some(node.range().end),
                STATEMENT
                    if last.is_none()
                        && docstring.is_none()
                        && node.child(0).is_some_and(|string| string.kind() == STRING) =>
                {
                    docstring = Some(node.range().end);
                }
                _ => {
                    first = Some(node.range().start);
                    break;
                }
            }
        }
        match (last, docstring, first) {
            (Some(end), _, _) => Some((end, format!("\n{line}"))),
            (None, Some(end), _) => Some((end, format!("\n\n{line}"))),
            (None, None, Some(start)) => Some((start, format!("{line}\n\n"))),
            (None, None, None) => None,
        }
    }

    fn fix(&self, source: &Source<'_>, found: &NodeMatch<'_, StrDoc<SupportLang>>, muted: bool) -> Option<Fix> {
        let safety = self.safety?;
        let edit = found.make_edit(&self.config.matcher, self.config.fixer.first()?);
        let start = edit.position;
        let mut text = String::from_utf8_lossy(&edit.inserted_text).into_owned();
        if muted {
            text = text.replace(MUTED, IGNORE);
        }
        let mut edits = Vec::new();
        for (at, line) in self
            .imports
            .iter()
            .filter(|(module, name)| !Self::bound(source, module, name))
            .filter_map(|(module, name)| Self::import(source, module, name))
        {
            if at == start {
                text.insert_str(0, &line);
            } else {
                edits.push(Edit::Replace {
                    path: source.path.to_owned(),
                    bytes: at..at,
                    text: line,
                });
            }
        }
        edits.push(Edit::Replace {
            path: source.path.to_owned(),
            bytes: start..start + edit.deleted_length,
            text,
        });
        Some(Fix { safety, edits })
    }

    /// What renames the classes this rule finds, when its fix does.
    pub(crate) fn relocating(&self) -> Option<Relocating> {
        let (safety, suffix) = self.safety.zip(self.suffix.clone())?;
        Some(Relocating {
            rule: self.rule.id.clone(),
            safety,
            way: Way::Suffix(suffix),
        })
    }

    /// A rule compiled, its fix policy checked against its spec.
    ///
    /// # Errors
    /// Every fault found: a pattern that does not compile or has no determinable kind, a fix and a policy that disagree.
    pub fn new(rule: &Rule, spec: &PatternSpec, scope: ScopeMatcher) -> Result<Self, Vec<Fault>> {
        match (
            Self::compile(rule, spec),
            Self::safety(rule, spec),
            Self::imports(rule, spec),
        ) {
            (Ok(config), Ok(safety), Ok(imports)) => Ok(Self {
                rule: rule.clone(),
                scope,
                config,
                safety,
                suffix: spec.rename.as_ref().map(|rename| rename.suffix.clone()),
                imports,
            }),
            (config, safety, imports) => Err([config.err(), safety.err(), imports.err()]
                .into_iter()
                .flatten()
                .collect()),
        }
    }
}

impl fmt::Debug for Covering {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Covering")
            .field("rule", &self.config.id)
            .finish_non_exhaustive()
    }
}

impl Covering {
    /// The rule of a spec compiled, named by the rule it belongs to.
    ///
    /// # Errors
    /// When ast-grep does not compile the spec's `rule`, `constraints` or `utils`.
    pub fn new(rule: &Rule, spec: &PatternSpec) -> Result<Self, Fault> {
        PatternRule::compile(rule, spec).map(|config| Self { config })
    }

    /// The bytes of every node of the text the rule matches.
    #[must_use]
    pub fn spans(&self, text: &str) -> Vec<Range<usize>> {
        crate::source::grammar(Language::Python)
            .ast_grep(text)
            .root()
            .find_all(&self.config.matcher)
            .map(|found| found.get_node().range())
            .collect()
    }
}

impl PatternEngine {
    /// The engine over its compiled rules.
    #[must_use]
    pub fn new(rules: Vec<PatternRule>) -> Self {
        let index = rules
            .iter()
            .enumerate()
            .map(|(position, rule)| (rule.config.id.clone(), position))
            .collect();
        Self { rules, index }
    }
}

impl PatternEngine {
    /// The file parsed again with every `ast-grep-ignore` comment muted by one byte (`A` for `a`, so every offset
    /// holds), when it has any: ast-grep-core silences those comments on its own, licence or none, and the one
    /// verdict on a pragma is the registry's, whichever engine the rule belongs to.
    fn muted(source: &Source<'_>) -> Option<Tree> {
        let marks: Vec<usize> = source
            .root
            .root()
            .dfs()
            .filter(|node| node.kind().contains(COMMENT))
            .filter_map(|node| {
                let text = node.text();
                let at = text.find(char::is_alphabetic)?;
                text[at..].starts_with(IGNORE).then(|| node.range().start + at)
            })
            .collect();
        (!marks.is_empty()).then(|| {
            let bytes = marks.iter().fold(source.text.as_bytes().to_vec(), |mut bytes, &at| {
                bytes[at] = b'A';
                bytes
            });
            crate::source::grammar(Language::of(source.path).unwrap_or_default())
                .ast_grep(String::from_utf8_lossy(&bytes))
        })
    }
}

impl FileEngine for PatternEngine {
    fn admits(&self, path: &Path) -> bool {
        self.rules.iter().any(|rule| rule.scope.admits(path))
    }

    fn reads(&self, language: Language) -> bool {
        self.rules.iter().any(|rule| rule.rule.language == language)
    }

    fn check(&self, source: &Source<'_>, sink: &mut Sink) {
        let language = Language::of(source.path).unwrap_or_default();
        let admitted: Vec<&RuleConfig<SupportLang>> = self
            .rules
            .iter()
            .filter(|rule| rule.rule.language == language && rule.scope.admits(source.path))
            .map(|rule| &rule.config)
            .collect();
        let scan = CombinedScan::new(admitted);
        let muted = Self::muted(source);
        let result = scan.scan(muted.as_ref().unwrap_or(source.root), true);
        let found = result
            .matches
            .into_iter()
            .flat_map(|(config, nodes)| nodes.into_iter().map(move |node| (config, node)))
            .chain(result.diffs);
        found
            .filter_map(|(config, node)| {
                self.index
                    .get(&config.id)
                    .and_then(|&position| self.rules.get(position))
                    .map(|rule| (rule, node))
            })
            .for_each(|(rule, node)| {
                let fix = rule.fix(source, &node, muted.is_some());
                sink.report(&rule.rule, source.path, Source::span(node.get_node()), None, fix);
            });
    }
}
