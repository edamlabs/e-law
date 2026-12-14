use std::collections::{BTreeMap, BTreeSet};
use std::ops::Range;
use std::path::{Path, PathBuf};

use ast_grep_core::{Doc, Node};
use ast_grep_language::{LanguageExt, SupportLang};
use jiff::civil::Date;
use law_model::{Edit, Exception, Finding, Fix, Former, Reach, RuleId, Safety, Tags};

use crate::engine::Sink;
use crate::fault::Fault;
use crate::pragma::{Form, Pragma};
use crate::reserved::ReservedRule;
use crate::scope::ScopeMatcher;

const BARE: &str = "names no rule";
const PLACEHOLDERS: [&str; 5] = ["todo", "tbd", "fixme", "xxx", "placeholder"];
const SECTION: char = '#';
const GLOBBED: [char; 4] = ['*', '?', '[', '{'];
const MEMBER: char = '.';
const CLASS: &str = "class_definition";
const FUNCTION: &str = "function_definition";
const DECORATED: &str = "decorated_definition";
const DEFINITION: &str = "definition";
const NAME: &str = "name";
const BODY: &str = "body";
const STATEMENT: &str = "expression_statement";
const ASSIGNMENT: &str = "assignment";
const ALIAS: &str = "type_alias_statement";
const LEFT: &str = "left";

/// The byte ranges of the definitions each symbol named by an exception has in each file; empty where it has none.
type Cut = BTreeMap<(PathBuf, String), Vec<Range<usize>>>;

/// The rules a run knows, as pragmas see them.
#[derive(Debug, Clone)]
pub struct Roster {
    /// Every rule, the reserved ones among them, with its tags.
    pub known: BTreeMap<RuleId, Tags>,
    /// The id each former id of a rule became.
    pub former: BTreeMap<Former, RuleId>,
    /// The rules of the native engines: the only ones a `law: ignore` can silence.
    pub native: BTreeSet<RuleId>,
}

/// The declared exceptions of a run, split at load into those that hold and those past their date.
#[derive(Debug, Clone)]
pub struct ExceptionLedger {
    file: PathBuf,
    live: Vec<Exception>,
    expired: Vec<Exception>,
}

impl ExceptionLedger {
    /// Every definition of a top-level name, or of `Class.member`: a function or class, decorators included (each
    /// definition of an `@overload` family), an assignment (`X = …`, `X: T = …`) or a `type X = …` alias.
    fn definitions(text: &str, symbol: &str) -> Vec<Range<usize>> {
        let tree = SupportLang::Python.ast_grep(text);
        let (head, member) = symbol
            .split_once(MEMBER)
            .map_or((symbol, None), |(head, member)| (head, Some(member)));
        let found = Self::bound(tree.root().children(), head);
        match member {
            None => found.iter().map(Node::range).collect(),
            Some(member) => found
                .iter()
                .filter_map(Self::inner)
                .filter(|class| class.kind() == CLASS)
                .filter_map(|class| class.field(BODY))
                .flat_map(|body| Self::bound(body.children(), member))
                .map(|node| node.range())
                .collect(),
        }
    }

    /// The definition a node holds: itself, or what a decorated one decorates.
    fn inner<'t, D: Doc>(node: &Node<'t, D>) -> Option<Node<'t, D>> {
        match &*node.kind() {
            DECORATED => node.field(DEFINITION),
            _ => Some(node.clone()),
        }
    }

    /// Whether an assignment or an alias binds `name` on its left.
    fn binds<D: Doc>(node: &Node<'_, D>, name: &str) -> bool {
        node.field(LEFT).is_some_and(|left| left.text() == name)
    }

    /// Whether the node defines `name`: a function or class, an assignment statement, a type alias.
    fn defines<D: Doc>(node: &Node<'_, D>, name: &str) -> bool {
        match &*node.kind() {
            CLASS | FUNCTION | DECORATED => Self::inner(node)
                .and_then(|inner| inner.field(NAME))
                .is_some_and(|found| found.text() == name),
            STATEMENT => node
                .children()
                .any(|child| child.kind() == ASSIGNMENT && Self::binds(&child, name)),
            ALIAS => Self::binds(node, name),
            _ => false,
        }
    }

    /// Every node among the nodes that defines `name`.
    fn bound<'t, D: Doc>(nodes: impl Iterator<Item = Node<'t, D>>, name: &str) -> Vec<Node<'t, D>> {
        nodes.filter(|node| Self::defines(node, name)).collect()
    }

    /// Whether a live `file` or `standing` exception drops the finding, a symbol's definition read once per file.
    fn silences(
        exception: &Exception,
        finding: &Finding,
        read: &dyn Fn(&Path) -> Option<String>,
        cut: &mut Cut,
    ) -> bool {
        matches!(exception.reach(), Reach::File | Reach::Standing)
            && exception.rule().chooses(&finding.rule, &finding.tags)
            && exception.path().is_some_and(|glob| glob.matches(&finding.path))
            && exception.symbol().is_none_or(|symbol| {
                cut.entry((finding.path.clone(), symbol.to_owned()))
                    .or_insert_with(|| {
                        read(&finding.path).map_or_else(Vec::new, |text| Self::definitions(&text, symbol))
                    })
                    .iter()
                    .any(|range| range.start <= finding.span.bytes.start && finding.span.bytes.end <= range.end)
            })
    }

    fn licenses(exception: &Exception, id: &RuleId, tags: &Tags, path: &Path) -> bool {
        exception.reach() == Reach::Pragma
            && exception.rule().chooses(id, tags)
            && exception.path().is_some_and(|glob| glob.matches(path))
    }

    fn detail(exception: &Exception) -> String {
        let place = exception.path().map(|path| {
            exception
                .symbol()
                .map_or_else(|| path.to_string(), |symbol| format!("{path}::{symbol}"))
        });
        place.map_or_else(
            || format!("`{}`", exception.rule()),
            |place| format!("`{}` at {place}", exception.rule()),
        )
    }

    fn mark(&self, used: &mut [bool], mut chosen: impl FnMut(&Exception) -> bool) -> bool {
        self.live
            .iter()
            .zip(used.iter_mut())
            .filter(|(exception, _)| chosen(exception))
            .fold(false, |_, (_, flag)| {
                *flag = true;
                true
            })
    }

    fn respelled(pragma: &Pragma, old: &str, new: &RuleId) -> (String, Option<Fix>) {
        let fix = pragma.locate(old).map(|bytes| Fix {
            safety: Safety::Safe,
            edits: vec![Edit::Replace {
                path: pragma.path.clone(),
                bytes,
                text: new.to_string(),
            }],
        });
        (format!("{old} is now {new}"), fix)
    }

    fn verdict(&self, pragma: &Pragma, id: &str, roster: &Roster, used: &mut [bool]) -> Option<(String, Option<Fix>)> {
        let rule = id.parse::<RuleId>().ok();
        let renamed = id.parse::<Former>().ok().and_then(|old| roster.former.get(&old));
        match (
            renamed,
            rule.as_ref()
                .and_then(|rule| roster.known.get(rule).map(|tags| (rule, tags))),
        ) {
            (Some(new), _) => Some(Self::respelled(pragma, id, new)),
            (None, None) => Some((format!("{id} is not a rule"), None)),
            (None, Some((rule, _))) if pragma.form != Form::Tool && !roster.native.contains(rule) => {
                Some((format!("{id} is not silenced by a law pragma"), None))
            }
            (None, Some((rule, tags))) => (!self
                .mark(used, |exception| Self::licenses(exception, rule, tags, &pragma.path)))
            .then(|| (format!("{id} has no registered exception"), None)),
        }
    }

    fn form(pragma: &Pragma) -> Option<(String, Option<Fix>)> {
        pragma.respelled().map(|(bytes, text)| {
            let fix = Fix {
                safety: Safety::Safe,
                edits: vec![Edit::Replace {
                    path: pragma.path.clone(),
                    bytes,
                    text: text.clone(),
                }],
            };
            (format!("ast-grep-ignore is now {text}"), Some(fix))
        })
    }

    fn named(pragma: &Pragma, roster: &Roster, admitted: &[(RuleId, Tags)]) -> bool {
        pragma.ids.iter().any(|id| {
            let renamed = id
                .parse::<Former>()
                .ok()
                .and_then(|old| roster.former.get(&old).cloned());
            renamed
                .or_else(|| id.parse::<RuleId>().ok())
                .is_some_and(|rule| admitted.iter().any(|(admit, _)| *admit == rule))
        })
    }

    fn names(pragma: &Pragma, finding: &Finding) -> bool {
        pragma.form != Form::Tool
            && pragma.path == finding.path
            && pragma.covers(finding.span.start.line)
            && pragma.ids.contains(finding.rule.as_str())
    }

    /// The exceptions of a file, from the project root, as of a day.
    ///
    /// # Errors
    /// Every exception naming a `symbol` but no `path` to find it in.
    pub fn new(file: &Path, exceptions: &[Exception], today: Date) -> Result<Self, Vec<Fault>> {
        let symbols: Vec<Fault> = exceptions
            .iter()
            .filter(|exception| exception.symbol().is_some() && exception.path().is_none())
            .map(|exception| Fault::SymbolWithoutPath {
                rule: exception.rule().clone(),
            })
            .collect();
        let (expired, live) = exceptions
            .iter()
            .cloned()
            .partition(|exception| exception.expires().is_some_and(|day| day < today));
        if symbols.is_empty() {
            Ok(Self {
                file: file.to_owned(),
                live,
                expired,
            })
        } else {
            Err(symbols)
        }
    }

    /// The flags, one per live exception, of which held something; all down.
    #[must_use]
    pub fn unmarked(&self) -> Vec<bool> {
        vec![false; self.live.len()]
    }

    /// The findings no live `file` exception silences, a `symbol` one reading its file through `read` (from the project
    /// root) to find the definition; each one that silenced marked in `used`.
    #[must_use]
    pub fn apply(
        &self,
        findings: Vec<Finding>,
        used: &mut [bool],
        read: &dyn Fn(&Path) -> Option<String>,
    ) -> Vec<Finding> {
        let mut cut = Cut::new();
        findings
            .into_iter()
            .filter(|finding| !self.mark(used, |exception| Self::silences(exception, finding, read, &mut cut)))
            .collect()
    }

    /// The findings no licensed `law: ignore` or `ast-grep-ignore` silences: a pragma silences the findings of the
    /// native rules it names at its anchor line, in its file, when a live `pragma` exception covers that rule and
    /// path. Reserved and external rules are never silenced.
    #[must_use]
    ///
    /// While an adoption holds, every pragma silences the line it names, licensed or not: its own finding stays,
    /// softened to a warning, so the owner still sees what to license.
    pub fn silence(
        &self,
        pragmas: &[Pragma],
        native: &BTreeSet<RuleId>,
        findings: Vec<Finding>,
        adopting: bool,
    ) -> Vec<Finding> {
        let silenced = |finding: &Finding| {
            native.contains(&finding.rule)
                && pragmas
                    .iter()
                    .filter(|pragma| Self::names(pragma, finding))
                    .any(|pragma| {
                        adopting
                            || self
                                .live
                                .iter()
                                .any(|exception| Self::licenses(exception, &finding.rule, &finding.tags, &pragma.path))
                    })
        };
        findings.into_iter().filter(|finding| !silenced(finding)).collect()
    }

    /// One finding, signed by the reserved rule, per id a pragma names that no live `pragma` exception licenses
    /// there, or that no rule has — a former id of a rule, with a safe fix respelling it, in place of both; for a pragma any one id licenses, one for its first id when none does — one
    /// per pragma naming no id, and one per `ast-grep-ignore`, with the safe fix that respells it; each licence that
    /// held marked in `used`. A pragma is reported only when the reserved rule is `shown` (selected) or the pragma
    /// names an `admitted` rule: a run of one rule hears of the pragmas that touch it, not of every pragma of the tree.
    pub fn license(
        &self,
        pragmas: &[Pragma],
        roster: &Roster,
        shown: (&ReservedRule, bool, &[(RuleId, Tags)]),

        used: &mut [bool],
        sink: &mut Sink,
    ) {
        let (rule, selected, admitted) = shown;
        let verdicts: Vec<(&Pragma, (String, Option<Fix>))> = pragmas
            .iter()
            .flat_map(|pragma| {
                let details: Vec<(String, Option<Fix>)> = if pragma.ids.is_empty() {
                    vec![(BARE.to_owned(), None)]
                } else {
                    let verdicts: Vec<Option<(String, Option<Fix>)>> = pragma
                        .ids
                        .iter()
                        .map(|id| self.verdict(pragma, id, roster, used))
                        .collect();
                    let judged: Vec<(String, Option<Fix>)> = match (pragma.any, verdicts.iter().any(Option::is_none)) {
                        (true, true) => Vec::new(),
                        (true, false) => verdicts.into_iter().flatten().take(1).collect(),
                        (false, _) => verdicts.into_iter().flatten().collect(),
                    };
                    judged.into_iter().chain(Self::form(pragma)).collect()
                };
                let heard = selected || Self::named(pragma, roster, admitted);
                details
                    .into_iter()
                    .filter(move |_| heard)
                    .map(move |detail| (pragma, detail))
            })
            .collect();
        for (pragma, (detail, fix)) in verdicts {
            sink.report(rule, &pragma.path, pragma.span.clone(), Some(&detail), fix);
        }
    }

    /// Whether a reason says nothing: empty, a section header (`## PRIVATE #####`), or opening with a placeholder word
    /// (`TODO`, `TBD`, `FIXME`).
    fn placeholder(reason: &str) -> bool {
        let text = reason.trim();
        let opening: String = text
            .chars()
            .take_while(|letter| letter.is_alphanumeric())
            .flat_map(char::to_lowercase)
            .collect();
        text.is_empty() || text.starts_with(SECTION) || PLACEHOLDERS.contains(&opening.as_str())
    }

    /// One finding per exception that is no licence, signed by the reserved rule, at the exceptions file: a reason that
    /// says nothing, and every entry that repeats an earlier one (the same rule, path, symbol, reach and reason).
    pub fn invalid(&self, rule: &ReservedRule, sink: &mut Sink) {
        let mut seen: Vec<&Exception> = Vec::new();
        self.live.iter().chain(&self.expired).for_each(|exception| {
            let twice = seen.iter().any(|earlier| {
                earlier.rule() == exception.rule()
                    && earlier.path() == exception.path()
                    && earlier.symbol() == exception.symbol()
                    && earlier.reach() == exception.reach()
                    && earlier.reason() == exception.reason()
            });
            seen.push(exception);
            let detail = match (Self::placeholder(exception.reason()), twice) {
                (true, _) => Some(format!("{}: its reason is a placeholder", Self::detail(exception))),
                (false, true) => Some(format!(
                    "{}: written twice with the same reason",
                    Self::detail(exception)
                )),
                (false, false) => None,
            };
            if let Some(detail) = detail {
                sink.report(rule, &self.file, Sink::origin(), Some(&detail), None);
            }
        });
    }

    /// One finding per live exception whose rules never look at its path: a path with no glob that no rule it chooses
    /// admits in scope. Signed by the reserved `unused` rule, at the exceptions file.
    pub fn stale(
        &self,
        rule: &ReservedRule,
        known: &BTreeMap<RuleId, Tags>,
        scopes: &BTreeMap<RuleId, ScopeMatcher>,
        sink: &mut Sink,
    ) {
        self.live
            .iter()
            .filter_map(|exception| exception.path().map(|path| (exception, path)))
            .filter(|(_, path)| !path.as_str().contains(GLOBBED))
            .filter(|(exception, path)| {
                let chosen: Vec<&RuleId> = known
                    .iter()
                    .filter(|(id, tags)| exception.rule().chooses(id, tags))
                    .map(|(id, _)| id)
                    .collect();
                !chosen.is_empty()
                    && chosen.iter().all(|id| {
                        scopes
                            .get(*id)
                            .is_some_and(|scope| !scope.admits(Path::new(path.as_str())))
                    })
            })
            .for_each(|(exception, _)| {
                let detail = format!("{}: the rule's scope excludes the path", Self::detail(exception));
                sink.report(rule, &self.file, Sink::origin(), Some(&detail), None);
            });
    }

    /// One finding per id of a `law: ignore` pragma that silences nothing: a native rule that ran, which flags no line
    /// the pragma covers. `flagged` is every finding of the run before any exception or pragma silenced one.
    pub fn dead(
        &self,
        rule: &ReservedRule,
        shown: (&[Pragma], &BTreeSet<RuleId>, &[(RuleId, Tags)]),
        flagged: &BTreeSet<(PathBuf, u32, RuleId)>,
        sink: &mut Sink,
    ) {
        let (pragmas, native, admitted) = shown;
        pragmas
            .iter()
            .filter(|pragma| pragma.form != Form::Tool)
            .for_each(|pragma| {
                pragma
                    .ids
                    .iter()
                    .filter_map(|id| id.parse::<RuleId>().ok())
                    .filter(|id| native.contains(id) && admitted.iter().any(|(admit, _)| admit == id))
                    .filter(|id| {
                        !flagged
                            .iter()
                            .any(|(path, line, flagged)| flagged == id && *path == pragma.path && pragma.covers(*line))
                    })
                    .for_each(|id| {
                        let detail = format!("{id} flags nothing at line {}", pragma.anchor);
                        sink.report(rule, &pragma.path, pragma.span.clone(), Some(&detail), None);
                    });
            });
    }

    /// One finding per expired exception, signed by the reserved rule, at the exceptions file.
    pub fn expired(&self, rule: &ReservedRule, sink: &mut Sink) {
        self.expired.iter().for_each(|exception| {
            let detail = Self::detail(exception);
            sink.report(rule, &self.file, Sink::origin(), Some(&detail), None);
        });
    }

    /// One finding per live exception that held nothing, signed by the reserved rule, at the exceptions file, but a
    /// `standing` one, which holds a lifted limit before anything passes it; a `file`
    /// exception is not judged only when it chooses a loaded rule (the reserved ones among them) and none of the
    /// admitted ones, since its rules did not run: one choosing no loaded rule at all is always unused.
    pub fn unused(
        &self,
        rule: &ReservedRule,
        used: &[bool],
        known: &BTreeMap<RuleId, Tags>,
        admitted: &[(RuleId, Tags)],
        sink: &mut Sink,
    ) {
        let chooses = |exception: &Exception, id: &RuleId, tags: &Tags| exception.rule().chooses(id, tags);
        let judged = |exception: &Exception| {
            exception.reach() == Reach::Pragma
                || admitted.iter().any(|(id, tags)| chooses(exception, id, tags))
                || !known.iter().any(|(id, tags)| chooses(exception, id, tags))
        };
        self.live
            .iter()
            .zip(used)
            .filter(|(exception, used)| !**used && exception.reach() != Reach::Standing && judged(exception))
            .for_each(|(exception, _)| {
                let detail = Self::detail(exception);
                sink.report(rule, &self.file, Sink::origin(), Some(&detail), None);
            });
    }
}
