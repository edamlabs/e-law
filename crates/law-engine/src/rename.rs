use std::collections::BTreeMap;
use std::ops::Range;
use std::path::{Path, PathBuf};

use ast_grep_language::{LanguageExt, SupportLang};
use law_model::{Edit, Finding};

use crate::ancestry::Ancestry;
use crate::relocate::{
    ALIAS, ALIASED, ATTRIBUTE, DOT, FROM, IDENTIFIER, IMPORT, MODULE, Moving, NAME, Planned, RELATIVE, Refusal,
    Relocation, STRING, TYPE,
};
use crate::source::Syntax;

const CLASS: &str = "class_definition";
const TOP: &str = "module";
const DECORATED: &str = "decorated_definition";
const WILDCARD: &str = "wildcard_import";
const KEYWORD: &str = "keyword_argument";
const ASSIGNMENTS: [&str; 2] = ["assignment", "augmented_assignment"];
const LEFT: &str = "left";
const EXPORTS: &str = "__all__";

/// Byte ranges of a file and what replaces each.
type Edits = Vec<(Range<usize>, String)>;

/// How one module spells the class it takes from another: whether its own bare name is the class's, and the dotted
/// names by which it reaches the module that defines it.
#[derive(Default)]
struct Spelling {
    bare: bool,
    chains: Vec<String>,
}

impl Spelling {
    fn is_empty(&self) -> bool {
        !self.bare && self.chains.is_empty()
    }
}

impl Relocation<'_> {
    /// The top-level class a finding is at, none for one nested in a function or another class.
    fn class_of(text: &str, finding: &Finding) -> Option<String> {
        let tree = SupportLang::Python.ast_grep(text);
        let class = tree
            .root()
            .dfs()
            .find(|node| node.kind() == CLASS && node.range() == finding.span.bytes)?;
        let above = class.parent()?;
        let top = |node: &Syntax<'_>| node.kind() == TOP;
        let placed = top(&above) || (above.kind() == DECORATED && above.parent().is_some_and(|root| top(&root)));
        placed.then(|| class.field(NAME).map(|name| name.text().into_owned()))?
    }

    /// The edits of the rename of the class a finding is at, its name with the suffix added; none when the finding is
    /// at no top-level class.
    pub(crate) fn rename(&self, finding: &Finding, suffix: &str) -> Option<Planned> {
        let old = Self::class_of(&(self.read)(&finding.path)?, finding)?;
        let new = format!("{old}{suffix}");
        Some((Vec::new(), self.renamed(&finding.path, &old, &new)))
    }

    /// Whether the new name is written as an identifier anywhere in a file: the rename would merge two things.
    fn taken(path: &Path, text: &str, new: &str) -> Result<(), Refusal> {
        let tree = SupportLang::Python.ast_grep(text);
        tree.root()
            .dfs()
            .find(|node| node.kind() == IDENTIFIER && node.text() == new)
            .map_or(Ok(()), |node| {
                Err(Refusal::Taken {
                    path: path.to_owned(),
                    line: Moving::line(text, node.range().start),
                    name: new.to_owned(),
                })
            })
    }

    fn renamed(&self, path: &Path, old: &str, new: &str) -> Result<Vec<Edit>, Refusal> {
        let module = self
            .graph
            .at(path)
            .ok_or_else(|| Refusal::Unnamed { path: path.to_owned() })?;
        let moving = Moving {
            by: self,
            from: path,
            to: path,
        };
        let nodes = self.graph.nodes();
        let mut found: BTreeMap<PathBuf, Edits> = BTreeMap::new();
        let text = moving.text(path)?;
        Self::taken(path, &text, new)?;
        let own = Spelling {
            bare: true,
            chains: Vec::new(),
        };
        found.insert(path.to_owned(), Self::references(&text, old, new, &own));
        for importer in self.graph.importers(module) {
            let at = &nodes[importer].path;
            let text = moving.text(at)?;
            let (mut edits, spelling) = moving.imports(at, &text, nodes[importer].within(), old, new)?;
            if !spelling.is_empty() || !edits.is_empty() {
                Self::taken(at, &text, new)?;
            }
            edits.extend(Self::references(&text, old, new, &spelling));
            found.entry(at.clone()).or_default().extend(edits);
        }
        for literal in self.literals() {
            let named = literal
                .value
                .rsplit_once(DOT)
                .filter(|(base, last)| *last == old && base.contains(DOT) && moving.reaches(base));
            if let Some((base, _)) = named {
                let start = literal.bytes.start + base.len() + 1;
                found
                    .entry(literal.path.clone())
                    .or_default()
                    .push((start..start + old.len(), new.to_owned()));
            }
        }
        Self::pooled(
            found
                .into_iter()
                .flat_map(|(path, edits)| {
                    edits.into_iter().map(move |(bytes, text)| Edit::Replace {
                        path: path.clone(),
                        bytes,
                        text,
                    })
                })
                .collect(),
        )
    }

    /// Whether a node is the name after the dot of an attribute, or the name of a keyword argument: a word that
    /// belongs to another thing, whatever it spells.
    fn belongs(node: &Syntax<'_>) -> bool {
        node.parent().is_some_and(|parent| {
            let field = match &*parent.kind() {
                ATTRIBUTE => parent.field(ATTRIBUTE),
                KEYWORD => parent.field(NAME),
                _ => None,
            };
            field.is_some_and(|field| field.range() == node.range())
        })
    }

    /// Whether a string is an entry of `__all__`.
    fn exported(node: &Syntax<'_>) -> bool {
        node.ancestors().any(|above| {
            ASSIGNMENTS.contains(&&*above.kind()) && above.field(LEFT).is_some_and(|left| left.text() == EXPORTS)
        })
    }

    /// The edits that write the new name wherever a file spells the class: its bare name where it is the class's, the
    /// attribute chains and annotation strings that reach it through a module name, and the `__all__` entries.
    fn references(text: &str, old: &str, new: &str, spelling: &Spelling) -> Edits {
        let tree = SupportLang::Python.ast_grep(text);
        let mut edits = Edits::new();
        for node in tree.root().dfs() {
            match &*node.kind() {
                IDENTIFIER
                    if spelling.bare
                        && node.text() == old
                        && !Self::belongs(&node)
                        && !node.ancestors().any(|above| [IMPORT, FROM].contains(&&*above.kind())) =>
                {
                    edits.push((node.range(), new.to_owned()));
                }
                ATTRIBUTE => edits.extend(Self::chained(&node, old, new, spelling)),
                STRING => edits.extend(Self::quoted(&node, old, new, spelling)),
                _ => {}
            }
        }
        edits
    }

    fn chained(node: &Syntax<'_>, old: &str, new: &str, spelling: &Spelling) -> Option<(Range<usize>, String)> {
        let whole = Moving::spelled(node)?;
        spelling
            .chains
            .iter()
            .any(|chain| whole == format!("{chain}{DOT}{old}"))
            .then(|| Some((node.field(ATTRIBUTE)?.range(), new.to_owned())))?
    }

    /// The edits in a string: the names of an annotation that are the class, and an entry of `__all__`.
    fn quoted(node: &Syntax<'_>, old: &str, new: &str, spelling: &Spelling) -> Edits {
        let annotated = node.ancestors().any(|above| above.kind() == TYPE);
        let tokens = Moving::tokens(node).into_iter().filter(|_| annotated);
        let mut edits: Edits = tokens
            .filter_map(|(at, token)| {
                let bare = spelling.bare && token == old;
                let chained = spelling
                    .chains
                    .iter()
                    .any(|chain| token == format!("{chain}{DOT}{old}"));
                (bare || chained).then(|| {
                    let start = at + token.len() - old.len();
                    (start..start + old.len(), new.to_owned())
                })
            })
            .collect();
        let entry = Moving::contents(node).filter(|(_, inside)| spelling.bare && Self::exported(node) && inside == old);
        edits.extend(entry.map(|(at, _)| (at..at + old.len(), new.to_owned())));
        edits
    }
}

impl Moving<'_> {
    /// The import statements of a module that name the class, rewritten, and how the module spells the class after:
    /// by its bare name when a `from` import takes it without an alias, by the dotted names of its module otherwise.
    fn imports(
        &self,
        path: &Path,
        text: &str,
        within: &str,
        old: &str,
        new: &str,
    ) -> Result<(Edits, Spelling), Refusal> {
        let tree = SupportLang::Python.ast_grep(text);
        let mut edits = Edits::new();
        let mut spelling = Spelling::default();
        for node in tree.root().dfs() {
            match &*node.kind() {
                IMPORT => {
                    for (item, name, _) in Self::items(&node) {
                        let written: String = name.text().split_whitespace().collect();
                        if self.reaches(&written) {
                            let bound = if item.kind() == ALIASED {
                                item.field(ALIAS).map(|alias| alias.text().into_owned())
                            } else {
                                Some(written)
                            };
                            spelling.chains.extend(bound);
                        }
                    }
                }
                FROM => self.naming(path, text, within, &node, (old, new), (&mut edits, &mut spelling))?,
                _ => {}
            }
        }
        Ok((edits, spelling))
    }

    /// A `from` import: its item that is the class rewritten, and the module it binds when it takes the module itself.
    fn naming(
        &self,
        path: &Path,
        text: &str,
        within: &str,
        node: &Syntax<'_>,
        (old, new): (&str, &str),
        (edits, spelling): (&mut Edits, &mut Spelling),
    ) -> Result<(), Refusal> {
        let Some(module) = node.field(MODULE) else {
            return Ok(());
        };
        let Some(base) = Ancestry::anchored(within, &Self::origin(&module)) else {
            return Ok(());
        };
        let at = node.range().start;
        let items = Self::items(node);
        let full = |name: &str| {
            if base.is_empty() {
                name.to_owned()
            } else {
                format!("{base}{DOT}{name}")
            }
        };
        let own = self.reaches(&base);
        let named: Vec<&(Syntax<'_>, Syntax<'_>, String)> = items
            .iter()
            .filter(|(_, name, _)| self.reaches(&full(&name.text())))
            .collect();
        if module.kind() == RELATIVE && (own || !named.is_empty()) {
            return Err(Refusal::Relative {
                path: path.to_owned(),
                line: Self::line(text, at),
            });
        }
        if own && node.children().any(|child| child.kind() == WILDCARD) {
            return Err(Refusal::Starred {
                path: path.to_owned(),
                line: Self::line(text, at),
            });
        }
        for (item, name, binding) in items.iter().filter(|(_, name, _)| own && name.text() == old) {
            edits.push((name.range(), new.to_owned()));
            spelling.bare |= item.kind() != ALIASED && binding == old;
        }
        spelling
            .chains
            .extend(named.iter().map(|(_, _, binding)| binding.clone()));
        Ok(())
    }
}
