use std::collections::BTreeMap;

use ast_grep_language::{LanguageExt, SupportLang};

const CLASS: &str = "class_definition";
const DECORATED: &str = "decorated_definition";
const DEFINITION: &str = "definition";
const NAME: &str = "name";
const BODY: &str = "body";
const BLOCK: &str = "block";
const STATEMENT: &str = "expression_statement";
const STRING: &str = "string";
const COMMENT: &str = "comment";
const IDENTIFIER: &str = "identifier";
const OWN: &str = "Self";

/// The bodies of a module's top-level classes, each read as its tokens: no docstring, no comment, and the class's own
/// name written `Self` — two classes whose bodies read the same are one class written twice.
pub(crate) struct Bodies(pub(crate) BTreeMap<String, Vec<String>>);

impl Bodies {
    pub(crate) fn read(text: &str) -> Self {
        let tree = SupportLang::Python.ast_grep(text);
        let root = tree.root();
        let classes = root.children().filter_map(|node| match &*node.kind() {
            DECORATED => node.field(DEFINITION),
            CLASS => Some(node),
            _ => None,
        });
        Self(
            classes
                .filter(|class| class.kind() == CLASS)
                .filter_map(|class| {
                    let name = class.field(NAME)?.text().into_owned();
                    let body = class.field(BODY)?;
                    let docstrings: Vec<(usize, usize)> = body
                        .dfs()
                        .filter(|node| {
                            node.kind() == STATEMENT
                                && node.children().next().is_some_and(|first| first.kind() == STRING)
                                && node.parent().is_some_and(|parent| parent.kind() == BLOCK)
                                && node.prev().is_none()
                        })
                        .map(|node| (node.range().start, node.range().end))
                        .collect();
                    let tokens = body
                        .dfs()
                        .filter(|leaf| leaf.is_leaf() && leaf.kind() != COMMENT)
                        .filter(|leaf| {
                            let at = leaf.range().start;
                            !docstrings.iter().any(|(start, end)| (*start..*end).contains(&at))
                        })
                        .map(|leaf| {
                            let text = leaf.text().into_owned();
                            if leaf.kind() == IDENTIFIER && text == name {
                                OWN.to_owned()
                            } else {
                                text
                            }
                        })
                        .filter(|text| !text.trim().is_empty())
                        .collect();
                    Some((name, tokens))
                })
                .collect(),
        )
    }
}
