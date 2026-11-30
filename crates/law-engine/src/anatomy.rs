use std::collections::{BTreeMap, BTreeSet};
use std::ops::Range;
use std::path::Path;

use ast_grep_language::{LanguageExt, SupportLang};

use crate::relocate::{
    ALIASED, ATTRIBUTE, DOT, FROM, IDENTIFIER, IMPORT, MODULE, Moving, NAME, OBJECT, Refusal, STRING, TYPE,
};
use crate::source::Syntax;

const COMMENT: &str = "comment";
const FUTURE: &str = "future_import_statement";
const CLASS: &str = "class_definition";
const FUNCTION: &str = "function_definition";
const DECORATED: &str = "decorated_definition";
const STATEMENT: &str = "expression_statement";
const ASSIGNMENT: &str = "assignment";
const WILDCARD: &str = "wildcard_import";
const KEYWORD: &str = "keyword_argument";
const DEFINITION: &str = "definition";
const LEFT: &str = "left";
const ALIAS: &str = "alias";
const DOCSTRINGS: [&str; 2] = ["string", "concatenated_string"];
const TARGETS: [&str; 3] = [IDENTIFIER, "pattern_list", "tuple_pattern"];
const ALL: &str = "__all__";
const BLANKS: &str = "\n\n\n";
const SUCCESSION: &str = "\n\n";
const CRLF: &str = "\r\n";
const LF: &str = "\n";
const COMMA: &str = ", ";

/// Which of the two modules of a split a name lives in.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub(crate) enum Home {
    /// The entity module, `<kind>.py`.
    Entity,
    /// The companions' module, `models.py`.
    Models,
}

/// An item of an import statement: the text it is written as, and the name it binds.
struct Item {
    text: String,
    binding: String,
}

/// An import statement: what comes before its items, and the items.
struct Statement {
    head: String,
    items: Vec<Item>,
}

/// What a top-level statement of the module is, for a split.
enum Part {
    Comment,
    Docstring,
    Future,
    Import(Statement),
    Companion,
    Retained,
}

/// One top-level statement: what it is, where it sits — `start` includes the comments written right above it, `node`
/// does not —, the names it binds and the names it reads.
struct Unit {
    part: Part,
    start: usize,
    node: Range<usize>,
    rows: Range<usize>,
    binds: Vec<String>,
    reads: BTreeSet<String>,
}

/// What becomes of a unit in the entity module.
enum Fate {
    Keep,
    Replace(String),
    Drop,
}

/// What a split makes of a module: the edits that leave the entity module what stays, the text of `models.py`, and
/// where each name of the module goes.
pub(crate) struct Division {
    pub(crate) edits: Vec<(Range<usize>, String)>,
    pub(crate) models: String,
    pub(crate) routes: BTreeMap<String, Home>,
}

/// A module read as the units of its top level: the entity and its other code on one side, the companions on the
/// other, the imports each side uses.
pub(crate) struct Anatomy<'t> {
    path: &'t Path,
    text: &'t str,
    units: Vec<Unit>,
}

impl Statement {
    fn of(path: &Path, node: &Syntax<'_>, line: usize) -> Result<Self, Refusal> {
        if node.children().any(|child| child.kind() == WILDCARD) {
            return Err(Refusal::Starred {
                path: path.to_owned(),
                line,
            });
        }
        let from = node.kind() == FROM;
        let head = node.field(MODULE).map_or_else(
            || "import".to_owned(),
            |module| format!("from {} import", Moving::origin(&module)),
        );
        let items = node
            .field_children(NAME)
            .map(|item| {
                let text = item.text().into_owned();
                let binding = match (&*item.kind(), item.field(ALIAS)) {
                    (ALIASED, Some(alias)) => alias.text().into_owned(),
                    _ if from => text.clone(),
                    _ => text.split(DOT).next().unwrap_or_default().to_owned(),
                };
                Item { text, binding }
            })
            .collect();
        Ok(Self { head, items })
    }

    fn written(&self, items: &[&Item]) -> String {
        format!(
            "{} {}",
            self.head,
            items
                .iter()
                .map(|item| item.text.as_str())
                .collect::<Vec<_>>()
                .join(COMMA)
        )
    }

    /// The items of the statement a companion reads.
    fn moved(&self, by_companions: &BTreeSet<&str>) -> Vec<&Item> {
        self.items
            .iter()
            .filter(|item| by_companions.contains(item.binding.as_str()))
            .collect()
    }

    /// What stays of the statement in the entity module: an item goes when only companions read it.
    fn after(&self, by_companions: &BTreeSet<&str>, by_retained: &BTreeSet<&str>) -> Fate {
        let kept: Vec<&Item> = self
            .items
            .iter()
            .filter(|item| {
                by_retained.contains(item.binding.as_str()) || !by_companions.contains(item.binding.as_str())
            })
            .collect();
        match kept.len() {
            all if all == self.items.len() => Fate::Keep,
            0 => Fate::Drop,
            _ => Fate::Replace(self.written(&kept)),
        }
    }
}

impl Unit {
    fn companion(&self) -> bool {
        matches!(self.part, Part::Companion)
    }

    fn retained(&self) -> bool {
        matches!(self.part, Part::Retained)
    }
}

impl<'t> Anatomy<'t> {
    /// Whether an identifier is read where it stands: not the name of an attribute, nor of a keyword argument.
    fn read(node: &Syntax<'_>) -> bool {
        node.parent().is_none_or(|parent| match &*parent.kind() {
            ATTRIBUTE => parent
                .field(OBJECT)
                .is_some_and(|object| object.range() == node.range()),
            KEYWORD => parent.field(NAME).is_none_or(|name| name.range() != node.range()),
            _ => true,
        })
    }

    /// The names a node reads: its identifiers, and the words of its string annotations.
    fn reads(node: &Syntax<'_>) -> BTreeSet<String> {
        node.dfs()
            .flat_map(|inner| match &*inner.kind() {
                IDENTIFIER if Self::read(&inner) => vec![inner.text().into_owned()],
                STRING if inner.ancestors().any(|above| above.kind() == TYPE) => Moving::tokens(&inner)
                    .into_iter()
                    .flat_map(|(_, token)| token.split(DOT).map(str::to_owned).collect::<Vec<_>>())
                    .collect(),
                _ => Vec::new(),
            })
            .collect()
    }

    fn named(node: &Syntax<'_>) -> Vec<String> {
        node.field("name")
            .map(|name| name.text().into_owned())
            .into_iter()
            .collect()
    }

    fn class(node: &Syntax<'_>, suffix: &str) -> (Part, Vec<String>) {
        let names = Self::named(node);
        let companion = names.iter().all(|name| !name.ends_with(suffix));
        (if companion { Part::Companion } else { Part::Retained }, names)
    }

    fn assigned(node: &Syntax<'_>) -> Option<(Part, Vec<String>)> {
        let inner = node.children().find(ast_grep_core::Node::is_named)?;
        match &*inner.kind() {
            kind if DOCSTRINGS.contains(&kind) => Some((Part::Docstring, Vec::new())),
            ASSIGNMENT => {
                let left = inner.field(LEFT).filter(|left| TARGETS.contains(&&*left.kind()))?;
                let names: Vec<String> = left
                    .dfs()
                    .filter(|name| name.kind() == IDENTIFIER)
                    .map(|name| name.text().into_owned())
                    .collect();
                (!names.iter().any(|name| name == ALL)).then_some((Part::Retained, names))
            }
            _ => None,
        }
    }

    fn part(path: &Path, node: &Syntax<'_>, suffix: &str, line: usize) -> Result<(Part, Vec<String>), Refusal> {
        let placeless = || Refusal::Placeless {
            path: path.to_owned(),
            line,
        };
        match &*node.kind() {
            COMMENT => Ok((Part::Comment, Vec::new())),
            FUTURE => Ok((Part::Future, Vec::new())),
            IMPORT | FROM => Ok((Part::Import(Statement::of(path, node, line)?), Vec::new())),
            CLASS => Ok(Self::class(node, suffix)),
            FUNCTION => Ok((Part::Retained, Self::named(node))),
            DECORATED => {
                let definition = node.field(DEFINITION).ok_or_else(placeless)?;
                match &*definition.kind() {
                    CLASS => Ok(Self::class(&definition, suffix)),
                    FUNCTION => Ok((Part::Retained, Self::named(&definition))),
                    _ => Err(placeless()),
                }
            }
            STATEMENT => Self::assigned(node).ok_or_else(placeless),
            _ => Err(placeless()),
        }
    }

    /// The module's top level as units; a companion is a class whose name does not end in `suffix`.
    ///
    /// # Errors
    /// A statement a split cannot place, or a star import.
    pub(crate) fn new(path: &'t Path, text: &'t str, suffix: &str) -> Result<Self, Refusal> {
        let tree = SupportLang::Python.ast_grep(text);
        let mut units: Vec<Unit> = Vec::new();
        for node in tree.root().children() {
            let rows = node.start_pos().line()..node.end_pos().line();
            let (part, binds) = Self::part(path, &node, suffix, rows.start + 1)?;
            let mut start = node.range().start;
            let mut above = rows.start;
            if !matches!(part, Part::Comment) {
                while let Some(comment) =
                    units.pop_if(|unit| matches!(unit.part, Part::Comment) && unit.rows.end + 1 == above)
                {
                    start = comment.start;
                    above = comment.rows.start;
                }
            }
            units.push(Unit {
                part,
                start,
                node: node.range(),
                rows,
                binds,
                reads: Self::reads(&node),
            });
        }
        Ok(Self { path, text, units })
    }

    fn slice(&self, unit: &Unit) -> &str {
        &self.text[unit.node.clone()]
    }

    fn eol(&self, text: &str) -> String {
        if self.text.contains(CRLF) {
            text.replace(CRLF, LF).replace(LF, CRLF)
        } else {
            text.to_owned()
        }
    }

    fn fate(unit: &Unit, by_companions: &BTreeSet<&str>, by_retained: &BTreeSet<&str>) -> Fate {
        match &unit.part {
            Part::Companion => Fate::Drop,
            Part::Import(statement) => statement.after(by_companions, by_retained),
            _ => Fate::Keep,
        }
    }

    /// The import of the companions the entity module reads, put after its last import, or its docstring, or at its
    /// top, its fate adjusted where it lands.
    fn imported(&self, statement: &str, fates: &mut [Fate]) -> Option<(Range<usize>, String)> {
        let docstring = self
            .units
            .iter()
            .position(|unit| !matches!(unit.part, Part::Comment))
            .filter(|&at| matches!(self.units[at].part, Part::Docstring));
        let anchor = self
            .units
            .iter()
            .rposition(|unit| matches!(unit.part, Part::Import(_) | Part::Future))
            .or(docstring);
        if let Some(at) = anchor {
            let gap = if matches!(self.units[at].part, Part::Docstring) {
                SUCCESSION
            } else {
                LF
            };
            let joined = match &fates[at] {
                Fate::Keep => format!("{}{gap}{statement}", self.slice(&self.units[at])),
                Fate::Replace(text) => format!("{text}{gap}{statement}"),
                Fate::Drop => statement.to_owned(),
            };
            fates[at] = Fate::Replace(self.eol(&joined));
            return None;
        }
        let first = self.units.iter().find(|unit| unit.retained())?;
        Some((first.start..first.start, self.eol(&format!("{statement}{BLANKS}"))))
    }

    /// The edits the fates make: a unit replaced where it stands, a run of units dropped with the gap that follows it,
    /// or, at the end, with the gap before it.
    fn layout(&self, fates: &[Fate]) -> Vec<(Range<usize>, String)> {
        let mut edits = Vec::new();
        let mut at = 0;
        while at < self.units.len() {
            match &fates[at] {
                Fate::Keep => at += 1,
                Fate::Replace(text) => {
                    edits.push((self.units[at].node.clone(), text.clone()));
                    at += 1;
                }
                Fate::Drop => {
                    let end = (at..fates.len())
                        .find(|&next| !matches!(fates[next], Fate::Drop))
                        .unwrap_or(fates.len());
                    let range = match (self.units.get(end), at.checked_sub(1)) {
                        (Some(next), _) => self.units[at].start..next.start,
                        (None, Some(before)) => self.units[before].node.end..self.units[end - 1].node.end,
                        (None, None) => self.units[at].start..self.units[end - 1].node.end,
                    };
                    edits.push((range, String::new()));
                    at = end;
                }
            }
        }
        edits
    }

    /// The text of `models.py`: the future import, the imports a companion reads — a blank line kept where the
    /// module had one between them, its sections — then the companions, in order.
    fn models(&self, by_companions: &BTreeSet<&str>) -> String {
        let header: Vec<(&Unit, String)> = self
            .units
            .iter()
            .filter_map(|unit| match &unit.part {
                Part::Future => Some((unit, self.slice(unit).to_owned())),
                Part::Import(statement) => {
                    let used = statement.moved(by_companions);
                    (!used.is_empty()).then(|| {
                        let text = if used.len() == statement.items.len() {
                            self.slice(unit).to_owned()
                        } else {
                            statement.written(&used)
                        };
                        (unit, text)
                    })
                }
                _ => None,
            })
            .collect();
        let imports = header
            .iter()
            .enumerate()
            .fold(String::new(), |all, (at, (unit, text))| {
                let between = at
                    .checked_sub(1)
                    .map_or("", |before| &self.text[header[before].0.node.end..unit.node.start]);
                let gap = if between.replace(CRLF, LF).contains(SUCCESSION) {
                    SUCCESSION
                } else {
                    LF
                };
                if at == 0 {
                    text.clone()
                } else {
                    format!("{all}{gap}{text}")
                }
            });
        let body = self
            .units
            .iter()
            .filter(|unit| unit.companion())
            .map(|unit| &self.text[unit.start..unit.node.end])
            .collect::<Vec<_>>()
            .join(BLANKS);
        self.eol(&if imports.is_empty() {
            format!("{body}{LF}")
        } else {
            format!("{imports}{BLANKS}{body}{LF}")
        })
    }

    /// The module divided: what stays in the entity module, what `models.py` holds, and where each name goes.
    ///
    /// # Errors
    /// No companion, nothing but companions, or a companion that reads a name of the module that stays.
    pub(crate) fn divide(&self, models: &str) -> Result<Division, Refusal> {
        let companions: Vec<&Unit> = self.units.iter().filter(|unit| unit.companion()).collect();
        let retained: Vec<&Unit> = self.units.iter().filter(|unit| unit.retained()).collect();
        if companions.is_empty() {
            return Err(Refusal::Barren {
                path: self.path.to_owned(),
            });
        }
        if retained.is_empty() {
            return Err(Refusal::Hollow {
                path: self.path.to_owned(),
            });
        }
        let stays: BTreeSet<&str> = retained
            .iter()
            .flat_map(|unit| unit.binds.iter().map(String::as_str))
            .collect();
        if let Some((unit, name)) = companions.iter().find_map(|unit| {
            unit.reads
                .iter()
                .find(|name| stays.contains(name.as_str()))
                .map(|name| (unit, name))
        }) {
            return Err(Refusal::Leaning {
                path: self.path.to_owned(),
                line: unit.rows.start + 1,
                name: name.clone(),
            });
        }
        let by_companions: BTreeSet<&str> = companions
            .iter()
            .flat_map(|unit| unit.reads.iter().map(String::as_str))
            .collect();
        let by_retained: BTreeSet<&str> = retained
            .iter()
            .flat_map(|unit| unit.reads.iter().map(String::as_str))
            .collect();
        let mut fates: Vec<Fate> = self
            .units
            .iter()
            .map(|unit| Self::fate(unit, &by_companions, &by_retained))
            .collect();
        let used: Vec<&str> = companions
            .iter()
            .flat_map(|unit| unit.binds.iter().map(String::as_str))
            .filter(|name| by_retained.contains(name))
            .collect::<BTreeSet<&str>>()
            .into_iter()
            .collect();
        let inserted = (!used.is_empty())
            .then(|| self.imported(&format!("from {models} import {}", used.join(COMMA)), &mut fates))
            .flatten();
        let mut edits = self.layout(&fates);
        edits.extend(inserted);
        let homed = |units: &[&Unit], home: Home| -> Vec<(String, Home)> {
            units
                .iter()
                .flat_map(|unit| unit.binds.iter().map(move |name| (name.clone(), home)))
                .collect()
        };
        Ok(Division {
            edits,
            models: self.models(&by_companions),
            routes: homed(&retained, Home::Entity)
                .into_iter()
                .chain(homed(&companions, Home::Models))
                .collect(),
        })
    }
}
