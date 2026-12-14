use std::collections::BTreeSet;
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::Arc;

use ast_grep_language::{LanguageExt, SupportLang};
use law_model::{Judge, Profile, Span};

use crate::ancestry::Ancestry;
use crate::brand::Brand;
use crate::engine::Sink;
use crate::outline::{Class, Outline};
use crate::tree::{SKIPPED, TreeRule};

const PYTHON: &str = ".py";
const SLASH: char = '/';
const INIT: &str = "__init__.py";
const DOT: char = '.';
const LIST: &str = ", ";
const WIRE: &str = "Wire";
const PROTOCOL: [&str; 2] = ["typing.Protocol", "typing_extensions.Protocol"];
const DATA: [&str; 5] = ["Enum", "Error", "Exception", "TypedDict", "NamedTuple"];
const CALL: char = '(';
const GENERIC: char = '[';
const CLASS: &str = "class ";
/// A module standing for any module of a directory: whether a kind's home reaches the directory itself.
const PROBE: &str = "__probe__.py";

/// A finding of a companions check: where, the span of the class it names or the origin, and what it says.
pub(crate) type Verdict = (PathBuf, Span, String);

/// What a kind keeps beside its entity: the closed list of companions its profile declares, the suffix of its entity
/// classes, and the one way a rule judges a directory by them.
#[derive(Clone)]
pub(crate) struct Company {
    pub(crate) judge: Judge,
    pub(crate) kind: String,
    pub(crate) suffix: String,
    pub(crate) stems: Vec<String>,
    /// The surnames an entity of a kind with no suffix of its own bears, read off the folders above the directory.
    pub(crate) surnames: Vec<String>,
    /// Every kind declared: one that names its entities (a suffix, a base) names them in its home too, whatever kind
    /// the rule judges by, and one whose home reaches the directory lends its shared companions.
    pub(crate) kinds: Arc<[Profile]>,
    /// The companions a family of the directory shares, by the kinds whose home reaches it.
    pub(crate) shared: Vec<String>,
}

/// A unit of a folder of brands that may read a companion: its name, and the modules it is made of.
struct Unit {
    name: String,
    files: Vec<PathBuf>,
}

impl Company {
    /// The company judging one directory: a kind with no suffix of its own (`logic`) has entities that bear the
    /// surname of a folder above them (`agents` → `Agent`); a family there shares the companions the kinds whose home
    /// reaches the directory declare `shared`.
    pub(crate) fn at(&self, dir: &Path) -> Self {
        let probe = dir.join(PROBE);
        Self {
            surnames: if self.suffix.is_empty() {
                TreeRule::surnames(dir)
            } else {
                Vec::new()
            },
            shared: self
                .kinds
                .iter()
                .filter(|kind| kind.home.iter().any(|glob| glob.matches(&probe)))
                .flat_map(|kind| kind.shared.iter().cloned())
                .collect(),
            ..self.clone()
        }
    }

    /// Whether a class name is an entity's: it ends in the kind's suffix, or in a surname of the folders above it.
    fn named(&self, name: &str) -> bool {
        match self.suffix.as_str() {
            "" => self
                .surnames
                .iter()
                .any(|surname| name.len() > surname.len() && name.ends_with(surname.as_str())),
            suffix => name.ends_with(suffix),
        }
    }

    /// Whether a module of `dir` called `stem` writing `classes` is a brand's file.
    fn brand(&self, dir: &str, stem: &str, classes: &[String]) -> bool {
        match self.suffix.as_str() {
            "" => self
                .surnames
                .iter()
                .any(|surname| Brand::file(dir, stem, classes, surname)),
            suffix => Brand::file(dir, stem, classes, suffix),
        }
    }

    fn module(&self) -> String {
        format!("{}{PYTHON}", self.kind)
    }

    /// The bare stem of an entry: `wires` of `wires.py` and of `wires/`; none for a file that is not Python.
    fn stem(entry: &str) -> Option<&str> {
        entry.strip_suffix(PYTHON).or_else(|| entry.strip_suffix(SLASH))
    }

    /// The companion an entry is, when its stem is declared.
    fn declared<'a>(&self, entry: &'a str) -> Option<&'a str> {
        Self::stem(entry).filter(|stem| self.stems.iter().any(|declared| declared == stem))
    }

    fn called(&self, path: &Path) -> bool {
        path.file_name()
            .and_then(|name| name.to_str())
            .is_some_and(|name| self.stems.iter().any(|stem| stem == name))
    }

    /// Whether a directory holds entities beside which a companion stands: the kind's module (`driver.py`, an entity's
    /// package) or a module holding an entity (a brand's file, a family's). A directory of folders alone is a category
    /// or a capability.
    fn packaged(&self, root: &Path, dir: &Path) -> bool {
        root.join(dir).join(self.module()).is_file()
            || fs::read_dir(root.join(dir))
                .into_iter()
                .flatten()
                .flatten()
                .any(|entry| {
                    let name = entry.file_name();
                    let module = dir.join(&name);
                    name.to_str().is_some_and(|name| name.ends_with(PYTHON))
                        && self.declared(&name.to_string_lossy()).is_none()
                        && self.holds(root, &module).is_some()
                })
    }

    /// Whether a directory is a companion's folder, or a folder inside one: judged by no check of the rule. A folder
    /// named like a companion is one only inside an entity's package; beside no `<kind>.py` it is a category or a
    /// capability (`store/auth/`), judged as any other.
    pub(crate) fn skips(&self, root: &Path, dir: &Path) -> bool {
        let companion = |dir: &Path| self.called(dir) && dir.parent().is_some_and(|parent| self.packaged(root, parent));
        companion(dir) || dir.parent().is_some_and(companion)
    }

    /// A companion's folder holds modules only: each entry of it that is no Python module is a finding. Silent for any
    /// other judge, and for a directory that is no companion's folder.
    pub(crate) fn flat(&self, root: &Path, dir: &Path, entries: &BTreeSet<String>) -> Vec<Verdict> {
        let folder = self.called(dir) && dir.parent().is_some_and(|parent| self.packaged(root, parent));
        entries
            .iter()
            .filter(|_| folder && self.judge == Judge::Flat)
            .filter(|entry| !entry.ends_with(PYTHON))
            .map(|entry| {
                let name = dir.file_name().and_then(|name| name.to_str()).unwrap_or_default();
                let detail = format!("{entry} sits in {name}/, a companion: a companion holds modules only, one level");
                (dir.join(entry.trim_end_matches(SLASH)), Sink::origin(), detail)
            })
            .collect()
    }

    /// The Python modules an entry is made of: itself, or every module below the folder.
    fn modules(root: &Path, path: &Path) -> Vec<PathBuf> {
        match fs::read_dir(root.join(path)) {
            Ok(read) => read
                .flatten()
                .filter(|entry| entry.file_name() != SKIPPED)
                .flat_map(|entry| Self::modules(root, &path.join(entry.file_name())))
                .collect(),
            Err(_) => path
                .to_str()
                .is_some_and(|text| text.ends_with(PYTHON))
                .then(|| path.to_owned())
                .into_iter()
                .collect(),
        }
    }

    fn outline(root: &Path, path: &Path) -> Arc<Outline> {
        let text = fs::read_to_string(root.join(path)).unwrap_or_default();
        Arc::new(Outline::new(path, &SupportLang::Python.ast_grep(text).root()))
    }

    /// The top-level classes of a module, in the order it writes them.
    fn top(outline: &Outline) -> Vec<&Arc<Class>> {
        outline
            .every
            .iter()
            .filter(|class| {
                outline
                    .classes
                    .get(&class.name)
                    .is_some_and(|own| Arc::ptr_eq(own, class))
            })
            .collect()
    }

    /// Whether a class of a module is an entity: named for the judged kind, or one of a kind that names its entities
    /// and houses the module (`base: Piece` under `logic/state/channels/`).
    fn entity(&self, outline: &Outline, class: &Class) -> bool {
        self.named(&class.name)
            || self
                .kinds
                .iter()
                .filter(|kind| kind.names() && kind.houses(&outline.path))
                .any(|kind| {
                    let bases: Vec<String> = class
                        .bases
                        .iter()
                        .map(|base| Ancestry::written(outline, base))
                        .collect();
                    kind.identifies(&class.name, &bases)
                })
    }

    /// The first entity class an entry holds, a module or anywhere below a folder.
    fn holds(&self, root: &Path, path: &Path) -> Option<String> {
        Self::modules(root, path).iter().find_map(|module| {
            let outline = Self::outline(root, module);
            Self::top(&outline)
                .into_iter()
                .find(|class| self.entity(&outline, class))
                .map(|class| class.name.clone())
        })
    }

    fn free(&self, root: &Path, dir: &Path, entries: &BTreeSet<String>) -> Vec<Verdict> {
        let module = self.module();
        entries
            .iter()
            .filter(|entry| *entry != INIT && **entry != module && self.declared(entry).is_none())
            .filter(|entry| self.holds(root, &dir.join(entry.trim_end_matches(SLASH))).is_none())
            .map(|entry| {
                let detail = format!("{entry} is no companion of a {} ({})", self.kind, self.stems.join(LIST));
                (dir.join(entry.trim_end_matches(SLASH)), Sink::origin(), detail)
            })
            .collect()
    }

    fn lone(&self, root: &Path, dir: &Path, entries: &BTreeSet<String>) -> Vec<Verdict> {
        let module = self.module();
        entries
            .iter()
            .filter(|entry| **entry != module && self.declared(entry).is_none())
            .filter_map(|entry| {
                let path = dir.join(entry.trim_end_matches(SLASH));
                let class = self.holds(root, &path)?;
                Some((path, Sink::origin(), format!("{entry} holds {class}")))
            })
            .collect()
    }

    /// The modules of the declared companions of a directory but those named, each with its companion.
    fn companions<'a>(
        &'a self,
        root: &'a Path,
        dir: &'a Path,
        entries: &'a BTreeSet<String>,
        but: &'a [String],
    ) -> impl Iterator<Item = (String, PathBuf)> + 'a {
        let packaged = self.packaged(root, dir);
        entries
            .iter()
            .filter(move |entry| packaged || !entry.ends_with(SLASH))
            .filter_map(|entry| self.declared(entry).map(|stem| (stem, entry)))
            .filter(|(stem, _)| !but.iter().any(|kept| kept == stem))
            .flat_map(move |(stem, entry)| {
                Self::modules(root, &dir.join(entry.trim_end_matches(SLASH)))
                    .into_iter()
                    .map(move |module| (stem.to_owned(), module))
            })
    }

    fn entities(&self, root: &Path, dir: &Path, entries: &BTreeSet<String>, allowed: &[String]) -> Vec<Verdict> {
        self.companions(root, dir, entries, allowed)
            .flat_map(|(stem, module)| {
                let outline = Self::outline(root, &module);
                Self::top(&outline)
                    .into_iter()
                    .filter(|class| self.entity(&outline, class))
                    .map(|class| {
                        let detail = format!("{} is an entity in {stem}, a companion", class.name);
                        (module.clone(), class.span.clone(), detail)
                    })
                    .collect::<Vec<_>>()
            })
            .collect()
    }

    /// The third-party class a class inherits directly, when one of its bases resolves to one.
    fn third(ancestry: &Ancestry, outline: &Arc<Outline>, class: &Class) -> Option<String> {
        class.bases.iter().find_map(|base| ancestry.third(outline, base))
    }

    /// The third-party class a class corrects: one it inherits directly, and writes methods over. A class that only
    /// binds fields over a library's base (a `msgspec.Struct`, a `BaseModel`) declares data, it corrects nothing.
    fn vendored(ancestry: &Ancestry, outline: &Arc<Outline>, class: &Class) -> Option<String> {
        Self::third(ancestry, outline, class).filter(|_| !class.methods.is_empty())
    }

    fn vendor(
        &self,
        root: &Path,
        dir: &Path,
        entries: &BTreeSet<String>,
        ancestry: &Ancestry,
        but: &[String],
    ) -> Vec<Verdict> {
        let own = entries
            .iter()
            .filter(|entry| entry.ends_with(PYTHON) && self.declared(entry).is_none())
            .map(|entry| dir.join(entry));
        let modules: Vec<PathBuf> = own
            .chain(self.companions(root, dir, entries, but).map(|(_, module)| module))
            .collect();
        modules
            .iter()
            .flat_map(|module| {
                let outline = Self::outline(root, module);
                Self::top(&outline)
                    .into_iter()
                    .filter(|class| !self.entity(&outline, class))
                    .filter_map(|class| {
                        let base = Self::vendored(ancestry, &outline, class)?;
                        let detail = format!("{} inherits {base}, a third-party class", class.name);
                        Some((module.clone(), class.span.clone(), detail))
                    })
                    .collect::<Vec<_>>()
            })
            .collect()
    }

    /// The companion another class of an entity's module reads as: a wire, a vendored class, a port, a model, or the
    /// handle the entity hands out — a class its bases name, or its module calls.
    fn route(
        &self,
        ancestry: &Ancestry,
        outline: &Arc<Outline>,
        text: &str,
        kept: &Class,
        class: &Class,
    ) -> &'static str {
        let written: Vec<String> = class
            .bases
            .iter()
            .map(|base| Ancestry::written(outline, base))
            .collect();
        // ### The entity's own `class` line parameterises a holder by it, or the module calls it into being.
        let opening = format!("{CLASS}{}", kept.name);
        let handed = text
            .lines()
            .find(|line| line.starts_with(&opening))
            .is_some_and(|line| line.contains(&format!("{GENERIC}{}", class.name)))
            || text.contains(&format!("{}{CALL}", class.name));
        match () {
            () if self.entity(outline, class) => {
                "another entity: base.py when it is the family's base, a brand module of its own otherwise"
            }
            () if class.name.ends_with(WIRE) => "a wire: wires.py",
            () if Self::vendored(ancestry, outline, class).is_some() => "a vendored class: vendor.py",
            () if written.iter().any(|base| PROTOCOL.contains(&base.as_str())) => "a port: ports.py",
            () if written.iter().any(|base| DATA.iter().any(|data| base.ends_with(data)))
                || Self::third(ancestry, outline, class).is_some() =>
            {
                "a model: models.py"
            }
            () if handed => "the handle the entity hands out: handle.py",
            () => "a model: models.py",
        }
    }

    fn single(&self, root: &Path, dir: &Path, entries: &BTreeSet<String>, ancestry: &Ancestry) -> Vec<Verdict> {
        let name = dir.file_name().and_then(|name| name.to_str()).unwrap_or_default();
        entries
            .iter()
            .filter(|entry| entry.ends_with(PYTHON) && *entry != INIT && self.declared(entry).is_none())
            .flat_map(|entry| {
                let path = dir.join(entry);
                let text = fs::read_to_string(root.join(&path)).unwrap_or_default();
                let outline = Self::outline(root, &path);
                let top = Self::top(&outline);
                let stem = entry.trim_end_matches(PYTHON);
                let brand = |class: &&&Arc<Class>| {
                    self.entity(&outline, class) && self.brand(name, stem, std::slice::from_ref(&class.name))
                };
                // ### The class that stays: the one the brand names, else the last entity, which the others precede.
                let kept = top
                    .iter()
                    .find(brand)
                    .or_else(|| top.iter().rev().find(|class| self.entity(&outline, class)))
                    .copied();
                kept.map(|kept| {
                    top.iter()
                        .filter(|class| !Arc::ptr_eq(class, kept))
                        .map(|class| {
                            let route = self.route(ancestry, &outline, &text, kept, class);
                            let detail = format!("{} beside {}: it reads as {route}", class.name, kept.name);
                            (path.clone(), class.span.clone(), detail)
                        })
                        .collect::<Vec<_>>()
                })
                .unwrap_or_default()
            })
            .collect()
    }

    /// The dotted names a set of modules imports: each module named, and each name a `from` import takes from one.
    fn imported(root: &Path, files: &[PathBuf]) -> BTreeSet<String> {
        files
            .iter()
            .flat_map(|file| {
                let outline = Self::outline(root, file);
                outline
                    .statements
                    .iter()
                    .filter(|import| !import.module.starts_with(DOT))
                    .flat_map(|import| {
                        std::iter::once(import.module.clone())
                            .chain(import.names.iter().map(|name| format!("{}{DOT}{name}", import.module)))
                    })
                    .collect::<Vec<_>>()
            })
            .collect()
    }

    fn reads(imports: &BTreeSet<String>, targets: &BTreeSet<String>) -> bool {
        imports.iter().any(|name| {
            targets.iter().any(|target| {
                name == target
                    || name
                        .strip_prefix(target.as_str())
                        .is_some_and(|rest| rest.starts_with(DOT))
            })
        })
    }

    /// The units of a folder that may read a companion, each with the dotted names it imports: for a provider's kind a
    /// brand's file or package; for a family (`logic/agents/`) any module or folder holding an entity of the folder.
    fn readers(
        &self,
        root: &Path,
        dir: &Path,
        entries: &BTreeSet<String>,
        family: bool,
    ) -> Vec<(String, BTreeSet<String>)> {
        let name = dir.file_name().and_then(|name| name.to_str()).unwrap_or_default();
        let module = self.module();
        let unit = |entry: &String| {
            let path = dir.join(entry.trim_end_matches(SLASH));
            Unit {
                name: Self::stem(entry).unwrap_or(entry).to_owned(),
                files: Self::modules(root, &path),
            }
        };
        entries
            .iter()
            .filter(|entry| self.declared(entry).is_none())
            .filter(|entry| entry.ends_with(SLASH) || entry.ends_with(PYTHON))
            .filter(|entry| **entry != INIT)
            .filter(|entry| match (family, entry.strip_suffix(SLASH)) {
                (true, _) => self.holds(root, &dir.join(entry.trim_end_matches(SLASH))).is_some(),
                (false, Some(folder)) => root.join(dir).join(folder).join(&module).is_file(),
                (false, None) => entry.strip_suffix(PYTHON).is_some_and(|stem| {
                    let classes: Vec<String> = Self::top(&Self::outline(root, &dir.join(entry)))
                        .iter()
                        .map(|class| class.name.clone())
                        .collect();
                    self.brand(name, stem, &classes)
                }),
            })
            .map(unit)
            .map(|brand| (brand.name, Self::imported(root, &brand.files)))
            .collect()
    }

    /// Each declared companion of a folder with the units that read it, directly or through another companion of the
    /// folder: the family's base reads its ports for every unit.
    fn readings(
        &self,
        root: &Path,
        dir: &Path,
        entries: &BTreeSet<String>,
        ancestry: &Ancestry,
        family: bool,
    ) -> Vec<(String, Vec<String>)> {
        let units = self.readers(root, dir, entries, family);
        let unit = |entry: &String| {
            let path = dir.join(entry.trim_end_matches(SLASH));
            Unit {
                name: Self::stem(entry).unwrap_or(entry).to_owned(),
                files: Self::modules(root, &path),
            }
        };
        let companions: Vec<(String, BTreeSet<String>, BTreeSet<String>)> = entries
            .iter()
            .filter(|entry| self.declared(entry).is_some())
            .map(|entry| {
                let dotted = ancestry
                    .named(&dir.join(entry.trim_end_matches(SLASH)))
                    .into_iter()
                    .collect();
                let own = unit(entry);
                (entry.clone(), dotted, Self::imported(root, &own.files))
            })
            .collect();
        companions
            .iter()
            .map(|(entry, dotted, _)| {
                let mut targets = dotted.clone();
                // ### Through another companion of the folder: the family's base reads its ports for every unit.
                while let Some(more) = companions
                    .iter()
                    .filter(|(_, other, _)| !other.is_subset(&targets))
                    .find(|(_, _, imports)| Self::reads(imports, &targets))
                {
                    targets.extend(more.1.iter().cloned());
                }
                let readers: Vec<String> = units
                    .iter()
                    .filter(|(_, imports)| Self::reads(imports, &targets))
                    .map(|(name, _)| name.clone())
                    .collect();
                (entry.clone(), readers)
            })
            .collect()
    }

    fn shared(&self, root: &Path, dir: &Path, entries: &BTreeSet<String>, ancestry: &Ancestry) -> Vec<Verdict> {
        self.readings(root, dir, entries, ancestry, false)
            .into_iter()
            .filter_map(|(entry, readers)| {
                let detail = match readers.as_slice() {
                    [] => format!("{entry} is read by no brand"),
                    [one] => format!("{entry} is read by {one} alone"),
                    _ => return None,
                };
                Some((dir.join(entry.trim_end_matches(SLASH)), Sink::origin(), detail))
            })
            .collect()
    }

    /// A family of entities in a folder: a companion no entity reads is nobody's, one that a single entity reads is that
    /// entity's and moves into its package, and one that several read is the family's, so it is `base.py`, one of the
    /// stems `allowed`, or one the kinds reaching the folder declare `shared`. A folder of one entity is that entity's
    /// package: its companions are judged by no one.
    fn family(
        &self,
        root: &Path,
        dir: &Path,
        entries: &BTreeSet<String>,
        ancestry: &Ancestry,
        allowed: &[String],
    ) -> Vec<Verdict> {
        let several = self.readers(root, dir, entries, true).len() > 1;
        self.readings(root, dir, entries, ancestry, true)
            .into_iter()
            .filter(|_| several)
            .filter_map(|(entry, readers)| {
                let stem = Self::stem(&entry).unwrap_or(&entry);
                // ### The family's own modules (a base, a need ports) belong to the folder, whoever reads them.
                if allowed.iter().chain(&self.shared).any(|kept| kept == stem) {
                    return None;
                }
                let detail = match readers.as_slice() {
                    [] => format!("{entry} is read by no entity of this folder: it is nobody's"),
                    [one] => format!("{entry} is read by {one} alone: it belongs in {one}'s package"),
                    _ => format!(
                        "{entry} is read by {} entities: a companion shared by a family is its base.py",
                        readers.len()
                    ),
                };
                Some((dir.join(entry.trim_end_matches(SLASH)), Sink::origin(), detail))
            })
            .collect()
    }

    /// The findings of the judge in a directory; none in one that holds no entity, or is a companion's folder.
    pub(crate) fn judge(
        &self,
        root: &Path,
        dir: &Path,
        entries: &BTreeSet<String>,
        ancestry: &Ancestry,
    ) -> Vec<Verdict> {
        if self.holds(root, dir).is_none() {
            return Vec::new();
        }
        match &self.judge {
            Judge::Free => self.free(root, dir, entries),
            Judge::Lone => self.lone(root, dir, entries),
            Judge::Single => self.single(root, dir, entries, ancestry),
            Judge::Flat => Vec::new(),
            Judge::Shared => self.shared(root, dir, entries, ancestry),
            Judge::Family { allowed } => self.family(root, dir, entries, ancestry, allowed),
            Judge::Entity { allowed } => self.entities(root, dir, entries, allowed),
            Judge::Vendor { home, data } => {
                let but: Vec<String> = std::iter::once(home.clone()).chain(data.iter().cloned()).collect();
                self.vendor(root, dir, entries, ancestry, &but)
            }
        }
    }
}
