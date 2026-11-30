use std::collections::BTreeSet;
use std::path::Path;

use law_model::{Alone, Body, Edit, Safety, Split};

use crate::lines::Lines;
use crate::source::Syntax;

const FUNCTION: &str = "function_definition";
const DECORATED: &str = "decorated_definition";
const COMMENT: &str = "comment";
const NAME: &str = "name";
const DEFINITION: &str = "definition";
const UNDERSCORE: char = '_';
const DUNDER: &str = "__";
const SPACE: char = ' ';
const RULE: &str = "no rule";
const COLON: &str = ":";
const BODY: &str = "body";

/// Which section a method belongs to.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Side {
    Private,
    Public,
}

/// A method of a class body: where it sits among the body's statements, its name and its side.
struct Method {
    at: usize,
    name: String,
    side: Side,
}

/// A class body out of its sections: what is wrong, and the edits that lay it out again with the safety they carry,
/// when its methods can be laid out.
pub(crate) struct Unsectioned {
    pub(crate) detail: String,
    pub(crate) fix: Option<(Safety, Vec<Edit>)>,
}

/// The headers a body is judged against: over the privates (with the rule above the publics' header) or none.
struct Headers<'s> {
    private: Option<(&'s str, &'s str)>,
    public: &'s str,
}

/// One class body read for its sections.
struct Sections<'a, 'b> {
    lines: &'b Lines<'b>,
    nodes: Vec<Syntax<'a>>,
    methods: Vec<Method>,
    indent: String,
    top: usize,
}

impl Side {
    fn of(name: &str) -> Self {
        let dunder = name.len() > 2 * DUNDER.len() && name.starts_with(DUNDER) && name.ends_with(DUNDER);
        match name.starts_with(UNDERSCORE) && !dunder {
            true => Self::Private,
            false => Self::Public,
        }
    }
}

impl Headers<'_> {
    /// Whether a row is a header of this layout, as written or in a longer form of it (`##### PRIVATE METHODS
    /// #####`): the fix drops both before it writes the headers again.
    fn variant(header: &str, row: &str) -> bool {
        let row = row.trim();
        header
            .rsplit_once(SPACE)
            .is_some_and(|(open, close)| row.starts_with(open) && row.ends_with(close) && row.len() > close.len())
    }

    fn dropped(&self, row: &str) -> bool {
        Self::variant(self.public, row)
            || self
                .private
                .is_some_and(|(private, rule)| Self::variant(private, row) || row.trim() == rule)
    }
}

impl<'a, 'b> Sections<'a, 'b> {
    fn new(class: &Syntax<'a>, block: &Syntax<'a>, preamble: &[String], lines: &'b Lines<'b>) -> Self {
        let nodes: Vec<Syntax<'a>> = block.named_children().filter(|node| node.kind() != COMMENT).collect();
        let methods = nodes
            .iter()
            .enumerate()
            .filter_map(|(at, node)| {
                let definition = match &*node.kind() {
                    DECORATED => node.field(DEFINITION)?,
                    _ => node.clone(),
                };
                let name = (definition.kind() == FUNCTION)
                    .then(|| definition.field(NAME))
                    .flatten()?
                    .text()
                    .into_owned();
                let side = Side::of(&name);
                (!preamble.contains(&name)).then_some(Method { at, name, side })
            })
            .collect();
        let indent = nodes
            .first()
            .map(|node| {
                lines
                    .row(Lines::first(node))
                    .chars()
                    .take_while(|char| char.is_whitespace())
                    .collect()
            })
            .unwrap_or_default();
        let colon = class
            .children()
            .find(|token| token.kind() == COLON)
            .map_or_else(|| block.start_pos().line(), |token| token.start_pos().line());
        let top = colon + 1;
        Self {
            lines,
            nodes,
            methods,
            indent,
            top,
        }
    }

    fn count(&self, side: Side) -> usize {
        self.methods
            .iter()
            .filter(|method| method.side == side)
            .map(|method| method.name.as_str())
            .collect::<BTreeSet<_>>()
            .len()
    }

    /// The row of the header nearest above a method, among the two of the layout, and which it is; the body's rows
    /// start below the class's colon.
    fn header(&self, method: &Method, private: &str, public: &str) -> Option<(usize, Side)> {
        let start = Lines::first(&self.nodes[method.at]);
        (self.top..start).rev().find_map(|row| {
            let text = self.lines.row(row);
            let written = text.strip_prefix(self.indent.as_str())?.trim_end();
            match written {
                _ if written == private => Some((row, Side::Private)),
                _ if written == public => Some((row, Side::Public)),
                _ => None,
            }
        })
    }

    /// The row above a header that is not blank.
    fn above(&self, row: usize) -> Option<&str> {
        (self.top..row)
            .rev()
            .map(|row| self.lines.row(row).trim())
            .find(|text| !text.is_empty())
    }

    fn faults(&self, headers: &Headers<'_>) -> Vec<String> {
        let private = headers.private.map_or("", |(private, _)| private);
        let misplaced = |side: Side, header: &str| {
            self.methods
                .iter()
                .find(|method| {
                    method.side == side
                        && self.header(method, private, headers.public).map(|(_, side)| side) != Some(side)
                })
                .map(|method| format!("{} is not under `{header}`", method.name))
        };
        let ruled = headers.private.and_then(|(_, rule)| {
            let public = self.methods.iter().find(|method| method.side == Side::Public)?;
            let (row, _) = self
                .header(public, private, headers.public)
                .filter(|(_, side)| *side == Side::Public)?;
            (self.above(row) != Some(rule)).then(|| format!("{RULE} over `{}`", headers.public))
        });
        [
            headers
                .private
                .and_then(|(private, _)| misplaced(Side::Private, private)),
            misplaced(Side::Public, headers.public),
            ruled,
        ]
        .into_iter()
        .flatten()
        .collect()
    }

    /// The body laid out again: from the end of what precedes its first method to the end of its last, every
    /// method with the comments above it, the old headers dropped, privates first; none when anything but a method
    /// sits among them.
    fn fix(&self, headers: &Headers<'_>, path: &Path) -> Option<(Safety, Vec<Edit>)> {
        let first = self.methods.first()?.at;
        let laid = self.nodes[first..]
            .iter()
            .enumerate()
            .all(|(at, _)| self.methods.iter().any(|method| method.at == first + at));
        let lines = self.lines;
        let after = |at: usize| (at > 0).then(|| Lines::last(&self.nodes[at - 1]));
        let block = |method: &Method| {
            let from = after(method.at).map_or(self.top, |row| row + 1);
            let to = Lines::last(&self.nodes[method.at]);
            lines.block(from, to, |row| !headers.dropped(row))
        };
        let side = |side: Side| -> Vec<String> {
            self.methods
                .iter()
                .filter(|method| method.side == side)
                .map(block)
                .collect()
        };
        let indent = &self.indent;
        let publics = side(Side::Public).join("\n\n");
        let text = match headers.private {
            Some((private, rule)) => format!(
                "{indent}{private}\n\n{}\n\n{indent}{rule}\n\n{indent}{}\n\n{publics}",
                side(Side::Private).join("\n\n"),
                headers.public
            ),
            None => format!("{indent}{}\n\n{publics}", headers.public),
        };
        let end = lines.end(Lines::last(self.nodes.last()?));
        let (start, text) = match after(first) {
            Some(row) => (lines.end(row), format!("\n\n{text}")),
            None => (lines.start(self.top), text),
        };
        let ordered = self
            .methods
            .windows(2)
            .all(|pair| !(pair[0].side == Side::Public && pair[1].side == Side::Private));
        let safety = if ordered { Safety::Safe } else { Safety::Unsafe };
        let edit = Edit::Replace {
            path: path.to_owned(),
            bytes: start..end,
            text,
        };
        laid.then(|| (safety, vec![edit]))
    }

    fn judge(&self, headers: &Headers<'_>, path: &Path) -> Option<Unsectioned> {
        let faults = self.faults(headers);
        (!faults.is_empty()).then(|| Unsectioned {
            detail: faults.join("; "),
            fix: self.fix(headers, path),
        })
    }
}

impl Unsectioned {
    /// A class body's sections as the spec asks them: split when it has private and public methods, alone when it
    /// has public ones only, so many at least.
    pub(crate) fn of(class: &Syntax<'_>, body: &Body, lines: &Lines<'_>, path: &Path) -> Vec<Self> {
        let Some(block) = class.field(BODY) else {
            return Vec::new();
        };
        let sections = Sections::new(class, &block, &body.preamble, lines);
        let (privates, publics) = (sections.count(Side::Private), sections.count(Side::Public));
        let split =
            body.split
                .as_ref()
                .filter(|_| privates > 0 && publics > 0)
                .map(|Split { private, public, rule }| Headers {
                    private: Some((private.as_str(), rule.as_str())),
                    public: public.as_str(),
                });
        let alone = body
            .alone
            .as_ref()
            .filter(|Alone { least, .. }| privates == 0 && usize::try_from(*least).is_ok_and(|least| publics >= least))
            .map(|Alone { public, .. }| Headers {
                private: None,
                public: public.as_str(),
            });
        [split, alone]
            .into_iter()
            .flatten()
            .filter_map(|headers| sections.judge(&headers, path))
            .collect()
    }
}
