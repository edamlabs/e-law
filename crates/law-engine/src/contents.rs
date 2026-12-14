use std::collections::BTreeSet;
use std::path::Path;

use ast_grep_language::{LanguageExt, SupportLang};

use crate::ancestry::Ancestry;
use crate::outline::Outline;
use crate::source::Syntax;

const CLASS: &str = "class_definition";
const BASES: &str = "superclasses";
const BODY: &str = "body";
const STATEMENT: &str = "expression_statement";
const ASSIGNMENT: &str = "assignment";
const ALIAS: &str = "type_alias_statement";
const SUBSCRIPT: &str = "subscript";
const KEYWORD: &str = "keyword_argument";
const COMMENT: &str = "comment";
const UNION: &str = "binary_operator";
const OPERATOR: &str = "operator";
const BAR: &str = "|";
const TYPE: &str = "type";
const RIGHT: &str = "right";
const IDENTIFIER: &str = "identifier";
const ATTRIBUTE: &str = "attribute";
const STRING: &str = "string_content";
const TYPE_ALIAS: &str = "TypeAlias";
const DOT: char = '.';

/// The dotted names a module's types hold, spelled in full through the module's own imports: what a class's base, its
/// generic argument or a field's annotation names, and what a type alias names as a union member or a generic argument
/// (`Result = Hit | Miss`, `type Page = list[Hit]`, `Ids: TypeAlias = …`) — a module that reads one of its types reads
/// what it holds. A name the module does not import is its own, and none of these.
pub(crate) struct Contents(BTreeSet<String>);

impl Contents {
    /// The names a node writes: each outermost identifier or attribute chain, and the dotted words of a quoted
    /// annotation.
    fn named(node: &Syntax<'_>) -> Vec<String> {
        node.dfs()
            .filter_map(|part| match &*part.kind() {
                IDENTIFIER | ATTRIBUTE if part.parent().is_none_or(|above| above.kind() != ATTRIBUTE) => {
                    Some(vec![part.text().split_whitespace().collect()])
                }
                STRING => Some(
                    part.text()
                        .split(|c: char| !(c.is_alphanumeric() || c == '_' || c == DOT))
                        .filter(|word| !word.is_empty())
                        .map(str::to_owned)
                        .collect(),
                ),
                _ => None,
            })
            .flatten()
            .collect()
    }

    /// What a class holds: its bases with their generic arguments — a reader of a subclass uses its base's fields —, and
    /// the annotations of the fields its body writes.
    fn class<'a>(class: &Syntax<'a>) -> Vec<Syntax<'a>> {
        let arguments = class
            .field(BASES)
            .into_iter()
            .flat_map(|bases| bases.named_children().collect::<Vec<_>>())
            .filter(|base| !matches!(&*base.kind(), KEYWORD | COMMENT));
        let fields = class
            .field(BODY)
            .into_iter()
            .flat_map(|body| body.named_children().collect::<Vec<_>>())
            .filter(|statement| statement.kind() == STATEMENT)
            .filter_map(|statement| statement.named_children().find(|child| child.kind() == ASSIGNMENT))
            .filter_map(|assignment| assignment.field(TYPE));
        arguments.chain(fields).collect()
    }

    /// What a module-level statement aliases: the value of `type X = …` or of `X: TypeAlias = …`, and of a plain
    /// assignment whose value is a union (`A | B`) or a generic (`list[A]`).
    fn alias<'a>(statement: &Syntax<'a>) -> Option<Syntax<'a>> {
        match &*statement.kind() {
            ALIAS => statement.field(RIGHT),
            STATEMENT => {
                let assignment = statement.named_children().find(|child| child.kind() == ASSIGNMENT)?;
                let value = assignment.field(RIGHT)?;
                let declared = assignment
                    .field(TYPE)
                    .is_some_and(|annotation| annotation.text().rsplit(DOT).next() == Some(TYPE_ALIAS));
                let union =
                    value.kind() == UNION && value.field(OPERATOR).is_some_and(|operator| operator.text() == BAR);
                (declared || union || value.kind() == SUBSCRIPT).then_some(value)
            }
            _ => None,
        }
    }

    /// The contents of a module's text, its relative imports anchored at `package`.
    pub(crate) fn read(path: &Path, text: &str, package: &str) -> Self {
        let tree = SupportLang::Python.ast_grep(text);
        let root = tree.root();
        let imports = Outline::new(path, &root).imports;
        let classes = root
            .dfs()
            .filter(|node| node.kind() == CLASS)
            .flat_map(|class| Self::class(&class));
        let aliases = root.children().filter_map(|statement| Self::alias(&statement));
        let spelled = classes
            .chain(aliases)
            .flat_map(|node| Self::named(&node))
            .filter_map(|name| {
                let (first, rest) = name
                    .split_once(DOT)
                    .map_or((name.as_str(), ""), |(first, rest)| (first, rest));
                let full = Ancestry::anchored(package, imports.get(first)?)?;
                Some(if rest.is_empty() {
                    full
                } else {
                    format!("{full}{DOT}{rest}")
                })
            })
            .collect();
        Self(spelled)
    }

    /// Whether it holds a name of the module: the module itself, or a name inside it.
    pub(crate) fn holds(&self, module: &str) -> bool {
        self.0
            .range(module.to_owned()..)
            .take_while(|name| name.starts_with(module))
            .any(|name| name.len() == module.len() || name[module.len()..].starts_with(DOT))
    }
}
