use std::collections::{BTreeMap, BTreeSet};
use std::ops::Range;
use std::path::{Path, PathBuf};

use ast_grep_language::{LanguageExt, SupportLang};
use law_model::Edit;

use crate::anatomy::{Anatomy, Home};
use crate::ancestry::Ancestry;
use crate::literal::Literal;
use crate::relocate::{
    ALIASED, ATTRIBUTE, DOT, FROM, IDENTIFIER, IMPORT, MODULE, Moving, Named, OBJECT, RELATIVE, Refusal, Relocation,
    STRING, TYPE,
};
use crate::source::Syntax;

const MODELS: &str = "models.py";
const WILDCARD: &str = "wildcard_import";
const ARGUMENTS: &str = "argument_list";
const COMMA: &str = ", ";

type Edits = Vec<(Range<usize>, String)>;

/// Where the module a binding names is imported.
enum Place<'t> {
    /// An item of an `import` statement: the statement, the item, and whether it is the only one.
    Import {
        statement: Range<usize>,
        item: Range<usize>,
        lone: bool,
    },
    /// The module taken as a name by a `from` import.
    From { statement: Syntax<'t>, moved: Named<'t> },
}

/// A name a file binds to the module: how code writes it, the dotted name of the module, where it is imported, the
/// places the code names a part of it and the home each part has, and where it is used whole.
struct Binding<'t> {
    spot: String,
    module: String,
    place: Place<'t>,
    uses: Vec<(Range<usize>, Home)>,
    bare: Option<usize>,
}

/// A statement of `from` imports that takes the module as a name: the statement, the items moved, the new statements.
type Statements<'t> = BTreeMap<usize, (Syntax<'t>, Vec<Named<'t>>, Vec<String>)>;

/// A module split in two: the rewrite, by the name each importer takes, of every use of it.
struct Dividing<'a> {
    moving: Moving<'a>,
    models: PathBuf,
    routes: BTreeMap<String, Home>,
}

impl Dividing<'_> {
    fn path(&self, home: Home) -> &Path {
        match home {
            Home::Entity => self.moving.to,
            Home::Models => &self.models,
        }
    }

    fn segment(&self, home: Home) -> &str {
        self.path(home)
            .file_stem()
            .and_then(|stem| stem.to_str())
            .unwrap_or_default()
    }

    fn spelled(&self, written: &str, home: Home) -> Result<String, Refusal> {
        self.moving
            .by
            .ancestry
            .respelled(written, self.moving.from, self.path(home))
            .ok_or_else(|| Refusal::Unnamed {
                path: self.moving.from.to_owned(),
            })
    }

    fn unrouted(path: &Path, text: &str, at: usize, name: &str) -> Refusal {
        Refusal::Unrouted {
            path: path.to_owned(),
            line: Moving::line(text, at),
            name: name.to_owned(),
        }
    }

    fn route(&self, path: &Path, text: &str, at: usize, name: &str) -> Result<Home, Refusal> {
        self.routes
            .get(name)
            .copied()
            .ok_or_else(|| Self::unrouted(path, text, at, name))
    }

    fn plain<'t>(&self, node: &Syntax<'t>, bindings: &mut Vec<Binding<'t>>) {
        let items = Moving::items(node);
        let lone = items.len() == 1;
        for (item, name, binding) in items {
            let written: String = name.text().split_whitespace().collect();
            if self.moving.reaches(&written) {
                bindings.push(Binding {
                    spot: if item.kind() == ALIASED {
                        binding
                    } else {
                        written.clone()
                    },
                    module: written,
                    place: Place::Import {
                        statement: node.range(),
                        item: item.range(),
                        lone,
                    },
                    uses: Vec::new(),
                    bare: None,
                });
            }
        }
    }

    /// A `from` import of names of the module: the module respelled when every name goes to one home, the statement
    /// written out per home when they do not.
    fn named(&self, path: &Path, text: &str, node: &Syntax<'_>, base: &str, edits: &mut Edits) -> Result<(), Refusal> {
        let at = node.range().start;
        if node.children().any(|child| child.kind() == WILDCARD) {
            return Err(Refusal::Starred {
                path: path.to_owned(),
                line: Moving::line(text, at),
            });
        }
        let mut groups: BTreeMap<Home, Vec<String>> = BTreeMap::new();
        for (item, name, _) in Moving::items(node) {
            let home = self.route(path, text, at, &name.text())?;
            groups.entry(home).or_default().push(item.text().into_owned());
        }
        if let (1, Some(module), Some(&home)) = (groups.len(), node.field(MODULE), groups.keys().next()) {
            edits.push((module.range(), self.spelled(base, home)?));
            return Ok(());
        }
        let mut statements = groups
            .iter()
            .map(|(home, items)| {
                let module = self.spelled(base, *home)?;
                Ok((format!("from {module} import {}", items.join(COMMA)), module))
            })
            .collect::<Result<Vec<(String, String)>, Refusal>>()?;
        statements.sort_by(|(_, one), (_, other)| one.cmp(other));
        let lines: Vec<String> = statements.into_iter().map(|(line, _)| line).collect();
        edits.push((node.range(), lines.join(&Moving::separator(text, at))));
        Ok(())
    }

    fn from<'t>(
        &self,
        path: &Path,
        text: &str,
        within: &str,
        node: &Syntax<'t>,
        edits: &mut Edits,
        bindings: &mut Vec<Binding<'t>>,
    ) -> Result<(), Refusal> {
        let Some(module) = node.field(MODULE) else {
            return Ok(());
        };
        let Some(base) = Ancestry::anchored(within, &Moving::origin(&module)) else {
            return Ok(());
        };
        let moved: Vec<Named<'t>> = Moving::items(node)
            .into_iter()
            .map(|(item, name, binding)| {
                let name = name.text().into_owned();
                let full = if base.is_empty() {
                    name
                } else {
                    format!("{base}{DOT}{name}")
                };
                (item, full, binding)
            })
            .filter(|(_, full, _)| self.moving.reaches(full))
            .collect();
        let whole = self.moving.reaches(&base);
        if module.kind() == RELATIVE && (whole || !moved.is_empty()) {
            return Err(Refusal::Relative {
                path: path.to_owned(),
                line: Moving::line(text, node.range().start),
            });
        }
        if whole {
            return self.named(path, text, node, &base, edits);
        }
        bindings.extend(moved.into_iter().map(|named| Binding {
            spot: named.2.clone(),
            module: named.1.clone(),
            place: Place::From {
                statement: node.clone(),
                moved: named,
            },
            uses: Vec::new(),
            bare: None,
        }));
        Ok(())
    }

    /// The home of the part of the module a call names by a string, `patch(module, "part", ...)`: only a name the module
    /// has, for any other string says nothing of it.
    fn patched(&self, node: &Syntax<'_>) -> Option<Home> {
        let list = node.parent().filter(|above| above.kind() == ARGUMENTS)?;
        let mut arguments = list.children().filter(ast_grep_core::Node::is_named);
        arguments.next().filter(|first| first.range() == node.range())?;
        let second = arguments.next().filter(|second| second.kind() == STRING)?;
        let (_, name) = Moving::contents(&second)?;
        self.routes.get(&name).copied()
    }

    /// A name or a chain the code writes for a module: used where an attribute is taken of it, bare anywhere else.
    fn reached(&self, path: &Path, text: &str, node: &Syntax<'_>, bindings: &mut [Binding<'_>]) -> Result<(), Refusal> {
        let Some(spelled) = Moving::spelled(node) else {
            return Ok(());
        };
        if !bindings.iter().any(|binding| binding.spot == spelled)
            || node.ancestors().any(|above| matches!(&*above.kind(), IMPORT | FROM))
        {
            return Ok(());
        }
        let parent = node.parent().filter(|above| above.kind() == ATTRIBUTE);
        let taken = parent.as_ref().and_then(|above| {
            above
                .field(OBJECT)
                .filter(|object| object.range() == node.range())
                .map(|_| above)
        });
        if parent.is_some() && taken.is_none() {
            return Ok(());
        }
        let home = match (taken, self.patched(node)) {
            (Some(above), _) => {
                let name = above
                    .field(ATTRIBUTE)
                    .map(|name| name.text().into_owned())
                    .unwrap_or_default();
                Some(self.route(path, text, above.range().start, &name)?)
            }
            (None, patched) => patched,
        };
        for binding in bindings.iter_mut().filter(|binding| binding.spot == spelled) {
            match home {
                Some(home) => binding.uses.push((node.range(), home)),
                None => binding.bare = binding.bare.or(Some(node.range().start)),
            }
        }
        Ok(())
    }

    /// A string annotation: its dotted names that begin with the name of a binding.
    fn quoted(&self, path: &Path, text: &str, node: &Syntax<'_>, bindings: &mut [Binding<'_>]) -> Result<(), Refusal> {
        for (at, token) in Moving::tokens(node) {
            for binding in bindings.iter_mut() {
                let Some(tail) = token
                    .strip_prefix(binding.spot.as_str())
                    .and_then(|rest| rest.strip_prefix(DOT))
                else {
                    continue;
                };
                let name = tail.split(DOT).next().unwrap_or_default();
                let home = self.route(path, text, at, name)?;
                binding.uses.push((at..at + binding.spot.len(), home));
            }
        }
        Ok(())
    }

    fn uses(&self, path: &Path, text: &str, root: &Syntax<'_>, bindings: &mut [Binding<'_>]) -> Result<(), Refusal> {
        if bindings.is_empty() {
            return Ok(());
        }
        for node in root.dfs() {
            match &*node.kind() {
                IDENTIFIER | ATTRIBUTE => self.reached(path, text, &node, bindings)?,
                STRING if node.ancestors().any(|above| above.kind() == TYPE) => {
                    self.quoted(path, text, &node, bindings)?;
                }
                _ => {}
            }
        }
        Ok(())
    }

    /// The edits of one binding once its uses are known: the import written for each home the code reaches, and, where
    /// a name must tell the homes apart, the uses renamed. A module never reached by a name is its entity's.
    fn settle<'t>(
        &self,
        path: &Path,
        text: &str,
        binding: &Binding<'t>,
        edits: &mut Edits,
        statements: &mut Statements<'t>,
    ) -> Result<(), Refusal> {
        let homes: BTreeSet<Home> = binding.uses.iter().map(|(_, home)| *home).collect();
        let one = homes.len() <= 1;
        let aliased = binding.spot != binding.module || matches!(binding.place, Place::From { .. });
        if let Some(at) = binding.bare.filter(|_| !aliased || !one) {
            return Err(Self::unrouted(path, text, at, &binding.spot));
        }
        let mut needed: Vec<Home> = if homes.is_empty() {
            vec![Home::Entity]
        } else {
            homes.into_iter().collect()
        };
        // ### The statements follow the order of the modules they import, as isort writes them.
        needed.sort_by_key(|&home| self.spelled(&binding.module, home).unwrap_or_default());
        let bound = |home: Home| {
            if one {
                binding.spot.clone()
            } else {
                format!("{}_{}", binding.spot, self.segment(home))
            }
        };
        match &binding.place {
            Place::Import { statement, item, lone } => {
                let imports = needed
                    .iter()
                    .map(|&home| {
                        let name = self.spelled(&binding.module, home)?;
                        Ok(if aliased {
                            format!("{name} as {}", bound(home))
                        } else {
                            name
                        })
                    })
                    .collect::<Result<Vec<String>, Refusal>>()?;
                if *lone {
                    let lines: Vec<String> = imports.iter().map(|import| format!("import {import}")).collect();
                    edits.push((statement.clone(), lines.join(&Moving::separator(text, statement.start))));
                } else {
                    edits.push((item.clone(), imports.join(COMMA)));
                }
            }
            Place::From { statement, moved } => {
                let news = needed
                    .iter()
                    .map(|&home| {
                        let name = self.spelled(&binding.module, home)?;
                        let (parent, last) = name
                            .rsplit_once(DOT)
                            .ok_or_else(|| Refusal::Unnamed { path: path.to_owned() })?;
                        let bound = bound(home);
                        Ok(if last == bound {
                            format!("from {parent} import {last}")
                        } else {
                            format!("from {parent} import {last} as {bound}")
                        })
                    })
                    .collect::<Result<Vec<String>, Refusal>>()?;
                let entry = statements
                    .entry(statement.range().start)
                    .or_insert_with(|| (statement.clone(), Vec::new(), Vec::new()));
                entry.1.push(moved.clone());
                entry.2.extend(news);
            }
        }
        for (range, home) in &binding.uses {
            match (aliased, one) {
                (true, true) => {}
                (true, false) => edits.push((range.clone(), bound(*home))),
                (false, _) => edits.push((range.clone(), self.spelled(&binding.module, *home)?)),
            }
        }
        Ok(())
    }

    /// The edits in one importer: its imports of the module, written for the homes its code reaches, and the uses of
    /// the names those imports bind.
    fn importer(&self, path: &Path, within: &str) -> Result<Edits, Refusal> {
        let text = self.moving.text(path)?;
        let tree = SupportLang::Python.ast_grep(&text);
        let root = tree.root();
        let mut edits = Edits::new();
        let mut bindings = Vec::new();
        for node in root.dfs() {
            match &*node.kind() {
                IMPORT => self.plain(&node, &mut bindings),
                FROM => self.from(path, &text, within, &node, &mut edits, &mut bindings)?,
                _ => {}
            }
        }
        self.uses(path, &text, &root, &mut bindings)?;
        let mut statements = Statements::new();
        for binding in &bindings {
            self.settle(path, &text, binding, &mut edits, &mut statements)?;
        }
        for (node, moved, news) in statements.values() {
            Moving::splice(&text, node, moved, news, &mut edits);
        }
        Ok(edits)
    }

    /// A string literal that is the module's dotted name followed by the name of a part of it: the module's name
    /// respelled for the home of the part. The module alone is no part.
    fn literal(&self, literal: &Literal) -> Result<Option<(Range<usize>, String)>, Refusal> {
        let value = &literal.value;
        let ends = value.match_indices(DOT).map(|(at, _)| at).chain([value.len()]);
        let Some(name) = ends
            .map(|end| &value[..end])
            .find(|name| name.contains(DOT) && self.moving.reaches(name))
        else {
            return Ok(None);
        };
        let refuse = |part: &str| {
            Self::unrouted(
                &literal.path,
                &self.moving.text(&literal.path).unwrap_or_default(),
                literal.bytes.start,
                part,
            )
        };
        // ### The module alone is no part, but a lazy-export entry `{"Name": "pkg.mod"}` says which: its key.
        let home = match (value[name.len()..].strip_prefix(DOT), &literal.key) {
            (Some(part), _) => {
                let part = part.split(DOT).next().unwrap_or_default();
                self.routes.get(part).copied().ok_or_else(|| refuse(part))?
            }
            (None, Some(key)) => self.routes.get(key).copied().ok_or_else(|| refuse(name))?,
            (None, None) => return Err(refuse(name)),
        };
        let start = literal.bytes.start;
        Ok(Some((start..start + name.len(), self.spelled(name, home)?)))
    }
}

impl Relocation<'_> {
    /// The edits that split the module at `from` — its entity to `to`, its companions to a `models.py` beside it —
    /// and rewrite, by the name each takes, every import of it in the project and every string that names a part of
    /// it: the replacements, file by file, then the creation, then the move.
    ///
    /// # Errors
    /// A split that cannot be made exactly: nothing to split, a place already taken, a companion that leans on what
    /// stays, a use of the module no name can route, a relative import.
    pub(crate) fn split(&self, from: &Path, to: &Path, suffix: &str) -> Result<Vec<Edit>, Refusal> {
        let models = to.with_file_name(MODELS);
        for place in [to, models.as_path()] {
            if (self.read)(place).is_some() {
                return Err(Refusal::Crowded { path: place.to_owned() });
            }
        }
        self.shadows(from, to)?;
        let unnamed = || Refusal::Unnamed { path: from.to_owned() };
        let module = self.graph.at(from).ok_or_else(unnamed)?;
        let moving = Moving { by: self, from, to };
        moving.within()?;
        let text = moving.text(from)?;
        let written = self.ancestry.named(from).ok_or_else(unnamed)?;
        let dotted = self.ancestry.respelled(&written, from, &models).ok_or_else(unnamed)?;
        let division = Anatomy::new(from, &text, suffix)?.divide(&dotted)?;
        let dividing = Dividing {
            moving,
            models: models.clone(),
            routes: division.routes,
        };
        let nodes = self.graph.nodes();
        let mut found: BTreeMap<PathBuf, Edits> = BTreeMap::new();
        found.insert(from.to_owned(), division.edits);
        for importer in self.graph.importers(module) {
            let node = &nodes[importer];
            found
                .entry(node.path.clone())
                .or_default()
                .extend(dividing.importer(&node.path, node.within())?);
        }
        for literal in self.literals() {
            if let Some(edit) = dividing.literal(literal)? {
                found.entry(literal.path.clone()).or_default().push(edit);
            }
        }
        let mut edits: Vec<Edit> = found
            .into_iter()
            .flat_map(|(path, replaced)| {
                replaced.into_iter().map(move |(bytes, text)| Edit::Replace {
                    path: path.clone(),
                    bytes,
                    text,
                })
            })
            .collect();
        edits.push(Edit::Create {
            path: models,
            text: division.models,
        });
        edits.push(Edit::Move {
            from: from.to_owned(),
            to: to.to_owned(),
        });
        Self::pooled(edits)
    }
}
