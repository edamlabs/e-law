use std::collections::BTreeSet;
use std::path::Path;

use law_model::Edit;

use crate::lines::Lines;
use crate::source::Syntax;

const CLASS: &str = "class_definition";
const FUNCTION: &str = "function_definition";
const DECORATED: &str = "decorated_definition";
const STATEMENT: &str = "expression_statement";
const ASSIGNMENT: &str = "assignment";
const AUGMENTED: &str = "augmented_assignment";
const ALIAS: &str = "type_alias_statement";
const IMPORT: &str = "import_statement";
const FROM: &str = "import_from_statement";
const FUTURE: &str = "future_import_statement";
const ALIASED: &str = "aliased_import";
const DOTTED: &str = "dotted_name";
const COMMENT: &str = "comment";
const IDENTIFIER: &str = "identifier";
const ATTRIBUTE: &str = "attribute";
const KEYWORD: &str = "keyword_argument";
const NAME: &str = "name";
const ALIAS_NAME: &str = "alias";
const DEFINITION: &str = "definition";
const LEFT: &str = "left";
const RIGHT: &str = "right";
const TYPE: &str = "type";
const PARAMETERS: &str = "type_parameters";
const PATTERNS: [&str; 4] = ["pattern_list", "tuple_pattern", "list_pattern", "list_splat_pattern"];
const DOT: char = '.';
const HASH: char = '#';
const SECTION: &str = "#####";

/// Where a hoist looks: the top level of a module, whose constants sit above its first class or function, or the
/// body of a class, whose attributes sit above its first method.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Level {
    Module,
    Body,
}

/// A statement below the first definition of its level that reads none above it: what it binds, what it sits
/// below, and the edits that hoist every movable statement of its container, when it is one of them.
pub(crate) struct Stray<'a> {
    pub(crate) node: Syntax<'a>,
    pub(crate) detail: String,
    pub(crate) edits: Option<Vec<Edit>>,
}

/// The statements of one container, each with the names it binds.
struct Hoist<'a, 'b> {
    level: Level,
    lines: &'b Lines<'b>,
    nodes: Vec<Syntax<'a>>,
    binds: Vec<BTreeSet<String>>,
}

struct Names;

impl Names {
    fn definition<'a>(node: &Syntax<'a>) -> Syntax<'a> {
        match &*node.kind() {
            DECORATED => node.field(DEFINITION).unwrap_or_else(|| node.clone()),
            _ => node.clone(),
        }
    }

    fn targets(node: &Syntax<'_>, names: &mut BTreeSet<String>) {
        match &*node.kind() {
            IDENTIFIER => {
                names.insert(node.text().into_owned());
            }
            kind if PATTERNS.contains(&kind) => node.named_children().for_each(|child| Self::targets(&child, names)),
            _ => {}
        }
    }

    fn assignment(node: &Syntax<'_>, names: &mut BTreeSet<String>) {
        node.field(LEFT).iter().for_each(|left| Self::targets(left, names));
        node.field(RIGHT)
            .filter(|right| right.kind() == ASSIGNMENT)
            .iter()
            .for_each(|right| Self::assignment(right, names));
    }

    fn imported(node: &Syntax<'_>) -> Option<String> {
        match &*node.kind() {
            ALIASED => node.field(ALIAS_NAME).map(|alias| alias.text().into_owned()),
            DOTTED => node.text().split(DOT).next().map(str::to_owned),
            _ => None,
        }
    }

    /// The names a statement binds; a statement of a kind not read here, every name it holds.
    fn binds(node: &Syntax<'_>) -> BTreeSet<String> {
        let mut names = BTreeSet::new();
        match &*node.kind() {
            CLASS | FUNCTION | DECORATED => {
                names.extend(Self::definition(node).field(NAME).map(|name| name.text().into_owned()));
            }
            STATEMENT => node
                .named_children()
                .filter(|child| child.kind() == ASSIGNMENT || child.kind() == AUGMENTED)
                .for_each(|child| Self::assignment(&child, &mut names)),
            ALIAS => names.extend(
                node.field(LEFT)
                    .and_then(|left| left.dfs().find(|name| name.kind() == IDENTIFIER))
                    .map(|name| name.text().into_owned()),
            ),
            IMPORT | FROM => names.extend(node.field_children(NAME).filter_map(|name| Self::imported(&name))),
            FUTURE | COMMENT => {}
            _ => names.extend(Self::identifiers(node)),
        }
        names
    }

    fn read(node: &Syntax<'_>) -> bool {
        node.parent().is_none_or(|parent| {
            let field = match &*parent.kind() {
                ATTRIBUTE => ATTRIBUTE,
                KEYWORD => NAME,
                _ => return true,
            };
            parent.field(field).is_none_or(|bound| bound.range() != node.range())
        })
    }

    fn identifiers(node: &Syntax<'_>) -> impl Iterator<Item = String> {
        node.dfs()
            .filter(|name| name.kind() == IDENTIFIER && Self::read(name))
            .map(|name| name.text().into_owned())
    }

    /// The names a constant's value reads, and its annotation's when asked: a superset, for a name a comprehension or
    /// a lambda binds is read too.
    fn reads(node: &Syntax<'_>, annotated: bool) -> BTreeSet<String> {
        let parts: Vec<Syntax<'_>> = match &*node.kind() {
            ALIAS => [node.field(RIGHT), node.field(PARAMETERS)]
                .into_iter()
                .flatten()
                .collect(),
            _ => node
                .named_children()
                .filter(|child| child.kind() == ASSIGNMENT)
                .flat_map(|assignment| {
                    let annotation = annotated.then(|| assignment.field(TYPE)).flatten();
                    [assignment.field(RIGHT), annotation]
                })
                .flatten()
                .collect(),
        };
        parts.iter().flat_map(Self::identifiers).collect()
    }
}

impl Level {
    fn definition(node: &Syntax<'_>) -> bool {
        matches!(&*node.kind(), CLASS | FUNCTION | DECORATED)
    }

    fn boundary(self, node: &Syntax<'_>) -> bool {
        match self {
            Self::Module => Self::definition(node),
            Self::Body => Self::definition(node) && Names::definition(node).kind() == FUNCTION,
        }
    }

    fn constant(node: &Syntax<'_>) -> bool {
        node.kind() == ALIAS
            || node.kind() == STATEMENT
                && node
                    .named_children()
                    .next()
                    .is_some_and(|child| child.kind() == ASSIGNMENT)
    }

    /// What closes the statements hoisted to the head of a container with nothing above them: the blank rows its
    /// level keeps before a definition.
    fn closing(self) -> &'static str {
        match self {
            Self::Module => "\n\n\n",
            Self::Body => "\n\n",
        }
    }
}

impl<'a> Stray<'a> {
    /// The statements of a container out of place at its level, each with the edits that hoist every movable one,
    /// when it is movable.
    pub(crate) fn of(container: &Syntax<'a>, level: Level, lines: &Lines<'_>, path: &Path) -> Vec<Self> {
        Hoist::new(container, level, lines).run(path)
    }
}

impl<'a, 'b> Hoist<'a, 'b> {
    fn new(container: &Syntax<'a>, level: Level, lines: &'b Lines<'b>) -> Self {
        let nodes: Vec<Syntax<'a>> = container
            .named_children()
            .filter(|node| node.kind() != COMMENT)
            .collect();
        let binds = nodes.iter().map(Names::binds).collect();
        Self {
            level,
            lines,
            nodes,
            binds,
        }
    }

    /// The constants below the first definition whose value and annotation read no definition above them, nor a
    /// constant that stays: an annotation is evaluated at assignment by a runtime checker (beartype's claw), so a
    /// constant annotated by a class below stays below it.
    fn strays(&self, first: usize) -> Vec<usize> {
        let mut above = BTreeSet::new();
        let mut moved = Vec::new();
        for (at, node) in self.nodes.iter().enumerate() {
            let stays = Level::definition(node)
                || at > first
                    && Level::constant(node)
                    && Names::reads(node, true).iter().any(|name| above.contains(name));
            match (stays, at > first && Level::constant(node)) {
                (true, _) => above.extend(self.binds[at].iter().cloned()),
                (false, true) => moved.push(at),
                (false, false) => {}
            }
        }
        moved
    }

    /// The strays that move safely, in order: none reads a name bound below its new place but by a stray moved
    /// before it, and none rebinds a name bound above its old place.
    fn movable(&self, first: usize, strays: &[usize]) -> Vec<usize> {
        let mut moved: Vec<usize> = Vec::new();
        for &stray in strays {
            let kept = |at: &usize| *at != stray && !moved.contains(at);
            let below: BTreeSet<&String> = (first..self.nodes.len())
                .filter(kept)
                .flat_map(|at| &self.binds[at])
                .collect();
            let before: BTreeSet<&String> = (0..stray).filter(kept).flat_map(|at| &self.binds[at]).collect();
            let free = Names::reads(&self.nodes[stray], true)
                .iter()
                .all(|name| !below.contains(name))
                && self.binds[stray].iter().all(|name| !before.contains(name));
            if free {
                moved.push(stray);
            }
        }
        moved
    }

    /// The edits that hoist the movable strays: each cut from below the node before it to its own end, all set down
    /// together after the last statement above the first definition, or at the head of the container.
    /// The row a stray's block starts at: the row below the node before it, or below the last section header between
    /// them — a header heads what follows the stray, and stays with it.
    fn head(&self, at: usize) -> usize {
        let after = Lines::last(&self.nodes[at - 1]) + 1;
        (after..Lines::first(&self.nodes[at]))
            .rev()
            .find(|row| self.lines.row(*row).trim_start().starts_with(SECTION))
            .map_or(after, |row| row + 1)
    }

    fn edits(&self, path: &Path, first: usize, moved: &[usize]) -> Vec<Edit> {
        let lines = self.lines;
        let blocks: Vec<String> = moved
            .iter()
            .map(|&at| lines.block(self.head(at), Lines::last(&self.nodes[at]), |_| true))
            .collect();
        let anchor = first.checked_sub(1).map(|at| &self.nodes[at]);
        let (bytes, text) = if let Some(node) = anchor {
            let at = lines.end(Lines::last(node));
            let separator = if Level::constant(node) { "\n" } else { "\n\n" };
            (at..at, format!("{separator}{}", blocks.join("\n")))
        } else {
            let start = Lines::first(&self.nodes[first]);
            let row = (0..start)
                .rev()
                .take_while(|row| lines.row(*row).trim_start().starts_with(HASH))
                .last()
                .unwrap_or(start);
            let at = lines.start(row);
            (at..at, format!("{}{}", blocks.join("\n"), self.level.closing()))
        };
        let cuts = moved.iter().map(|&at| Edit::Replace {
            path: path.to_owned(),
            bytes: lines.end(self.head(at) - 1)..lines.end(Lines::last(&self.nodes[at])),
            text: String::new(),
        });
        std::iter::once(Edit::Replace {
            path: path.to_owned(),
            bytes,
            text,
        })
        .chain(cuts)
        .collect()
    }

    fn name(node: &Syntax<'_>) -> String {
        Names::definition(node)
            .field(NAME)
            .map(|name| name.text().into_owned())
            .unwrap_or_default()
    }

    fn run(self, path: &Path) -> Vec<Stray<'a>> {
        let Some(first) = self.nodes.iter().position(|node| self.level.boundary(node)) else {
            return Vec::new();
        };
        let strays = self.strays(first);
        let moved = self.movable(first, &strays);
        let edits = (!moved.is_empty()).then(|| self.edits(path, first, &moved));
        let under = Self::name(&self.nodes[first]);
        strays
            .iter()
            .map(|&at| {
                let names: Vec<&str> = self.binds[at].iter().map(String::as_str).collect();
                Stray {
                    node: self.nodes[at].clone(),
                    detail: format!("{} sits below {under}", names.join(", ")),
                    edits: moved.contains(&at).then(|| edits.clone()).flatten(),
                }
            })
            .collect()
    }
}
