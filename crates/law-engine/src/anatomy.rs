use std::collections::{BTreeMap, BTreeSet};
use std::ops::Range;
use std::path::Path;

use ast_grep_language::{LanguageExt, SupportLang};

use crate::factory::Factory;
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
const IF: &str = "if_statement";
const BRANCHES: [&str; 2] = ["elif_clause", "else_clause"];
const CONDITION: &str = "condition";
const CONSEQUENCE: &str = "consequence";
const RIGHT: &str = "right";
const ANNOTATION: &str = "type";
const GUARD: &str = "TYPE_CHECKING";
const FINAL: &str = "Final";
const UNDERSCORE: char = '_';
const CALL: &str = "call";
const CALLEE: &str = "function";
const ALIAS_STATEMENT: &str = "type_alias_statement";
const EFFECTS: [&str; 6] = [
    "lambda",
    "await",
    "list_comprehension",
    "set_comprehension",
    "dictionary_comprehension",
    "generator_expression",
];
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
const WIDTH: usize = 120;
const INDENT: &str = "    ";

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

/// An import statement: what comes before its items, the module a `from` takes them from, and the items.
struct Statement {
    head: String,
    module: Option<String>,
    items: Vec<Item>,
}

/// An `if TYPE_CHECKING:` block of imports and nothing else: how its head is written, how its lines are indented,
/// the name it reads to be what it is, and its statements with where they sit.
struct Guard {
    head: String,
    indent: String,
    needs: String,
    imports: Vec<(Range<usize>, Statement)>,
}

/// What a top-level statement of the module is, for a split.
enum Part {
    Comment,
    Docstring,
    Future,
    Import(Statement),
    Guard(Guard),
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
    constant: bool,
    callees: Option<BTreeSet<String>>,
    declaration: Option<String>,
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
        let module = node.field(MODULE).map(|module| Moving::origin(&module));
        let head = module
            .as_ref()
            .map_or_else(|| "import".to_owned(), |module| format!("from {module} import"));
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
        Ok(Self { head, module, items })
    }

    /// The dotted name an item resolves to: `typing.TypedDict` for `TypedDict` of `from typing import TypedDict as T`,
    /// `typing` for `t` of `import typing as t`.
    fn origin(&self, item: &Item) -> String {
        let name = item.text.split_whitespace().next().unwrap_or_default();
        self.module
            .as_ref()
            .map_or_else(|| name.to_owned(), |module| format!("{module}{DOT}{name}"))
    }

    /// Whether the statement imports from the package at `root`.
    fn within(&self, root: &str) -> bool {
        let first = |name: &str| name.split(DOT).next().is_some_and(|head| head == root);
        self.module
            .as_deref()
            .map_or_else(|| self.items.iter().any(|item| first(&item.text)), first)
    }

    /// An import of `items` after `head`, on one line, or one item to a line in parentheses past the house width.
    fn wrapped(head: &str, items: &[&str]) -> String {
        let line = format!("{head} {}", items.join(COMMA));
        if line.chars().count() <= WIDTH {
            return line;
        }
        let lines: String = items.iter().map(|item| [INDENT, item, ",", LF].concat()).collect();
        format!("{head} ({LF}{lines})")
    }

    fn written(&self, items: &[&Item]) -> String {
        let texts: Vec<&str> = items.iter().map(|item| item.text.as_str()).collect();
        Self::wrapped(&self.head, &texts)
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

impl Guard {
    fn of(path: &Path, text: &str, node: &Syntax<'_>, line: usize) -> Result<Self, Refusal> {
        let placeless = || Refusal::Placeless {
            path: path.to_owned(),
            line,
        };
        let condition = node.field(CONDITION).ok_or_else(placeless)?;
        let needs = match &*condition.kind() {
            IDENTIFIER if condition.text() == GUARD => condition.text().into_owned(),
            ATTRIBUTE if condition.field(ATTRIBUTE).is_some_and(|name| name.text() == GUARD) => condition
                .field(OBJECT)
                .filter(|object| object.kind() == IDENTIFIER)
                .map(|object| object.text().into_owned())
                .ok_or_else(placeless)?,
            _ => return Err(placeless()),
        };
        let block = node.field(CONSEQUENCE).ok_or_else(placeless)?;
        if node.children().any(|child| BRANCHES.contains(&&*child.kind())) {
            return Err(placeless());
        }
        let imports = block
            .children()
            .filter(ast_grep_core::Node::is_named)
            .map(|child| match &*child.kind() {
                IMPORT | FROM => Ok((child.range(), Statement::of(path, &child, line)?)),
                _ => Err(placeless()),
            })
            .collect::<Result<Vec<_>, Refusal>>()?;
        let first = imports.first().ok_or_else(placeless)?.0.start;
        let indent = text[..first].rsplit(LF).next().unwrap_or_default().to_owned();
        if !indent.trim().is_empty() {
            return Err(placeless());
        }
        Ok(Self {
            head: text[node.range().start..block.range().start].trim_end().to_owned(),
            indent,
            needs,
            imports,
        })
    }

    fn written(&self, lines: &[String]) -> String {
        lines
            .iter()
            .fold(self.head.clone(), |all, line| format!("{all}{LF}{}{line}", self.indent))
    }

    /// What stays of the block in the entity module: the statements the entity module keeps.
    fn after(&self, text: &str, by_companions: &BTreeSet<&str>, by_retained: &BTreeSet<&str>) -> Fate {
        let fates: Vec<Fate> = self
            .imports
            .iter()
            .map(|(_, statement)| statement.after(by_companions, by_retained))
            .collect();
        if fates.iter().all(|fate| matches!(fate, Fate::Keep)) {
            return Fate::Keep;
        }
        let lines: Vec<String> = self
            .imports
            .iter()
            .zip(fates)
            .filter_map(|((range, _), fate)| match fate {
                Fate::Keep => Some(text[range.clone()].to_owned()),
                Fate::Replace(line) => Some(line),
                Fate::Drop => None,
            })
            .collect();
        if lines.is_empty() {
            Fate::Drop
        } else {
            Fate::Replace(self.written(&lines))
        }
    }

    /// What goes to `models.py`: the statements a companion reads, none when no companion reads any.
    fn moved(&self, text: &str, by_companions: &BTreeSet<&str>) -> Option<String> {
        let lines: Vec<String> = self
            .imports
            .iter()
            .filter_map(|(range, statement)| {
                let used = statement.moved(by_companions);
                (!used.is_empty()).then(|| {
                    if used.len() == statement.items.len() {
                        text[range.clone()].to_owned()
                    } else {
                        statement.written(&used)
                    }
                })
            })
            .collect();
        (!lines.is_empty()).then(|| self.written(&lines))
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

    /// The name a `type X = ...` statement binds.
    fn aliased(node: &Syntax<'_>) -> Vec<String> {
        node.field(LEFT)
            .and_then(|left| left.dfs().find(|name| name.kind() == IDENTIFIER))
            .map(|name| name.text().into_owned())
            .into_iter()
            .collect()
    }

    /// Whether a statement is a constant a split may carry: an assignment of names written in capitals, or annotated
    /// `Final`, whose value holds no lambda, await or comprehension. A call is let through here and judged by
    /// `Self::calling`, which knows what the module's names are.
    fn constant(node: &Syntax<'_>) -> bool {
        let Some(inner) = node.children().find(ast_grep_core::Node::is_named) else {
            return false;
        };
        let Some(left) = inner.field(LEFT) else {
            return false;
        };
        let finalised = inner.field(ANNOTATION).is_some_and(|annotation| {
            annotation
                .text()
                .split(|letter: char| !(letter.is_alphanumeric() || letter == UNDERSCORE))
                .any(|word| word == FINAL)
        });
        let named = |name: &str| {
            !name.starts_with(UNDERSCORE)
                && (finalised
                    || (name.chars().any(char::is_uppercase)
                        && name
                            .chars()
                            .all(|letter| letter.is_uppercase() || letter.is_ascii_digit() || letter == UNDERSCORE)))
        };
        left.dfs()
            .filter(|name| name.kind() == IDENTIFIER)
            .all(|name| named(&name.text()))
            && inner
                .field(RIGHT)
                .is_none_or(|value| value.dfs().all(|part| !EFFECTS.contains(&&*part.kind())))
    }

    /// The callee, written out, of a statement that declares a name in `CapWords` by one call: `Ref = f(...)` or
    /// `Ref: T = a.f(...)`. Whether the callee is a type factory is for `Self::calling`, which has the imports.
    fn declared(node: &Syntax<'_>) -> Option<String> {
        let inner = node.children().find(ast_grep_core::Node::is_named)?;
        let left = inner.field(LEFT).filter(|left| left.kind() == IDENTIFIER)?;
        let name = left.text();
        (!name.starts_with(UNDERSCORE) && name.starts_with(char::is_uppercase))
            .then_some(())
            .and_then(|()| inner.field(RIGHT))
            .filter(|value| value.kind() == CALL)
            .and_then(|call| call.field(CALLEE))
            .filter(|callee| Self::rooted(callee).is_some())
            .map(|callee| callee.text().into_owned())
    }

    /// The name a callee begins with: `a` for `a(...)` and for `a.b.c(...)`.
    fn rooted(callee: &Syntax<'_>) -> Option<String> {
        match &*callee.kind() {
            IDENTIFIER => Some(callee.text().into_owned()),
            ATTRIBUTE => callee.field(OBJECT).and_then(|object| Self::rooted(&object)),
            _ => None,
        }
    }

    /// The names the calls of a statement begin with; none when it does not call.
    fn callees(node: &Syntax<'_>) -> Option<BTreeSet<String>> {
        let calls: Vec<Syntax<'_>> = node.dfs().filter(|part| part.kind() == CALL).collect();
        (!calls.is_empty()).then(|| {
            calls
                .iter()
                .filter_map(|call| call.field(CALLEE).and_then(|callee| Self::rooted(&callee)))
                .collect()
        })
    }

    fn part(
        path: &Path,
        text: &str,
        node: &Syntax<'_>,
        suffix: &str,
        line: usize,
    ) -> Result<(Part, Vec<String>), Refusal> {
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
            ALIAS_STATEMENT => Ok((Part::Retained, Self::aliased(node))),
            IF => Ok((Part::Guard(Guard::of(path, text, node, line)?), Vec::new())),
            _ => Err(placeless()),
        }
    }

    /// A constant that calls is model data only where it calls what moves with it: each callee is an import of the
    /// module or a constant or companion that moves, and no name it reads stays in the entity module (a builtin
    /// such as `str` is no name of the module). Its evaluation then moves from the entity module's import to
    /// `models.py`'s, which is safe: the entity module imports `models.py` before it reads a name that moved, the
    /// imports the call needs move with it, and what it calls is no code of the module. A call to a function of the
    /// module, or to anything no import serves, keeps the constant in the entity module.
    fn calling(units: &mut [Unit]) {
        let imported: BTreeSet<String> = units
            .iter()
            .flat_map(|unit| match &unit.part {
                Part::Import(statement) => statement.items.iter().map(|item| item.binding.clone()).collect(),
                _ => Vec::new(),
            })
            .collect();
        let origins: BTreeMap<String, String> = units
            .iter()
            .flat_map(|unit| match &unit.part {
                Part::Import(statement) => statement
                    .items
                    .iter()
                    .map(|item| (item.binding.clone(), statement.origin(item)))
                    .collect(),
                _ => Vec::new(),
            })
            .collect();
        let bound: BTreeSet<String> = units.iter().flat_map(|unit| unit.binds.iter().cloned()).collect();
        let resolves = |callee: &str| {
            let (root, rest) = callee
                .split_once(DOT)
                .map_or((callee, None), |(root, rest)| (root, Some(rest)));
            origins.get(root).is_some_and(|origin| {
                Factory::declares(&rest.map_or_else(|| origin.clone(), |rest| format!("{origin}{DOT}{rest}")))
            })
        };
        let served = |name: &String, moving: &BTreeSet<String>| {
            imported.contains(name) || moving.contains(name) || (Factory::immutable(name) && !bound.contains(name))
        };
        for unit in units.iter_mut() {
            unit.constant = unit.constant || unit.declaration.as_deref().is_some_and(&resolves);
        }
        loop {
            let (moving, staying): (Vec<&Unit>, Vec<&Unit>) =
                units.iter().partition(|unit| unit.companion() || unit.constant);
            let names = |those: &[&Unit]| -> BTreeSet<String> {
                those.iter().flat_map(|unit| unit.binds.iter().cloned()).collect()
            };
            let (moving, staying) = (names(&moving), names(&staying));
            let unserved: Vec<usize> = units
                .iter()
                .enumerate()
                .filter(|(_, unit)| unit.constant)
                .filter(|(_, unit)| {
                    unit.callees.as_ref().is_some_and(|callees| {
                        callees.iter().any(|name| !served(name, &moving))
                            || unit.reads.iter().any(|name| staying.contains(name))
                    })
                })
                .map(|(at, _)| at)
                .collect();
            if unserved.is_empty() {
                break;
            }
            for at in unserved {
                units[at].constant = false;
            }
        }
    }

    /// A constant is model data: the ones a companion reads, and those they read in turn, join the companions.
    fn promote(units: &mut [Unit]) {
        let mut moved: BTreeSet<usize> = BTreeSet::new();
        loop {
            let wanted: BTreeSet<&str> = units
                .iter()
                .enumerate()
                .filter(|(at, unit)| unit.companion() || moved.contains(at))
                .flat_map(|(_, unit)| unit.reads.iter().map(String::as_str))
                .collect();
            let next: BTreeSet<usize> = units
                .iter()
                .enumerate()
                .filter(|(_, unit)| unit.constant && unit.binds.iter().any(|name| wanted.contains(name.as_str())))
                .map(|(at, _)| at)
                .collect();
            if next == moved {
                break;
            }
            moved = next;
        }
        for at in moved {
            units[at].part = Part::Companion;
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
            let (part, binds) = Self::part(path, text, &node, suffix, rows.start + 1)?;
            let constant = matches!(part, Part::Retained) && (node.kind() == ALIAS_STATEMENT || Self::constant(&node));
            let declaration = (matches!(part, Part::Retained) && !constant)
                .then(|| Self::declared(&node))
                .flatten();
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
                constant,
                callees: Self::callees(&node),
                declaration,
            });
        }
        Self::calling(&mut units);
        Self::promote(&mut units);
        Ok(Self { path, text, units })
    }

    /// The blank lines between two points of the text.
    fn gap(&self, from: usize, to: usize) -> usize {
        self.text[from..to].matches(LF).count()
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

    fn fate(&self, unit: &Unit, by_companions: &BTreeSet<&str>, by_retained: &BTreeSet<&str>) -> Fate {
        match &unit.part {
            Part::Companion => Fate::Drop,
            Part::Import(statement) => statement.after(by_companions, by_retained),
            Part::Guard(guard) => match guard.after(self.text, by_companions, by_retained) {
                Fate::Replace(text) => Fate::Replace(self.eol(&text)),
                fate => fate,
            },
            _ => Fate::Keep,
        }
    }

    /// What a fate leaves of a unit.
    fn written(&self, at: usize, fate: &Fate) -> String {
        match fate {
            Fate::Keep => self.slice(&self.units[at]).to_owned(),
            Fate::Replace(text) => text.clone(),
            Fate::Drop => String::new(),
        }
    }

    /// The import of the companions the entity module reads, put where isort puts a first-party import: among the
    /// module's own, in order, or in a section of its own after the others; failing any import, after the docstring,
    /// or at the top. Its fate is adjusted where it lands.
    fn imported(&self, statement: &str, models: &str, fates: &mut [Fate]) -> Option<(Range<usize>, String)> {
        let root = models.split(DOT).next().unwrap_or_default();
        let kept: Vec<usize> = (0..self.units.len())
            .filter(|&at| {
                !matches!(fates[at], Fate::Drop) && matches!(self.units[at].part, Part::Import(_) | Part::Future)
            })
            .collect();
        let own: Vec<usize> = kept
            .iter()
            .copied()
            .filter(|&at| matches!(&self.units[at].part, Part::Import(found) if found.within(root)))
            .collect();
        let before = own.iter().copied().find(|&at| {
            matches!(&self.units[at].part, Part::Import(found)
                if found.module.as_deref().is_some_and(|module| module.to_lowercase() > models.to_lowercase()))
        });
        let placed = match (before, own.last(), kept.last()) {
            (Some(at), ..) => Some((at, format!("{statement}{LF}{}", self.written(at, &fates[at])))),
            (None, Some(&at), _) | (None, None, Some(&at)) => {
                let gap = if own.is_empty() { SUCCESSION } else { LF };
                Some((at, format!("{}{gap}{statement}", self.written(at, &fates[at]))))
            }
            _ => None,
        };
        if let Some((at, joined)) = placed {
            fates[at] = Fate::Replace(self.eol(&joined));
            return None;
        }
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
            let joined = match (&self.units[at].part, &fates[at]) {
                (Part::Docstring, _) => format!("{}{SUCCESSION}{statement}", self.slice(&self.units[at])),
                (_, Fate::Drop) => statement.to_owned(),
                _ => format!("{}{LF}{statement}", self.written(at, &fates[at])),
            };
            fates[at] = Fate::Replace(self.eol(&joined));
            return None;
        }
        let first = self.units.iter().find(|unit| unit.retained())?;
        Some((first.start..first.start, self.eol(&format!("{statement}{BLANKS}"))))
    }

    /// The edits the fates make: a unit replaced where it stands, a run of units dropped with the smaller of the two
    /// gaps around it, or, at the end, with the gap before it.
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
                        (Some(next), Some(before))
                            if self.gap(self.units[before].node.end, self.units[at].start)
                                < self.gap(self.units[end - 1].node.end, next.start) =>
                        {
                            self.units[before].node.end..self.units[end - 1].node.end
                        }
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
                Part::Guard(guard) => guard.moved(self.text, by_companions).map(|text| (unit, text)),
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
        let companions: Vec<&Unit> = self.units.iter().filter(|unit| unit.companion()).collect();
        let body = companions.iter().enumerate().fold(String::new(), |all, (at, unit)| {
            let piece = &self.text[unit.start..unit.node.end];
            let between = at
                .checked_sub(1)
                .map(|before| &self.text[companions[before].node.end..unit.start]);
            match between {
                None => piece.to_owned(),
                // ### Constants side by side keep the lines the module left between them.
                Some(gap) if unit.constant && companions[at - 1].constant && gap.trim().is_empty() => {
                    format!("{all}{gap}{piece}")
                }
                Some(_) => format!("{all}{BLANKS}{piece}"),
            }
        });
        // ### A constant after the imports is set off by one blank line, a class or a function by two.
        let after = if companions.first().is_some_and(|unit| unit.constant) {
            SUCCESSION
        } else {
            BLANKS
        };
        self.eol(&if imports.is_empty() {
            format!("{body}{LF}")
        } else {
            format!("{imports}{after}{body}{LF}")
        })
    }

    /// Where each name of the module goes: the names it defines to the module that holds them, a name it only imports
    /// to where the import ends up — the entity module wins a patch target, where the entity reads it.
    fn routes(&self, by_companions: &BTreeSet<&str>, by_retained: &BTreeSet<&str>) -> BTreeMap<String, Home> {
        let imported = self.units.iter().flat_map(|unit| match &unit.part {
            Part::Import(statement) => statement.items.iter().collect::<Vec<_>>(),
            Part::Guard(guard) => guard
                .imports
                .iter()
                .flat_map(|(_, statement)| &statement.items)
                .collect(),
            _ => Vec::new(),
        });
        let imports = imported.map(|item| {
            let stays = by_retained.contains(item.binding.as_str()) || !by_companions.contains(item.binding.as_str());
            (item.binding.clone(), if stays { Home::Entity } else { Home::Models })
        });
        let defined = self.units.iter().flat_map(|unit| {
            let home = if unit.companion() { Home::Models } else { Home::Entity };
            unit.binds.iter().map(move |name| (name.clone(), home))
        });
        imports.chain(defined).collect()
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
        let mut by_companions: BTreeSet<&str> = companions
            .iter()
            .flat_map(|unit| unit.reads.iter().map(String::as_str))
            .collect();
        let mut by_retained: BTreeSet<&str> = retained
            .iter()
            .flat_map(|unit| unit.reads.iter().map(String::as_str))
            .collect();
        let guards: Vec<&Guard> = self
            .units
            .iter()
            .filter_map(|unit| match &unit.part {
                Part::Guard(guard) => Some(guard),
                _ => None,
            })
            .collect();
        // ### A block is read by the files that keep a statement of it, which need the name that makes it a guard.
        for guard in guards {
            if !matches!(guard.after(self.text, &by_companions, &by_retained), Fate::Drop) {
                by_retained.insert(&guard.needs);
            }
            if guard.moved(self.text, &by_companions).is_some() {
                by_companions.insert(&guard.needs);
            }
        }
        let mut fates: Vec<Fate> = self
            .units
            .iter()
            .map(|unit| self.fate(unit, &by_companions, &by_retained))
            .collect();
        let used: Vec<&str> = companions
            .iter()
            .flat_map(|unit| unit.binds.iter().map(String::as_str))
            .filter(|name| by_retained.contains(name))
            .collect::<BTreeSet<&str>>()
            .into_iter()
            .collect();
        let inserted = (!used.is_empty())
            .then(|| {
                self.imported(
                    &Statement::wrapped(&format!("from {models} import"), &used),
                    models,
                    &mut fates,
                )
            })
            .flatten();
        let mut edits = self.layout(&fates);
        edits.extend(inserted);
        Ok(Division {
            edits,
            models: self.models(&by_companions),
            routes: self.routes(&by_companions, &by_retained),
        })
    }
}
