use std::collections::{BTreeMap, BTreeSet};
use std::ops::Range;
use std::path::{Path, PathBuf};

use ast_grep_language::{LanguageExt, SupportLang};
use law_model::Edit;

use crate::relocate::{ALIASED, DOT, FROM, IDENTIFIER, IMPORT, MODULE, Moving, RELATIVE, Refusal, Relocation};
use crate::source::Syntax;

const MODELS: &str = "models.py";
const ENUMS: &str = "##### ENUMS #####";
const MODELED: &str = "##### MODELS #####";
const FUTURE: &str = "future_import_statement";
const COMMENT: &str = "comment";
const STATEMENT: &str = "expression_statement";
const ASSIGNMENT: &str = "assignment";
const CLASS: &str = "class_definition";
const FUNCTION: &str = "function_definition";
const DECORATED: &str = "decorated_definition";
const ALIAS_STATEMENT: &str = "type_alias_statement";
const WILDCARD: &str = "wildcard_import";
const DOCSTRINGS: [&str; 2] = ["string", "concatenated_string"];
const LF: &str = "\n";
const BLANKS: &str = "\n\n\n";
const SUCCESSION: &str = "\n\n";

/// An import statement of a module's head: where it is, how it reads once its blanks are one space, and what it binds.
struct Import {
    range: Range<usize>,
    text: String,
    binds: Vec<(String, String)>,
    reaches: bool,
}

/// A module read for a fold: its head up to the last import, the imports in it, the code after, and the names the
/// code binds at the top level.
struct Module {
    text: String,
    docstring: Option<Range<usize>>,
    head: usize,
    imports: Vec<Import>,
    body: String,
    binds: BTreeSet<String>,
}

impl Module {
    fn name(node: &Syntax<'_>) -> Vec<String> {
        node.field("name")
            .map(|name| name.text().into_owned())
            .into_iter()
            .collect()
    }

    fn assigned(node: &Syntax<'_>) -> Vec<String> {
        let Some(inner) = node.children().find(ast_grep_core::Node::is_named) else {
            return Vec::new();
        };
        match &*inner.kind() {
            ASSIGNMENT => inner
                .field("left")
                .map(|left| {
                    left.dfs()
                        .filter(|name| name.kind() == IDENTIFIER)
                        .map(|name| name.text().into_owned())
                        .collect()
                })
                .unwrap_or_default(),
            _ => Vec::new(),
        }
    }

    fn binding(node: &Syntax<'_>) -> Vec<String> {
        match &*node.kind() {
            CLASS | FUNCTION => Self::name(node),
            DECORATED => node
                .field("definition")
                .map(|inner| Self::name(&inner))
                .unwrap_or_default(),
            STATEMENT => Self::assigned(node),
            ALIAS_STATEMENT => node
                .field("left")
                .and_then(|left| left.dfs().find(|name| name.kind() == IDENTIFIER))
                .map(|name| name.text().into_owned())
                .into_iter()
                .collect(),
            _ => Vec::new(),
        }
    }

    fn quoted(node: &Syntax<'_>) -> bool {
        node.kind() == STATEMENT
            && node
                .children()
                .find(ast_grep_core::Node::is_named)
                .is_some_and(|inner| DOCSTRINGS.contains(&&*inner.kind()))
    }

    fn import(moving: &Moving<'_>, path: &Path, text: &str, node: &Syntax<'_>) -> Result<Import, Refusal> {
        let line = Moving::line(text, node.range().start);
        if node.children().any(|child| child.kind() == WILDCARD) {
            return Err(Refusal::Starred {
                path: path.to_owned(),
                line,
            });
        }
        let module = node.field(MODULE);
        let origin = module.as_ref().map(Moving::origin);
        let relative = module.as_ref().is_some_and(|module| module.kind() == RELATIVE);
        let binds: Vec<(String, String)> = Moving::items(node)
            .into_iter()
            .map(|(item, name, binding)| {
                let named: String = name.text().split_whitespace().collect();
                let source = origin
                    .as_ref()
                    .map_or_else(|| named.clone(), |module| format!("{module}{DOT}{named}"));
                let bound = if item.kind() == ALIASED || origin.is_some() {
                    binding
                } else {
                    named.split(DOT).next().unwrap_or_default().to_owned()
                };
                (bound, source)
            })
            .collect();
        let whole = origin.as_ref().is_some_and(|module| moving.reaches(module));
        let reaches = whole || binds.iter().any(|(_, source)| moving.reaches(source));
        if relative && reaches {
            return Err(Refusal::Relative {
                path: path.to_owned(),
                line,
            });
        }
        let aliased = Moving::items(node).iter().any(|(item, ..)| item.kind() == ALIASED);
        if reaches && (!whole || aliased) {
            return Err(Refusal::Unrouted {
                path: path.to_owned(),
                line,
                name: node.text().split_whitespace().collect::<Vec<_>>().join(" "),
            });
        }
        Ok(Import {
            range: node.range(),
            text: node.text().split_whitespace().collect::<Vec<_>>().join(" "),
            binds,
            reaches,
        })
    }

    /// The module as a fold reads it: refused where the fold would have to guess, a statement it cannot place
    /// between the imports and the code, a star import.
    fn read(moving: &Moving<'_>, path: &Path, text: &str) -> Result<Self, Refusal> {
        let tree = SupportLang::Python.ast_grep(text);
        let root = tree.root();
        let mut docstring = None;
        let mut imports = Vec::new();
        let mut head = 0;
        let mut body_at = None;
        let mut binds = BTreeSet::new();
        for node in root.children() {
            let line = Moving::line(text, node.range().start);
            match &*node.kind() {
                COMMENT => {}
                FUTURE => {
                    if body_at.is_some() {
                        return Err(Refusal::Placeless {
                            path: path.to_owned(),
                            line,
                        });
                    }
                    head = node.range().end;
                    imports.push(Import {
                        range: node.range(),
                        text: node.text().split_whitespace().collect::<Vec<_>>().join(" "),
                        binds: Vec::new(),
                        reaches: false,
                    });
                }
                IMPORT | FROM => {
                    if body_at.is_some() {
                        return Err(Refusal::Placeless {
                            path: path.to_owned(),
                            line,
                        });
                    }
                    head = node.range().end;
                    imports.push(Self::import(moving, path, text, &node)?);
                }
                _ if Self::quoted(&node) && docstring.is_none() && body_at.is_none() && imports.is_empty() => {
                    head = node.range().end;
                    docstring = Some(node.range());
                }
                _ => {
                    body_at.get_or_insert(head);
                    binds.extend(Self::binding(&node));
                }
            }
        }
        let top: BTreeSet<usize> = root.children().map(|node| node.range().start).collect();
        for node in root.dfs().filter(|node| matches!(&*node.kind(), IMPORT | FROM)) {
            if !top.contains(&node.range().start) && Self::import(moving, path, text, &node)?.reaches {
                return Err(Refusal::Placeless {
                    path: path.to_owned(),
                    line: Moving::line(text, node.range().start),
                });
            }
        }
        let body = text[body_at.unwrap_or(text.len()).max(head)..]
            .trim_matches(['\n', '\r'])
            .to_owned();
        Ok(Self {
            text: text.to_owned(),
            docstring,
            head,
            imports,
            body,
            binds,
        })
    }

    /// What binds each name the module's imports bring in.
    fn bound(&self) -> BTreeMap<&str, &str> {
        self.imports
            .iter()
            .filter(|import| !import.reaches)
            .flat_map(|import| {
                import
                    .binds
                    .iter()
                    .map(|(bound, source)| (bound.as_str(), source.as_str()))
            })
            .collect()
    }

    /// The head with the imports that name the module being folded away dropped, a docstring kept.
    fn headed(&self) -> String {
        let mut text = self.text[..self.head].to_owned();
        for import in self.imports.iter().rev().filter(|import| import.reaches) {
            let end = import.range.end + usize::from(text[import.range.end..].starts_with(LF));
            text.replace_range(import.range.start..end, "");
        }
        text.trim_end().to_owned()
    }
}

impl Relocation<'_> {
    /// Whether the fold makes an import cycle that the project does not already have: the two modules become one
    /// node, and a cycle through it that was not through `models` before is new. Only imports that run count.
    fn looping(&self, enums: usize, models: usize) -> bool {
        let edges = self.graph.edges();
        let through = |merged: bool| {
            let at = |node: usize| if merged && node == enums { models } else { node };
            let mut next: BTreeMap<usize, Vec<usize>> = BTreeMap::new();
            for edge in edges.iter().filter(|edge| !edge.typing) {
                let (from, to) = (at(edge.from), at(edge.to));
                if from != to {
                    next.entry(from).or_default().push(to);
                }
            }
            let mut seen = BTreeSet::new();
            let mut frontier: Vec<usize> = next.get(&models).cloned().unwrap_or_default();
            while let Some(node) = frontier.pop() {
                if node == models {
                    return true;
                }
                if seen.insert(node) {
                    frontier.extend(next.get(&node).into_iter().flatten().copied());
                }
            }
            false
        };
        through(true) && !through(false)
    }

    /// The edits that fold the module at `from`, an `enums.py`, into the `models.py` beside it: the enums under
    /// `##### ENUMS #####` ahead of the models under `##### MODELS #####`, the imports of both kept once, every
    /// import of `enums.py` in the project rewritten to name `models.py`; a `models.py` that is not there is made.
    /// Refused where it would make an import cycle, bind one name twice, or leave a name unbound.
    pub(crate) fn fold(&self, from: &Path) -> Result<Vec<Edit>, Refusal> {
        let to: PathBuf = from.with_file_name(MODELS);
        let moving = Moving {
            by: self,
            from,
            to: &to,
        };
        let enums = Module::read(&moving, from, &moving.text(from)?)?;
        let models = (self.read)(&to)
            .map(|text| Module::read(&moving, &to, &text))
            .transpose()?;
        if let Some(models) = &models {
            self.clash(&enums, models, from, &to)?;
        }
        let text = Self::folded(&enums, models.as_ref());
        let rewrites = self.edits(from, &to)?.into_iter().filter(|edit| match edit {
            Edit::Replace { path, .. } => path != from && path != &to,
            Edit::Move { .. } => false,
            Edit::Create { .. } | Edit::Delete { .. } => true,
        });
        let written = models.as_ref().map_or_else(
            || Edit::Create {
                path: to.clone(),
                text: text.clone(),
            },
            |models| Edit::Replace {
                path: to.clone(),
                bytes: 0..models.text.len(),
                text: text.clone(),
            },
        );
        Self::pooled(
            rewrites
                .chain([written, Edit::Delete { path: from.to_owned() }])
                .collect(),
        )
    }

    /// Why the two modules cannot become one: a name both bind, or bind differently through an import, an import of
    /// `models.py` by the enums, an import cycle the merge makes.
    fn clash(&self, enums: &Module, models: &Module, from: &Path, to: &Path) -> Result<(), Refusal> {
        let (held, brought) = (models.bound(), enums.bound());
        let colliding = enums
            .binds
            .intersection(&models.binds)
            .map(String::as_str)
            .chain(
                enums
                    .binds
                    .iter()
                    .map(String::as_str)
                    .filter(|name| held.contains_key(name)),
            )
            .chain(
                models
                    .binds
                    .iter()
                    .map(String::as_str)
                    .filter(|name| brought.contains_key(name)),
            )
            .chain(
                brought
                    .iter()
                    .filter(|(name, source)| held.get(*name).is_some_and(|other| other != *source))
                    .map(|(name, _)| *name),
            )
            .next();
        if let Some(name) = colliding {
            return Err(Refusal::Colliding {
                path: to.to_owned(),
                name: name.to_owned(),
            });
        }
        let unnamed = |path: &Path| Refusal::Unnamed { path: path.to_owned() };
        let (enums_at, models_at) = (
            self.graph.at(from).ok_or_else(|| unnamed(from))?,
            self.graph.at(to).ok_or_else(|| unnamed(to))?,
        );
        let importing = enums
            .imports
            .iter()
            .flat_map(|import| &import.binds)
            .any(|(_, source)| {
                self.ancestry
                    .project(source, |path| self.graph.at(path).is_some())
                    .is_some_and(|path| path == to)
            });
        if importing || self.looping(enums_at, models_at) {
            return Err(Refusal::Looping { path: to.to_owned() });
        }
        Ok(())
    }

    /// The text of the module the fold makes.
    fn folded(enums: &Module, models: Option<&Module>) -> String {
        let head = match models {
            None => enums.headed(),
            Some(models) => {
                let own: BTreeSet<&str> = models.imports.iter().map(|import| import.text.as_str()).collect();
                let new: Vec<&Import> = enums
                    .imports
                    .iter()
                    .filter(|import| !import.reaches && !own.contains(import.text.as_str()))
                    .collect();
                let base = models.headed();
                let docstring = models
                    .docstring
                    .is_none()
                    .then(|| {
                        enums
                            .docstring
                            .as_ref()
                            .map(|range| enums.text[range.clone()].to_owned())
                    })
                    .flatten();
                let lines: Vec<String> = new
                    .iter()
                    .map(|import| enums.text[import.range.clone()].to_owned())
                    .collect();
                let base = docstring.map_or(base.clone(), |doc| {
                    if base.is_empty() {
                        doc
                    } else {
                        format!("{doc}{SUCCESSION}{base}")
                    }
                });
                match (base.is_empty(), lines.is_empty()) {
                    (_, true) => base,
                    (true, false) => lines.join(LF),
                    (false, false) => format!("{base}{LF}{}", lines.join(LF)),
                }
            }
        };
        let sections = match models {
            Some(models) if !models.body.is_empty() => {
                format!(
                    "{ENUMS}{SUCCESSION}{}{BLANKS}{MODELED}{SUCCESSION}{}",
                    enums.body, models.body
                )
            }
            _ => format!("{ENUMS}{SUCCESSION}{}", enums.body),
        };
        if head.is_empty() {
            format!("{sections}{LF}")
        } else {
            format!("{head}{BLANKS}{sections}{LF}")
        }
    }
}
