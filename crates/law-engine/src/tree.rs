use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::Arc;

use ast_grep_language::{LanguageExt, SupportLang};
use law_model::{
    Edit, Expression, Fix, FixPolicy, Glob, Hook, Hooks, Kind, Profile, Rule, Safety, TreeRemedy, TreeSpec,
};

use crate::ancestry::Ancestry;
use crate::brand::Brand;
use crate::company::Company;
use crate::engine::Sink;
use crate::fault::Fault;
use crate::mirror::Mirroring;
use crate::outline::{Base, Class, Outline};
use crate::relocate::{Relocating, Way};
use crate::scope::ScopeMatcher;
use crate::twin::Bodies;
use crate::units::Folding;

/// The directory name never read as an entry, nor checked as a directory.
pub(crate) const SKIPPED: &str = "__pycache__";
const PYTHON: &str = ".py";
const BASE: &str = "base.py";
const DUNDER: &str = "__";
const IES: &str = "ies";
const ASYNC: &str = "a";
const CLASS_DEFINITION: &str = "class_definition";
const NAME_FIELD: &str = "name";
const BODY_FIELD: &str = "body";
const ASSIGNMENT: &str = "assignment";
const LEFT_FIELD: &str = "left";
const RIGHT_FIELD: &str = "right";
const IDENTIFIER: &str = "identifier";
const PROVIDERS: &str = "providers";
const DRIVERS: &str = "drivers";
const ADAPTERS: &str = "adapters";
const DRIVER: &str = "Driver";
const ADAPTER: &str = "Adapter";
const PORTS: &str = "ports";
const PORTS_MODULE: &str = "ports.py";
const PORT: &str = "Port";
const PROTOCOL: &str = "Protocol";
const COMMENT: &str = "comment";
const STATEMENT: &str = "expression_statement";
const STRING: &str = "string";
const INTERPOLATION: &str = "interpolation";
const PREFIXED: [char; 6] = ['f', 'F', 'b', 'B', 'r', 'R'];

/// A `tree` rule with its scope; `dirs` is where it looks, the scope only fences.
pub struct TreeRule {
    rule: Rule,
    scope: ScopeMatcher,
    spec: TreeSpec,
    safety: Option<Safety>,
    declared: BTreeSet<String>,
    cap: Option<u32>,
    /// How many categories count against the cap: those of the kinds that carry one, never the tree's own words.
    capped: usize,
    company: Option<Company>,
    /// The test files a project exempts from the mirror, by the profile the mirror names.
    exempt: Vec<Glob>,
}

/// The `tree` engine: what each directory holds.
pub struct TreeEngine {
    rules: Vec<TreeRule>,
}

impl TreeRule {
    fn looks(&self, dir: &Path) -> bool {
        self.spec.dirs.iter().any(|glob| glob.matches(dir)) && !self.scope.fences(dir)
    }

    /// Whether a module holds nothing a deletion would lose: no statement but, at most, a docstring.
    fn bare(text: &str) -> bool {
        let tree = SupportLang::Python.ast_grep(text);
        let mut docstrings = 0;
        let only = tree.root().children().all(|node| match &*node.kind() {
            COMMENT => true,
            STATEMENT => node.child(0).is_some_and(|string| {
                let plain = string.kind() == STRING
                    && !string.text().starts_with(PREFIXED)
                    && !string.children().any(|part| part.kind() == INTERPOLATION);
                docstrings += usize::from(plain);
                plain && node.children().count() == 1
            }),
            _ => false,
        });
        only && docstrings <= 1
    }

    fn drop(&self, root: &Path, path: &Path) -> Option<Fix> {
        let safety = self.safety?;
        let file = path.to_str()?.ends_with(PYTHON);
        let text = fs::read_to_string(root.join(path)).ok().filter(|_| file)?;
        Self::bare(&text).then(|| Fix {
            safety,
            edits: vec![Edit::Delete { path: path.to_owned() }],
        })
    }

    fn found(&self, root: &Path, dir: &Path, entry: &str, detail: &str, sink: &mut Sink) {
        let (path, fix) = match &self.spec.remedy {
            None => (dir.to_owned(), None),
            Some(remedy) => {
                let path = dir.join(entry.trim_end_matches('/'));
                let fix = match remedy {
                    TreeRemedy::Drop => self.drop(root, &path),
                    TreeRemedy::Split
                    | TreeRemedy::Nest(_)
                    | TreeRemedy::Rename
                    | TreeRemedy::Fold
                    | TreeRemedy::Adopt => None,
                };
                (path, fix)
            }
        };
        sink.report(&self.rule, &path, Sink::origin(), Some(detail), fix);
    }

    /// What a name that fails its expression is told: the name it becomes when the remedy moves it, never the regex.
    fn mismatch(&self, name: &Expression, entry: &str) -> String {
        match self.spec.remedy {
            Some(TreeRemedy::Split) => Relocating::split(Path::new(entry)).map_or_else(
                || format!("{entry} is not one word"),
                |to| format!("{entry} → {}", to.display()),
            ),
            _ => format!("{entry} does not match {}", name.as_str()),
        }
    }

    /// The classes ending in `suffix` that the modules of a directory and of every folder below it write at their top
    /// level, each with the module's path from `root`.
    fn entities(root: &Path, dir: &Path, suffix: &str) -> Vec<(PathBuf, String)> {
        fs::read_dir(root.join(dir))
            .into_iter()
            .flatten()
            .flatten()
            .flat_map(|entry| {
                let name = entry.file_name().to_string_lossy().into_owned();
                let path = dir.join(&name);
                match entry.file_type() {
                    Ok(kind) if kind.is_dir() && name != SKIPPED => Self::entities(root, &path, suffix),
                    Ok(_) if name.ends_with(PYTHON) => {
                        let tree =
                            SupportLang::Python.ast_grep(fs::read_to_string(root.join(&path)).unwrap_or_default());
                        Outline::new(&path, &tree.root())
                            .classes
                            .into_keys()
                            .filter(|class| class.ends_with(suffix))
                            .map(|class| (path.clone(), class))
                            .collect()
                    }
                    _ => Vec::new(),
                }
            })
            .collect()
    }

    /// Whether a module of `dir` named `stem`, writing `classes`, is a brand's file under the rule's `brand` suffix.
    fn brand_file(&self, dir: &Path, stem: &str, classes: &[String]) -> bool {
        self.spec.brand.as_deref().is_some_and(|suffix| {
            let name = dir.file_name().and_then(|name| name.to_str()).unwrap_or_default();
            Brand::file(name, stem, classes, suffix)
        })
    }

    /// Whether the directory holds a brand: a module that is a brand's file, or a folder holding the kind's own module.
    fn branded(&self, root: &Path, dir: &Path, entries: &BTreeSet<String>, suffix: &str) -> bool {
        let kind = Brand::module(suffix);
        entries.iter().any(|entry| match entry.strip_suffix('/') {
            Some(folder) => root.join(dir).join(folder).join(&kind).is_file(),
            None => entry.strip_suffix(PYTHON).is_some_and(|stem| {
                fs::read_to_string(root.join(dir).join(entry))
                    .is_ok_and(|text| self.brand_file(dir, stem, &Brand::classes(&dir.join(entry), &text)))
            }),
        })
    }

    /// An entity package: the only class of its suffix under the directory sits in one of its own modules, and the
    /// package is stratified, holding something beside that module, or the module bears the package's own name.
    fn entity(&self, root: &Path, dir: &Path, entries: &BTreeSet<String>, suffix: &str, sink: &mut Sink) {
        let kind = suffix.to_lowercase();
        if let [(path, class)] = Self::entities(root, dir, suffix).as_slice()
            && path.parent() == Some(dir)
            && let Some(entry) = path.file_name().and_then(|name| name.to_str())
            && let Some(stem) = entry.strip_suffix(PYTHON)
            && stem != kind
            && (entries.len() > 1 || dir.file_name().is_some_and(|name| name == stem))
            && !self.brand_file(dir, stem, std::slice::from_ref(class))
        {
            let detail = format!("{entry} holds {class}, name the module {kind}{PYTHON}");
            self.found(root, dir, entry, &detail, sink);
        }
    }

    /// The names `only` looks at that no declared category bears, each a finding at the folder itself; none when the
    /// project declares no category.
    fn categories(&self, root: &Path, dir: &Path, entries: &BTreeSet<String>, sink: &mut Sink) {
        if let Some(cap) = self
            .cap
            .filter(|cap| usize::try_from(*cap).is_ok_and(|cap| self.capped > cap))
        {
            let detail = format!(
                "{} categories declared, over the cap of {cap}: a GENOS tree holds a closed list, and a new category is a decision",
                self.declared.len()
            );
            sink.report(&self.rule, dir, Sink::origin(), Some(&detail), None);
        }
        entries
            .iter()
            .filter(|_| !self.declared.is_empty())
            .filter(|entry| {
                self.spec
                    .only
                    .as_ref()
                    .is_none_or(|only| only.iter().any(|glob| glob.matches(entry.as_str())))
            })
            .map(|entry| (entry, entry.trim_end_matches('/')))
            .filter(|(entry, name)| !entry.ends_with('/') || !Self::modules(root, &dir.join(name)).is_empty())
            .filter(|(_, name)| !self.declared.contains(name.trim_end_matches(PYTHON)))
            .for_each(|(entry, name)| {
                sink.report(
                    &self.rule,
                    &dir.join(name),
                    Sink::origin(),
                    Some(&format!("{entry} is not a declared category")),
                    None,
                );
            });
    }

    /// A directory past its crowd: more flat modules than the spec allows, its companions and dunders not counted.
    fn crowded(&self, dir: &Path, entries: &BTreeSet<String>, sink: &mut Sink) {
        let Some(crowd) = &self.spec.crowd else {
            return;
        };
        let flat: Vec<&str> = entries
            .iter()
            .filter_map(|entry| entry.strip_suffix(PYTHON))
            .filter(|stem| !stem.starts_with("__") && !crowd.beside.iter().any(|kept| kept == stem))
            .collect();
        if usize::try_from(crowd.most).is_ok_and(|most| flat.len() > most) {
            let detail = format!(
                "{} flat modules ({}), over {}: cut them into kinds, one folder a kind",
                flat.len(),
                flat.join(", "),
                crowd.most
            );
            sink.report(&self.rule, dir, Sink::origin(), Some(&detail), None);
        }
    }

    /// Whether a module holds an entity: a function, a class with a method of its own beyond the dunders, or a class
    /// whose line reaches a class of a `base.py` in `dir` or a directory above it — the part of a broken line that resolved
    /// counts, for a library base unread breaks the line above the project's own.
    fn holds(root: &Path, dir: &Path, entry: &str, ancestry: &Ancestry) -> bool {
        let path = dir.join(entry);
        let text = fs::read_to_string(root.join(&path)).unwrap_or_default();
        let outline = Arc::new(Outline::new(&path, &SupportLang::Python.ast_grep(text).root()));
        let bases: Vec<PathBuf> = dir.ancestors().map(|above| above.join(BASE)).collect();
        !outline.functions.is_empty()
            || outline.classes.values().any(|class| {
                class.methods.iter().any(|method| !method.name.starts_with(DUNDER))
                    || match ancestry.of(&outline, class) {
                        Ok(line) => line.ancestors.clone(),
                        Err(missing) => missing.resolved,
                    }
                    .iter()
                    .any(|ancestor| bases.contains(&ancestor.outline.path))
            })
    }

    /// A directory of declarations: modules and no folder, none of them holding an entity — a companion of the
    /// parent's in a folder of its own.
    fn thin(&self, root: &Path, dir: &Path, entries: &BTreeSet<String>, ancestry: &Ancestry, sink: &mut Sink) {
        let modules: Vec<&String> = entries
            .iter()
            .filter(|entry| entry.ends_with(PYTHON) && !entry.starts_with(DUNDER))
            .collect();
        if self.spec.thin
            && !modules.is_empty()
            && !entries.iter().any(|entry| entry.ends_with('/'))
            && !modules.iter().any(|entry| Self::holds(root, dir, entry, ancestry))
        {
            let detail = format!(
                "{} only declare: no entity stands here, fold them into the parent's models.py or bank.py",
                modules
                    .iter()
                    .map(|entry| entry.as_str())
                    .collect::<Vec<_>>()
                    .join(", "),
            );
            sink.report(&self.rule, dir, Sink::origin(), Some(&detail), None);
        }
    }

    /// The surnames of the folders above a module, each folder's name in the singular with its first letter raised:
    /// `agents` → `Agent`, `middlewares` → `Middleware`, `categories` → `Category`.
    pub(crate) fn surnames(dir: &Path) -> Vec<String> {
        dir.components()
            .filter_map(|part| part.as_os_str().to_str())
            .map(|name| {
                let single = name
                    .strip_suffix(IES)
                    .map(|stem| format!("{stem}y"))
                    .or_else(|| name.strip_suffix('s').map(str::to_owned))
                    .unwrap_or_else(|| name.to_owned());
                let mut chars = single.chars();
                chars
                    .next()
                    .map(|first| first.to_uppercase().chain(chars).collect())
                    .unwrap_or_default()
            })
            .filter(|surname: &String| !surname.is_empty())
            .collect()
    }

    /// Whether a class's line reaches a contract: a class of a ports module, of a `base.py` in `dir` or above it, or
    /// of a library; none when the line breaks, for a broken line proves nothing.
    fn contracted(outline: &Arc<Outline>, class: &Class, dir: &Path, ancestry: &Ancestry) -> Option<bool> {
        let bases: Vec<PathBuf> = dir.ancestors().map(|above| above.join(BASE)).collect();
        let line = ancestry.of(outline, class).ok()?;
        let port = |path: &Path| {
            path.file_name().is_some_and(|name| name == PORTS_MODULE)
                || path.components().any(|part| part.as_os_str() == PORTS)
        };
        Some(
            line.builtin
                || line.ancestors.iter().any(|ancestor| {
                    ancestor.outline.foreign.is_some()
                        || port(&ancestor.outline.path)
                        || bases.contains(&ancestor.outline.path)
                }),
        )
    }

    /// The nature's suffix and the category of a provider directory: `src/pkg/providers/drivers/store/…` gives
    /// `Driver`, `store`, and the package's root `src/pkg`.
    fn natured(dir: &Path) -> Option<(&'static str, String, PathBuf)> {
        let parts: Vec<&str> = dir.components().filter_map(|part| part.as_os_str().to_str()).collect();
        let at = parts.iter().position(|part| *part == PROVIDERS)?;
        let suffix = match *parts.get(at + 1)? {
            DRIVERS => DRIVER,
            ADAPTERS => ADAPTER,
            _ => return None,
        };
        let category = (*parts.get(at + 2)?).to_owned();
        Some((suffix, category, parts[..at].iter().collect()))
    }

    /// The providers of a directory that descend from no capability port of their category.
    fn capable(&self, root: &Path, dir: &Path, entries: &BTreeSet<String>, ancestry: &Ancestry, sink: &mut Sink) {
        let Some(capability) = &self.spec.capability else {
            return;
        };
        let Some((suffix, category, package)) = Self::natured(dir) else {
            return;
        };
        let ports = package.join(&capability.ports);
        let module = ports.join(format!("{category}{PYTHON}"));
        if !root.join(&module).is_file() && !root.join(ports.join(&category)).is_dir() {
            return;
        }
        // ### A capability port may come from a library: its path, wherever its root, ends in the same tail.
        let tail = capability.ports.join(format!("{category}{PYTHON}"));
        let stem = capability.ports.join(&category);
        let depth = stem.components().count();
        entries
            .iter()
            .filter_map(|entry| entry.strip_suffix(PYTHON).map(|stem| (entry, stem)))
            .filter(|(_, stem)| !stem.starts_with(DUNDER) && !capability.beside.iter().any(|kept| kept == stem))
            .for_each(|(entry, _)| {
                let path = dir.join(entry);
                let text = fs::read_to_string(root.join(&path)).unwrap_or_default();
                let outline = Arc::new(Outline::new(&path, &SupportLang::Python.ast_grep(text).root()));
                outline
                    .classes
                    .values()
                    .filter(|class| class.name.ends_with(suffix))
                    .filter(|class| {
                        ancestry.of(&outline, class).is_ok_and(|line| {
                            !line.ancestors.iter().any(|ancestor| {
                                let path = &ancestor.outline.path;
                                path.ends_with(&tail)
                                    || path
                                        .components()
                                        .collect::<Vec<_>>()
                                        .windows(depth)
                                        .any(|run| run.iter().collect::<PathBuf>() == stem)
                            })
                        })
                    })
                    .for_each(|class| {
                        let detail = format!(
                            "{} meets no {category} port by descent: subclass the capability port of {}",
                            class.name,
                            module.display()
                        );
                        sink.report(&self.rule, &path, class.span.clone(), Some(&detail), None);
                    });
            });
    }

    /// Whether `deny` judges an entry: a file always, a folder when the spec asks for a language's modules and it
    /// holds one at any depth.
    fn judges(&self, root: &Path, dir: &Path, entry: &str) -> bool {
        self.spec.holding.as_ref().is_none_or(|holding| {
            entry
                .strip_suffix('/')
                .is_none_or(|name| !Self::suffixed(root, &dir.join(name), &holding.suffix).is_empty())
        })
    }

    /// The Python modules under a directory, at any depth, their paths from `root`.
    fn modules(root: &Path, dir: &Path) -> Vec<PathBuf> {
        Self::suffixed(root, dir, PYTHON)
    }

    /// The files ending in `suffix` under a directory, at any depth, their paths from `root`.
    fn suffixed(root: &Path, dir: &Path, suffix: &str) -> Vec<PathBuf> {
        fs::read_dir(root.join(dir))
            .into_iter()
            .flatten()
            .flatten()
            .flat_map(|entry| {
                let name = entry.file_name().to_string_lossy().into_owned();
                let path = dir.join(&name);
                match entry.file_type() {
                    Ok(kind) if kind.is_dir() && name != SKIPPED => Self::suffixed(root, &path, suffix),
                    Ok(_) if name.ends_with(suffix) => vec![path],
                    _ => Vec::new(),
                }
            })
            .collect()
    }

    /// Whether a category asks for the companion: it holds one at any depth, or a class with conduct bearing its
    /// surname.
    fn asks(root: &Path, category: &Path, stem: &str) -> bool {
        let surname = Self::surnames(Path::new(category.file_name().unwrap_or_default()));
        let module = format!("{stem}{PYTHON}");
        Self::modules(root, category).iter().any(|path| {
            path.file_name().is_some_and(|name| name == module.as_str())
                || fs::read_to_string(root.join(path)).is_ok_and(|text| {
                    Outline::new(path, &SupportLang::Python.ast_grep(text).root())
                        .classes
                        .values()
                        .filter(|class| class.methods.iter().any(|method| !method.name.starts_with(DUNDER)))
                        .any(|class| {
                            surname
                                .iter()
                                .any(|word| class.name.len() > word.len() && class.name.ends_with(word.as_str()))
                        })
                })
        })
    }

    /// A companion promoted out of the categories of an infrastructure's root, or mixed in both forms.
    fn promoted(&self, root: &Path, dir: &Path, entries: &BTreeSet<String>, sink: &mut Sink) {
        let Some(promote) = &self.spec.promote else {
            return;
        };
        let companion = format!("{}/", promote.companion);
        let module = format!("{}{PYTHON}", promote.companion);
        let categories: Vec<&str> = entries
            .iter()
            .filter(|entry| *entry != &companion)
            .filter_map(|entry| entry.strip_suffix('/'))
            .collect();
        if categories.is_empty() {
            return;
        }
        let asking = categories
            .iter()
            .filter(|category| Self::asks(root, &dir.join(category), &promote.companion))
            .count();
        let forced = asking * 100 > categories.len() * usize::try_from(promote.percent).unwrap_or(usize::MAX);
        let home = dir.join(&promote.companion);
        let opened = root.join(&home).is_dir();
        let left: Vec<PathBuf> = categories
            .iter()
            .flat_map(|category| Self::modules(root, &dir.join(category)))
            .filter(|path| path.file_name().is_some_and(|name| name == module.as_str()))
            .collect();
        let why = if forced {
            format!("{asking} of {} categories ask for {module}: promoted", categories.len())
        } else {
            format!("{} is open beside it: one form, never both", home.display())
        };
        left.iter().filter(|_| forced || opened).for_each(|path| {
            let category = path.strip_prefix(dir).ok().and_then(|rest| rest.components().next());
            let to = category.map_or_else(String::new, |part| {
                home.join(format!("{}{PYTHON}", part.as_os_str().to_string_lossy()))
                    .display()
                    .to_string()
            });
            let detail = format!("{why}, it goes to {to}");
            sink.report(&self.rule, path, Sink::origin(), Some(&detail), None);
        });
        fs::read_dir(root.join(&home))
            .into_iter()
            .flatten()
            .flatten()
            .filter_map(|entry| {
                entry
                    .file_name()
                    .to_str()
                    .and_then(|name| name.strip_suffix(PYTHON))
                    .map(str::to_owned)
            })
            .filter(|stem| !stem.starts_with(DUNDER) && !categories.contains(&stem.as_str()))
            .for_each(|stem| {
                let detail = format!("{stem}{PYTHON} serves no category: {} has no {stem}/", dir.display());
                sink.report(
                    &self.rule,
                    &home.join(format!("{stem}{PYTHON}")),
                    Sink::origin(),
                    Some(&detail),
                    None,
                );
            });
    }

    /// How many times the Python files under `within` write each identifier.
    fn named(root: &Path, within: &Path) -> BTreeMap<String, usize> {
        Self::modules(root, within)
            .iter()
            .filter_map(|path| fs::read_to_string(root.join(path)).ok())
            .fold(BTreeMap::new(), |mut counts, text| {
                SupportLang::Python
                    .ast_grep(text.as_str())
                    .root()
                    .dfs()
                    .filter(|leaf| leaf.kind() == IDENTIFIER)
                    .for_each(|leaf| *counts.entry(leaf.text().into_owned()).or_default() += 1);
                counts
            })
    }

    /// The classes of the judged modules of a directory that nobody names but their own definition.
    fn unused(&self, root: &Path, dir: &Path, entries: &BTreeSet<String>, sink: &mut Sink) {
        let Some(used) = &self.spec.used else {
            return;
        };
        let judged: Vec<&String> = entries
            .iter()
            .filter(|entry| {
                entry
                    .strip_suffix(PYTHON)
                    .is_some_and(|stem| used.modules.iter().any(|module| module == stem))
            })
            .collect();
        let application = dir
            .parent()
            .is_some_and(|package| root.join(package).join(&used.when).is_file());
        if judged.is_empty() || !application {
            return;
        }
        let counts = Self::named(root, &used.within);
        judged
            .iter()
            .flat_map(|entry| {
                let path = dir.join(entry);
                let text = fs::read_to_string(root.join(&path)).unwrap_or_default();
                Outline::new(&path, &SupportLang::Python.ast_grep(text).root())
                    .classes
                    .into_values()
                    .filter(|class| counts.get(&class.name).copied().unwrap_or_default() <= 1)
                    .map(move |class| (path.clone(), class))
                    .collect::<Vec<_>>()
            })
            .for_each(|(path, class)| {
                let detail = format!(
                    "{} is named nowhere but its definition: nobody raises, catches or subclasses it",
                    class.name
                );
                sink.report(&self.rule, &path, class.span.clone(), Some(&detail), None);
            });
    }

    /// The hook a class applies at, and whether it overrides it: the hook its declared method names, or else the
    /// first, in the hooks' order, whose methods it overrides.
    fn applies<'h>(hooks: &'h Hooks, class: &Class, declared: Option<&str>) -> Option<(&'h str, bool)> {
        let overrides = |hook: &Hook| class.methods.iter().any(|method| hook.methods.contains(&method.name));
        match declared {
            Some(method) => hooks
                .order
                .iter()
                .find(|hook| hook.methods.iter().any(|name| name == method))
                .map(|hook| {
                    let own = class
                        .methods
                        .iter()
                        .any(|written| written.name == method || written.name.strip_prefix(ASYNC) == Some(method));
                    (hook.folder.as_str(), own)
                }),
            None => hooks
                .order
                .iter()
                .find(|hook| overrides(hook))
                .map(|hook| (hook.folder.as_str(), true)),
        }
    }

    /// The string a class's body binds to `name` at its top level, when it binds one: `HOOK: ClassVar[str] = "x"`, or
    /// a member of a bank of hooks, `Hook.AFTER_MODEL`, read as its name in lowercase.
    fn bound(text: &str, class: &str, name: &str) -> Option<String> {
        let tree = SupportLang::Python.ast_grep(text);
        let root = tree.root();
        let found = root
            .dfs()
            .filter(|node| node.kind() == CLASS_DEFINITION)
            .find(|node| node.field(NAME_FIELD).is_some_and(|named| named.text() == class))?
            .field(BODY_FIELD)?
            .children()
            .filter_map(|statement| statement.children().find(|inner| inner.kind() == ASSIGNMENT))
            .find(|assignment| assignment.field(LEFT_FIELD).is_some_and(|left| left.text() == name))?
            .field(RIGHT_FIELD)?
            .text()
            .trim_matches(['"', '\''])
            .to_owned();
        Some(
            found
                .rsplit_once('.')
                .map_or(found.clone(), |(_, member)| member.to_lowercase()),
        )
    }

    /// A folder cut by hooks: at its root only the hooks' folders and the companions; under a hook's folder, each
    /// entity applying at that hook.
    fn hooked(&self, root: &Path, dir: &Path, entries: &BTreeSet<String>, sink: &mut Sink) {
        let Some(hooks) = &self.spec.hooks else {
            return;
        };
        let parts: Vec<&str> = dir.components().filter_map(|part| part.as_os_str().to_str()).collect();
        let Some(at) = parts.iter().position(|part| *part == hooks.anchor) else {
            return;
        };
        let folders: Vec<&str> = hooks.order.iter().map(|hook| hook.folder.as_str()).collect();
        let Some(folder) = parts.get(at + 1) else {
            entries
                .iter()
                .filter(|entry| {
                    entry.strip_suffix('/').is_none_or(|name| !folders.contains(&name))
                        && entry.strip_suffix(PYTHON).is_none_or(|stem| {
                            !stem.starts_with(DUNDER) && !hooks.beside.iter().any(|kept| kept == stem)
                        })
                })
                .for_each(|entry| {
                    let detail = format!(
                        "{entry} sits beside the hooks: every {} goes under {}/, the folder of when it applies",
                        hooks.suffix,
                        folders.join("/, ")
                    );
                    self.found(root, dir, entry, &detail, sink);
                });
            return;
        };
        entries
            .iter()
            .filter(|entry| entry.ends_with(PYTHON) && !entry.starts_with(DUNDER))
            .for_each(|entry| {
                let path = dir.join(entry);
                let text = fs::read_to_string(root.join(&path)).unwrap_or_default();
                Outline::new(&path, &SupportLang::Python.ast_grep(text.as_str()).root())
                    .classes
                    .values()
                    .filter(|class| class.name.ends_with(hooks.suffix.as_str()))
                    .for_each(|class| {
                        let declared = Self::bound(&text, &class.name, &hooks.declared);
                        let detail = match (declared.as_deref(), Self::applies(hooks, class, declared.as_deref())) {
                            (Some(method), None) => Some(format!("{} declares {method}, which is no hook", class.name)),
                            (Some(method), Some((_, false))) => {
                                Some(format!("{} declares {method} and does not override it", class.name))
                            }
                            (_, Some((hook, _))) if hook != *folder => Some(format!(
                                "{} applies at {hook}: it goes under {hook}/, not {folder}/ (declare `{}` to name its main hook)",
                                class.name, hooks.declared
                            )),
                            _ => None,
                        };
                        if let Some(detail) = detail {
                            sink.report(&self.rule, &path, class.span.clone(), Some(&detail), None);
                        }
                    });
            });
    }

    /// The classes of a directory written twice: the same body but for their name, each a finding naming the other.
    fn twinned(&self, root: &Path, dir: &Path, entries: &BTreeSet<String>, sink: &mut Sink) {
        let Some(twin) = &self.spec.twin else {
            return;
        };
        let least = usize::try_from(twin.least).unwrap_or(usize::MAX);
        let read: Vec<(PathBuf, Arc<Class>, Vec<String>)> = entries
            .iter()
            .filter_map(|entry| entry.strip_suffix(PYTHON).map(|stem| (entry, stem)))
            .filter(|(_, stem)| !stem.starts_with(DUNDER) && !twin.beside.iter().any(|kept| kept == stem))
            .flat_map(|(entry, _)| {
                let path = dir.join(entry);
                let text = fs::read_to_string(root.join(&path)).unwrap_or_default();
                let outline = Outline::new(&path, &SupportLang::Python.ast_grep(text.as_str()).root());
                let Bodies(mut bodies) = Bodies::read(&text);
                outline
                    .classes
                    .into_values()
                    .filter(|class| class.methods.iter().any(|method| !method.name.starts_with(DUNDER)))
                    .filter_map(|class| {
                        let tokens = bodies.remove(&class.name)?;
                        (tokens.len() >= least).then(|| (path.clone(), class, tokens))
                    })
                    .collect::<Vec<_>>()
            })
            .collect();
        read.iter()
            .filter_map(|(path, class, tokens)| {
                let others: Vec<&str> = read
                    .iter()
                    .filter(|(_, other, body)| other.name != class.name && body == tokens)
                    .map(|(_, other, _)| other.name.as_str())
                    .collect();
                (!others.is_empty()).then(|| {
                    let detail = format!(
                        "{} is written again as {}: the body differs only in its name, lift it to base.py",
                        class.name,
                        others.join(", ")
                    );
                    (path, class, detail)
                })
            })
            .for_each(|(path, class, detail)| sink.report(&self.rule, path, class.span.clone(), Some(&detail), None));
    }

    /// Whether a class writes `Protocol` among its own bases.
    fn protocol(class: &Class) -> bool {
        class.bases.iter().any(|base| match base {
            Base::Name(name) | Base::Expression(name) => name.ends_with(PROTOCOL),
        })
    }

    /// The Protocols ending in `Port` that the ports modules of a directory and of every folder above it declare:
    /// `ports.py`, `ports/*.py` and `ports/*/*.py` beside each, with the module's path from `root`.
    fn shapes(root: &Path, dir: &Path) -> Vec<(Arc<Outline>, Arc<Class>)> {
        let read = |path: PathBuf| {
            let text = fs::read_to_string(root.join(&path)).ok()?;
            Some(Arc::new(Outline::new(
                &path,
                &SupportLang::Python.ast_grep(text).root(),
            )))
        };
        let modules = |folder: PathBuf| -> Vec<PathBuf> {
            fs::read_dir(root.join(&folder))
                .into_iter()
                .flatten()
                .flatten()
                .flat_map(|entry| {
                    let path = folder.join(entry.file_name());
                    let inner: Vec<PathBuf> = fs::read_dir(root.join(&path))
                        .into_iter()
                        .flatten()
                        .flatten()
                        .map(|more| path.join(more.file_name()))
                        .collect();
                    std::iter::once(path).chain(inner).collect::<Vec<_>>()
                })
                .filter(|path| path.to_str().is_some_and(|text| text.ends_with(PYTHON)))
                .collect()
        };
        dir.ancestors()
            .filter(|above| above.components().count() > 1)
            .flat_map(|above| {
                std::iter::once(above.join(PORTS_MODULE))
                    .chain(modules(above.join(PORTS)))
                    .collect::<Vec<_>>()
            })
            .filter_map(read)
            .flat_map(|outline| {
                outline
                    .classes
                    .values()
                    .filter(|class| Self::protocol(class) && class.name.ends_with(PORT))
                    .map(|class| (Arc::clone(&outline), Arc::clone(class)))
                    .collect::<Vec<_>>()
            })
            .collect()
    }

    /// The names a class declares: its methods and the names its body binds.
    fn members(class: &Class) -> BTreeSet<&str> {
        class
            .methods
            .iter()
            .map(|method| method.name.as_str())
            .chain(class.bindings.iter().map(|binding| binding.name.as_str()))
            .filter(|name| !name.starts_with(DUNDER))
            .collect()
    }

    /// The entities of a directory that descend from no contract of their category: a class with conduct, a class of
    /// none when a sibling descends from a contract (`bare`), and a class that has every member of a Protocol named
    /// for it, yet does not subclass it (`shape`).
    fn ported(&self, root: &Path, dir: &Path, entries: &BTreeSet<String>, ancestry: &Ancestry, sink: &mut Sink) {
        let Some(ported) = &self.spec.ported else {
            return;
        };
        let surnames = Self::surnames(dir);
        let modules: Vec<(PathBuf, Arc<Outline>)> = entries
            .iter()
            .filter_map(|entry| entry.strip_suffix(PYTHON).map(|stem| (entry, stem)))
            .filter(|(_, stem)| !stem.starts_with(DUNDER) && !ported.beside.iter().any(|kept| kept == stem))
            .map(|(entry, _)| {
                let path = dir.join(entry);
                let text = fs::read_to_string(root.join(&path)).unwrap_or_default();
                let outline = Arc::new(Outline::new(&path, &SupportLang::Python.ast_grep(text).root()));
                (path, outline)
            })
            .collect();
        let entity = |class: &Class| {
            surnames
                .iter()
                .any(|surname| class.name.len() > surname.len() && class.name.ends_with(surname.as_str()))
                && !Self::protocol(class)
        };
        let conduct = |class: &Class| class.methods.iter().any(|method| !method.name.starts_with(DUNDER));
        let siblings = modules.iter().any(|(_, outline)| {
            outline.classes.values().any(|class| {
                entity(class)
                    && !class.bases.is_empty()
                    && Self::contracted(outline, class, dir, ancestry) == Some(true)
            })
        });
        for (path, outline) in &modules {
            for class in outline
                .classes
                .values()
                .filter(|class| entity(class))
                .filter(|class| conduct(class) || (ported.bare && siblings))
                .filter(|class| {
                    class.bases.is_empty() || Self::contracted(outline, class, dir, ancestry) == Some(false)
                })
            {
                let detail = format!(
                    "{} descends from no port, no base.py and no library: subclass its category's contract",
                    class.name
                );
                sink.report(&self.rule, path, class.span.clone(), Some(&detail), None);
            }
        }
        if ported.shape {
            self.shaped(root, dir, &modules, ancestry, sink);
        }
    }

    /// The classes of a directory that have every member of a Protocol named for them, and do not subclass it.
    fn shaped(
        &self,
        root: &Path,
        dir: &Path,
        modules: &[(PathBuf, Arc<Outline>)],
        ancestry: &Ancestry,
        sink: &mut Sink,
    ) {
        let protocols = Self::shapes(root, dir);
        for (path, outline) in modules {
            for class in outline.classes.values().filter(|class| !Self::protocol(class)) {
                let Ok(line) = ancestry.of(outline, class) else {
                    continue;
                };
                let mut have = Self::members(class);
                for ancestor in line.ancestors.iter() {
                    have.extend(Self::members(&ancestor.class));
                }
                for (_, port) in protocols
                    .iter()
                    .filter(|(_, port)| {
                        port.name
                            .strip_suffix(PORT)
                            .is_some_and(|stem| stem.len() > 2 && class.name.ends_with(stem))
                    })
                    .filter(|(_, port)| !line.ancestors.iter().any(|ancestor| ancestor.class.name == port.name))
                    .filter(|(_, port)| {
                        let wanted = Self::members(port);
                        !wanted.is_empty() && wanted.is_subset(&have)
                    })
                {
                    let detail = format!(
                        "{} meets {} by shape alone: subclass it, so the contract is declared where the entity is",
                        class.name, port.name
                    );
                    sink.report(&self.rule, path, class.span.clone(), Some(&detail), None);
                }
            }
        }
    }

    /// A directory that holds too few: a family under one package, or nothing at all.
    fn sparse(&self, root: &Path, dir: &Path, entries: &BTreeSet<String>, sink: &mut Sink) {
        self.alone(root, dir, sink);
        self.stray(dir, entries, sink);
    }

    /// A directory that holds nothing: what a module moved or deleted left of its `__pycache__`.
    fn stray(&self, dir: &Path, entries: &BTreeSet<String>, sink: &mut Sink) {
        if self.spec.stray && entries.is_empty() {
            let detail = "it holds nothing but a __pycache__";
            sink.report(&self.rule, dir, Sink::origin(), Some(detail), None);
        }
    }

    /// A package under which two classes end in the `alone` suffix: a family, one finding at the directory.
    fn alone(&self, root: &Path, dir: &Path, sink: &mut Sink) {
        if let Some(suffix) = &self.spec.alone {
            let found = Self::entities(root, dir, suffix);
            if found.len() > 1 {
                let classes: Vec<&str> = found.iter().map(|(_, class)| class.as_str()).collect();
                let detail = format!(
                    "{} {suffix} classes under one package ({}): one entity a package, a sibling's helper is its node",
                    found.len(),
                    classes.join(", "),
                );
                sink.report(&self.rule, dir, Sink::origin(), Some(&detail), None);
            }
        }
    }

    fn check(&self, root: &Path, dir: &Path, entries: &BTreeSet<String>, ancestry: &Ancestry, sink: &mut Sink) {
        let company = self.company.as_ref().map(|company| company.at(dir));
        if let Some(company) = company.as_ref().filter(|company| company.skips(root, dir)) {
            company
                .flat(root, dir, entries)
                .into_iter()
                .for_each(|(path, span, detail)| sink.report(&self.rule, &path, span, Some(&detail), None));
            return;
        }
        self.spec
            .entity
            .iter()
            .for_each(|suffix| self.entity(root, dir, entries, suffix, sink));
        self.sparse(root, dir, entries, sink);
        if let Some(suffix) = &self.spec.brand
            && !self.branded(root, dir, entries, suffix)
        {
            return;
        }
        if let Some(company) = &company {
            for (path, span, detail) in company.judge(root, dir, entries, ancestry) {
                sink.report(&self.rule, &path, span, Some(&detail), None);
            }
        }
        self.spec.allow.iter().for_each(|allow| {
            entries
                .iter()
                .filter(|entry| !allow.iter().any(|glob| glob.matches(entry.as_str())))
                .for_each(|entry| self.found(root, dir, entry, &format!("{entry} is not allowed"), sink));
        });
        self.spec.deny.iter().for_each(|deny| {
            entries
                .iter()
                .filter(|entry| deny.matches(entry.as_str()))
                .filter(|entry| self.judges(root, dir, entry))
                .for_each(|entry| self.found(root, dir, entry, &format!("{entry} is banned"), sink));
        });
        self.spec
            .require
            .iter()
            .filter(|glob| !entries.iter().any(|entry| glob.matches(entry.as_str())))
            .for_each(|glob| {
                sink.report(
                    &self.rule,
                    dir,
                    Sink::origin(),
                    Some(&format!("{glob} is missing")),
                    None,
                );
            });
        self.spec.name.iter().for_each(|name| {
            entries
                .iter()
                .filter(|entry| {
                    self.spec
                        .only
                        .as_ref()
                        .is_none_or(|only| only.iter().any(|glob| glob.matches(entry.as_str())))
                })
                .filter(|entry| !name.matches(entry.trim_end_matches('/')))
                .for_each(|entry| self.found(root, dir, entry, &self.mismatch(name, entry), sink));
        });
        self.categories(root, dir, entries, sink);
        entries
            .iter()
            .filter(|_| self.spec.twins)
            .filter_map(|entry| entry.strip_suffix(".py").map(|stem| (entry, stem)))
            .filter(|(_, stem)| entries.contains(&format!("{stem}/")))
            .for_each(|(entry, stem)| {
                self.found(
                    root,
                    dir,
                    entry,
                    &format!("{entry} sits beside {stem}/: one name, one place"),
                    sink,
                );
            });
        self.crowded(dir, entries, sink);
        self.thin(root, dir, entries, ancestry, sink);
        self.ported(root, dir, entries, ancestry, sink);
        self.capable(root, dir, entries, ancestry, sink);
        self.twinned(root, dir, entries, sink);
        self.promoted(root, dir, entries, sink);
        self.unused(root, dir, entries, sink);
        self.hooked(root, dir, entries, sink);
        self.spec.units.iter().for_each(|fold| {
            Folding(fold)
                .judge(root, dir, entries)
                .iter()
                .for_each(|(entry, detail)| {
                    sink.report(&self.rule, &dir.join(entry), Sink::origin(), Some(detail), None);
                });
        });
        self.spec.mirror.iter().for_each(|mirror| {
            Mirroring(mirror, &self.exempt)
                .judge(root, dir, entries)
                .iter()
                .for_each(|(entry, detail)| {
                    sink.report(&self.rule, &dir.join(entry), Sink::origin(), Some(detail), None);
                });
        });
    }

    fn safety(rule: &Rule, spec: &TreeSpec) -> Result<Option<Safety>, Fault> {
        match (&rule.fix, &spec.remedy) {
            (_, Some(TreeRemedy::Rename)) if spec.entity.is_none() => Err(Fault::FixMismatch { rule: rule.id.clone() }),
            (_, Some(TreeRemedy::Adopt)) if spec.brand.is_none() => Err(Fault::FixMismatch { rule: rule.id.clone() }),
            (FixPolicy::Safe, Some(_)) => Ok(Some(Safety::Safe)),
            (FixPolicy::Unsafe, Some(_)) => Ok(Some(Safety::Unsafe)),
            (FixPolicy::None { .. }, None) => Ok(None),
            _ => Err(Fault::FixMismatch { rule: rule.id.clone() }),
        }
    }

    /// What moves the entries this rule flags, when its remedy does.
    pub(crate) fn relocating(&self) -> Option<Relocating> {
        let way = match self.spec.remedy.as_ref()? {
            TreeRemedy::Drop => return None,
            TreeRemedy::Split => Way::Split,
            TreeRemedy::Nest(under) => Way::Nest(under.clone()),
            TreeRemedy::Rename => Way::Rename(self.spec.entity.as_deref()?.to_lowercase()),
            TreeRemedy::Fold => Way::Fold,
            TreeRemedy::Adopt => Way::Adopt(self.spec.brand.clone()?),
        };
        Some(Relocating {
            rule: self.rule.id.clone(),
            safety: self.safety?,
            way,
        })
    }

    /// A rule over directories.
    ///
    /// # Errors
    /// A fix policy and a `remedy` in the spec that disagree.
    pub fn new(
        rule: &Rule,
        spec: &TreeSpec,
        scope: ScopeMatcher,
        profiles: &BTreeMap<Kind, Profile>,
    ) -> Result<Self, Fault> {
        Ok(Self {
            rule: rule.clone(),
            scope,
            spec: spec.clone(),
            safety: Self::safety(rule, spec)?,
            declared: spec
                .categories
                .iter()
                .filter_map(|kind| profiles.get(kind))
                .flat_map(|profile| profile.categories.iter().cloned())
                .collect(),
            cap: spec
                .categories
                .iter()
                .filter_map(|kind| profiles.get(kind))
                .filter_map(|profile| profile.thresholds.get("cap").copied())
                .min(),
            capped: spec
                .categories
                .iter()
                .filter_map(|kind| profiles.get(kind))
                .filter(|profile| profile.thresholds.contains_key("cap"))
                .flat_map(|profile| profile.categories.iter())
                .collect::<BTreeSet<_>>()
                .len(),
            exempt: spec
                .mirror
                .iter()
                .filter_map(|mirror| mirror.by.as_ref())
                .filter_map(|kind| profiles.get(kind))
                .flat_map(|profile| profile.exempt.iter())
                .filter_map(|name| name.parse().ok())
                .collect(),
            company: spec.companions.as_ref().map(|companions| {
                let profile = profiles.get(&companions.kind);
                Company {
                    judge: companions.judge.clone(),
                    kind: companions.kind.as_str().to_owned(),
                    suffix: profile.and_then(|profile| profile.suffix.clone()).unwrap_or_default(),
                    stems: profile.map(|profile| profile.companions.clone()).unwrap_or_default(),
                    surnames: Vec::new(),
                    kinds: profiles.values().cloned().collect(),
                    shared: Vec::new(),
                }
            }),
        })
    }
}

impl TreeEngine {
    fn entries(root: &Path, dir: &Path) -> Result<BTreeSet<String>, Fault> {
        let full = root.join(dir);
        fs::read_dir(&full)
            .and_then(|read| {
                read.map(|entry| {
                    entry.and_then(|entry| {
                        let name = entry.file_name().to_string_lossy().into_owned();
                        let slash = if entry.file_type()?.is_dir() { "/" } else { "" };
                        Ok((name, slash))
                    })
                })
                .filter(|entry| !entry.as_ref().is_ok_and(|(name, _)| name == SKIPPED))
                .map(|entry| entry.map(|(name, slash)| format!("{name}{slash}")))
                .collect()
            })
            .map_err(|error| Fault::io(&full, &error))
    }

    /// The engine over its rules.
    #[must_use]
    pub fn new(rules: Vec<TreeRule>) -> Self {
        Self { rules }
    }

    /// The findings of every rule that looks at a directory, its path from `root`, the bases of its classes resolved
    /// by `ancestry`.
    pub(crate) fn check(&self, root: &Path, dir: &Path, ancestry: &Ancestry, sink: &mut Sink) {
        let looking: Vec<&TreeRule> = self.rules.iter().filter(|rule| rule.looks(dir)).collect();
        if looking.is_empty() {
            return;
        }
        match Self::entries(root, dir) {
            Ok(entries) => looking
                .iter()
                .for_each(|rule| rule.check(root, dir, &entries, ancestry, sink)),
            Err(fault) => sink.faults.push(fault),
        }
    }
}
