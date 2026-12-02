use std::collections::{BTreeMap, BTreeSet};
use std::ffi::OsStr;
use std::ops::Range;
use std::path::{Path, PathBuf};
use std::sync::OnceLock;

use ast_grep_language::{LanguageExt, SupportLang};
use law_model::{Edit, Finding, Fix, Profile, RuleId, Safety};
use rayon::prelude::*;

use crate::ancestry::Ancestry;
use crate::brand::{Brand, Found as Branded};
use crate::digraph::Graph;
use crate::literal::Literal;
use crate::mention::Others;
use crate::source::Syntax;

pub(crate) const IMPORT: &str = "import_statement";
pub(crate) const FROM: &str = "import_from_statement";
pub(crate) const ALIASED: &str = "aliased_import";
pub(crate) const RELATIVE: &str = "relative_import";
pub(crate) const ATTRIBUTE: &str = "attribute";
pub(crate) const IDENTIFIER: &str = "identifier";
pub(crate) const STRING: &str = "string";
pub(crate) const TYPE: &str = "type";
pub(crate) const NAME: &str = "name";
pub(crate) const ALIAS: &str = "alias";
pub(crate) const MODULE: &str = "module_name";
pub(crate) const OBJECT: &str = "object";
pub(crate) const DOT: char = '.';
const QUOTES: [char; 2] = ['"', '\''];
const TRIPLE: [&str; 2] = ["\"\"\"", "'''"];
const PREFIXES: &str = "rRuU";
const CRLF: &str = "\r\n";
const LF: &str = "\n";
const JOINT: &str = "; ";
/// What the line starts with that says a moved module is also named in a file that is not Python.
pub const ALSO: &str = ": also named in ";
const PYTHON: &str = "py";
const PACKAGE: &str = "__init__";
const ENUMS: &str = "enums.py";
const UNDERSCORE: char = '_';
const SLASH: char = '/';
const TESTS: &str = "tests";
const TEST: &str = "test_";
const CONFTEST: &str = "conftest.py";
const FILE: &str = "__file__";
const TACH: &str = "tach.toml";
const PATH_KEY: &str = "path";
const ASSIGN: char = '=';
const QUOTE: char = '"';

/// Why a module cannot be moved with every import of it rewritten exactly: the house writes no relative import, and
/// the engine does not guess what one meant.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub(crate) enum Refusal {
    /// A relative import of the module.
    #[error("{}:{line}: a relative import of the module cannot be rewritten", path.display())]
    Relative { path: PathBuf, line: usize },
    /// A relative import inside the module, which means something else one folder deeper.
    #[error("{}:{line}: a relative import in the module changes meaning where it moves", path.display())]
    Within { path: PathBuf, line: usize },
    /// A move that puts a module where a folder of the same name would hide what is under it: `a.py` beside `a/`.
    #[error("{}: a module of the name hides the folder the move makes", path.display())]
    Shadowed { path: PathBuf },
    /// Two moves of one fix that rewrite the same import.
    #[error("{}: the moves rewrite one import twice", path.display())]
    Tangled { path: PathBuf },
    /// A module of the graph that could not be read.
    #[error("{}: unreadable", path.display())]
    Unread { path: PathBuf },
    /// A module no source root names, or whose new place no root names.
    #[error("{}: no dotted name under a source root, before or after the move", path.display())]
    Unnamed { path: PathBuf },
    /// A split with nothing to split: a move alone fixes nothing, so it is never offered.
    #[error("{}: no companion to move to `models.py`: a move alone fixes nothing", path.display())]
    Barren { path: PathBuf },
    /// A module that is nothing but companions: no entity would stay.
    #[error("{}: nothing but companions: no class ends in the suffix of the kind, so no entity would stay: rename the entity first", path.display())]
    Hollow { path: PathBuf },
    /// A module of the split's package that already exists, where the split would write.
    #[error("{}: already there, where the split writes", path.display())]
    Crowded { path: PathBuf },
    /// A top-level statement a split cannot place: neither an import, a class, a function, a constant nor a docstring.
    #[error("{}:{line}: a top-level statement that is not an import, class, function, constant or docstring cannot be placed", path.display())]
    Placeless { path: PathBuf, line: usize },
    /// A star import, which serves names nobody can tell apart.
    #[error("{}:{line}: a star import cannot be routed by name", path.display())]
    Starred { path: PathBuf, line: usize },
    /// A companion that reads a name of the module that goes nowhere with it.
    #[error("{}:{line}: a companion reads `{name}`, a name of the module that is neither an import nor a companion", path.display())]
    Leaning { path: PathBuf, line: usize, name: String },
    /// A class whose new name is already in use in the module of the class or in one that imports it.
    #[error("{}:{line}: `{name}` is already in use, where the rename would write it", path.display())]
    Taken { path: PathBuf, line: usize, name: String },
    /// A name both modules of a fold bind.
    #[error("{}: `{name}` is bound by both modules, a fold would merge two things of one name", path.display())]
    Colliding { path: PathBuf, name: String },
    /// A fold that makes an import cycle the project does not have.
    #[error("{}: the fold makes an import cycle: a module the merged one imports imports it back", path.display())]
    Looping { path: PathBuf },
    /// A use of the module the split cannot route: a name it does not define, or the module taken whole.
    #[error("{}:{line}: `{name}` is no name the split can route", path.display())]
    Unrouted { path: PathBuf, line: usize, name: String },
}

/// What reads a file of the project, by its path from the root.
pub(crate) type Reader<'a> = &'a (dyn Fn(&Path) -> Option<String> + Sync);

/// What rewrites the project for a module moved: the import graph, the resolver that built it, what reads a file, the
/// Python files the run saw — every one, whether or not it imports anything of the module, for a string may name it
/// alone — and, where the project is on disk, its root, under which the non-Python files that mention the module are
/// read. The strings and the others are read once, at the first move asked.
pub(crate) struct Relocation<'a> {
    pub(crate) graph: &'a Graph,
    pub(crate) ancestry: &'a Ancestry,
    pub(crate) read: Reader<'a>,
    files: &'a [PathBuf],
    root: Option<&'a Path>,
    literals: OnceLock<Vec<Literal>>,
    paths: OnceLock<Vec<Literal>>,
    others: OnceLock<Others>,
}

/// One module moving.
pub(crate) struct Moving<'a> {
    pub(crate) by: &'a Relocation<'a>,
    pub(crate) from: &'a Path,
    pub(crate) to: &'a Path,
}

/// What is found writing about the module in one file: edits, and the dotted names a plain `import` binds there,
/// which attribute chains and string annotations spell the module by.
#[derive(Default)]
struct Found {
    edits: Vec<(Range<usize>, String)>,
    chains: Vec<(String, String)>,
}

/// An item of a `from` import that names the module: the item, the dotted name it gives, the name it binds.
pub(crate) type Named<'a> = (Syntax<'a>, String, String);

/// Where the modules a rule flags are moved to.
pub(crate) enum Way {
    /// A module over its measure is split into a package: its entity to `<dir>/<name>/<kind>.py`, `<kind>` the kind
    /// of the profile whose home it sits in, its companions to `<dir>/<name>/models.py`. Never a move alone.
    Package(Vec<Profile>),
    /// A module whose name holds underscores goes into the folders they stand for: `a_b.py` to `a/b.py`.
    Split,
    /// Every module under a folder goes under a sibling folder of that name: `<dir>/<name>/` to
    /// `<dir>/<under>/<name>/`.
    Nest(String),
    /// The module goes to a module of that name beside it: `<dir>/<name>.py` to `<dir>/<stem>.py`.
    Rename(String),
    /// An `enums.py` is folded into the `models.py` beside it.
    Fold,
    /// A module beside the brands of a folder goes into the one brand that reads it: `<dir>/<brand>.py` becomes
    /// `<dir>/<brand>/<kind>.py`, `<kind>` the suffix of a brand's class in lowercase, and the module goes beside it.
    Adopt(String),
    /// The class a finding is at takes its name with this suffix added, in its module and in every module that
    /// imports it; no module moves.
    Suffix(String),
}

/// The modules a finding's fix moves or splits, and the edits of the fix, or why it cannot be made.
pub(crate) type Planned = (Vec<PathBuf>, Result<Vec<Edit>, Refusal>);

/// A rule whose fix moves modules, where to, and the safety of the fix.
pub(crate) struct Relocating {
    pub(crate) rule: RuleId,
    pub(crate) safety: Safety,
    pub(crate) way: Way,
}

/// The rules that move modules.
pub(crate) struct Relocator {
    rules: Vec<Relocating>,
}

/// A finding whose fix was not made: which, where, and why.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct Refused {
    pub(crate) rule: RuleId,
    pub(crate) safety: Safety,
    pub(crate) path: PathBuf,
    pub(crate) why: Refusal,
}

impl Relocating {
    /// Where the entity of a module in a home goes: `<dir>/<name>/<kind>.py`, and the suffix of its kind's classes;
    /// none when it is already a `<kind>.py` or a package's `__init__`.
    fn package<'p>(profiles: &'p [Profile], path: &Path) -> Option<(PathBuf, &'p str)> {
        let profile = profiles.iter().find(|profile| profile.houses(path))?;
        let kind = profile.kind.as_str();
        let stem = path.file_stem()?.to_str()?;
        (stem != kind && stem != PACKAGE).then(|| {
            (
                path.with_extension("").join(kind).with_extension(PYTHON),
                profile.suffix.as_deref().unwrap_or_default(),
            )
        })
    }

    /// Where a module whose name holds underscores goes, each word a folder but the last; none when a word is empty
    /// (`_private`, `a__b`) or the entry is no module.
    pub(crate) fn split(path: &Path) -> Option<PathBuf> {
        let stem = path.file_stem()?.to_str()?;
        let words: Vec<&str> = stem.split(UNDERSCORE).collect();
        let (last, folders) = words.split_last()?;
        (path.extension().is_some_and(|extension| extension == PYTHON)
            && !folders.is_empty()
            && words.iter().all(|word| !word.is_empty()))
        .then(|| {
            path.parent()
                .unwrap_or_else(|| Path::new(""))
                .join(folders.iter().collect::<PathBuf>())
                .join(last)
                .with_extension(PYTHON)
        })
    }

    /// Where the folder at `dir` goes under `under`.
    fn home(dir: &Path, under: &str) -> PathBuf {
        let parent = dir.parent().unwrap_or_else(|| Path::new(""));
        parent.join(under).join(dir.file_name().unwrap_or_default())
    }

    /// Every module of the folder at `dir` and where it goes under `under`.
    fn nest(dir: &Path, under: &str, files: &[PathBuf]) -> Vec<(PathBuf, PathBuf)> {
        let home = Self::home(dir, under);
        files
            .iter()
            .filter(|file| file.extension().is_some_and(|extension| extension == PYTHON))
            .filter_map(|file| file.strip_prefix(dir).ok().map(|inside| (file, inside)))
            .map(|(file, inside)| (file.clone(), home.join(inside)))
            .collect()
    }

    /// The modules a finding at `path` moves, and where each goes; none when the entry cannot be moved, or the rule
    /// does not move but splits.
    fn moves(&self, path: &Path, files: &[PathBuf]) -> Vec<(PathBuf, PathBuf)> {
        let one = |to: Option<PathBuf>| to.map(|to| (path.to_owned(), to)).into_iter().collect();
        match &self.way {
            Way::Package(_) | Way::Fold | Way::Adopt(_) | Way::Suffix(_) => Vec::new(),
            Way::Split => one(Self::split(path)),
            Way::Nest(under) => Self::nest(path, under, files),
            Way::Rename(stem) => one(Some(path.with_file_name(stem).with_extension(PYTHON))),
        }
    }

    /// The edits of the finding of a rule that moves, splits or renames, and the modules whose other mentions go with them;
    /// none when the entry cannot be.
    fn planned(&self, relocation: &Relocation<'_>, finding: &Finding) -> Option<Planned> {
        let path = finding.path.as_path();
        if let Way::Suffix(suffix) = &self.way {
            return relocation.rename(finding, suffix);
        }
        if let Way::Package(profiles) = &self.way {
            return Self::package(profiles, path)
                .map(|(to, suffix)| (vec![path.to_owned()], relocation.split(path, &to, suffix)));
        }
        if let Way::Adopt(suffix) = &self.way {
            return relocation.adopt(path, suffix);
        }
        if matches!(self.way, Way::Fold) {
            return path
                .file_name()
                .is_some_and(|name| name == ENUMS)
                .then(|| (vec![path.to_owned()], relocation.fold(path)));
        }
        let moves = self.moves(path, relocation.files);
        let folder = match &self.way {
            Way::Nest(under) => relocation.tach(path, &Self::home(path, under)),
            _ => Vec::new(),
        };
        (!moves.is_empty()).then(|| {
            (
                moves.iter().map(|(from, _)| from.clone()).collect(),
                relocation
                    .moves(&moves)
                    .and_then(|edits| Relocation::pooled(edits.into_iter().chain(folder).collect())),
            )
        })
    }
}

impl Relocator {
    /// The relocator over the rules that move.
    pub(crate) fn new(rules: Vec<Relocating>) -> Self {
        Self { rules }
    }

    /// Whether no rule moves.
    pub(crate) fn is_empty(&self) -> bool {
        self.rules.is_empty()
    }

    /// Whether any of the findings is one a rule that moves modules found.
    pub(crate) fn wants(&self, findings: &[Finding]) -> bool {
        findings
            .iter()
            .any(|finding| self.rules.iter().any(|rule| rule.rule == finding.rule))
    }

    /// The fix of every finding of a rule that moves, where its module can be moved; those that cannot, refused.
    pub(crate) fn attach(&self, relocation: &Relocation<'_>, findings: &mut [Finding]) -> Vec<Refused> {
        findings
            .iter_mut()
            .filter_map(|finding| {
                let rule = self.rules.iter().find(|rule| rule.rule == finding.rule)?;
                let (froms, planned) = rule.planned(relocation, finding)?;
                match planned {
                    Ok(edits) => {
                        let to = |from: &PathBuf| {
                            edits.iter().find_map(|edit| match edit {
                                Edit::Move { from: moved, to } if moved == from => Some(to.clone()),
                                _ => None,
                            })
                        };
                        finding.message.extend(
                            froms
                                .iter()
                                .flat_map(|from| relocation.mentions(from, to(from).as_deref()))
                                .flat_map(|mention| [LF, ALSO].into_iter().map(str::to_owned).chain([mention])),
                        );
                        finding.fix = Some(Fix {
                            safety: rule.safety,
                            edits,
                        });
                        None
                    }
                    // ### A split with nothing to split is no fault: the finding stays, with no fix.
                    Err(Refusal::Barren { .. }) => None,
                    Err(why) => Some(Refused {
                        rule: rule.rule.clone(),
                        safety: rule.safety,
                        path: finding.path.clone(),
                        why,
                    }),
                }
            })
            .collect()
    }
}

impl<'a> Relocation<'a> {
    /// The relocation over a graph, its resolver, a reader and the Python files the run saw; `root` is where the
    /// project lies on disk, none for one in memory.
    pub(crate) fn new(
        graph: &'a Graph,
        ancestry: &'a Ancestry,
        read: Reader<'a>,
        files: &'a [PathBuf],
        root: Option<&'a Path>,
    ) -> Self {
        Self {
            graph,
            ancestry,
            read,
            files,
            root,
            literals: OnceLock::new(),
            paths: OnceLock::new(),
            others: OnceLock::new(),
        }
    }

    /// The brands of a directory: each module of it that is a brand's file, and each folder of it that holds the
    /// kind's module.
    fn brands(&self, dir: &Path, suffix: &str) -> Vec<Branded> {
        let kind = Brand::module(suffix);
        let name = dir.file_name().and_then(|name| name.to_str()).unwrap_or_default();
        self.files
            .iter()
            .filter_map(|file| {
                let stem = file.file_stem()?.to_str()?;
                let own = file.parent() == Some(dir)
                    && file.extension().is_some_and(|extension| extension == PYTHON)
                    && Brand::file(
                        name,
                        stem,
                        &Brand::classes(file, &(self.read)(file).unwrap_or_default()),
                        suffix,
                    );
                let packaged = file.parent().and_then(Path::parent) == Some(dir)
                    && file.file_name().is_some_and(|file| *file == *kind);
                match (own, packaged) {
                    (true, _) => Some(Branded {
                        folder: dir.join(stem),
                        file: Some(file.clone()),
                    }),
                    (_, true) => Some(Branded {
                        folder: file.parent()?.to_owned(),
                        file: None,
                    }),
                    _ => None,
                }
            })
            .collect()
    }

    /// The edits that put the module at `path` into the one brand of its directory that reads it, with that brand's
    /// file made its package's entity module; none when it is no module, read by no brand or by several, or the
    /// brand's package already holds a module of its name.
    pub(crate) fn adopt(&self, path: &Path, suffix: &str) -> Option<Planned> {
        let (dir, name) = (path.parent()?, path.file_name()?);
        let module = self.graph.at(path)?;
        let brands = self.brands(dir, suffix);
        let nodes = self.graph.nodes();
        let importers = self.graph.importers(module);
        let readers: Vec<&Branded> = brands
            .iter()
            .filter(|brand| importers.iter().any(|importer| brand.owns(&nodes[*importer].path)))
            .collect();
        let [brand] = readers.as_slice() else {
            return None;
        };
        let to = brand.folder.join(name);
        let entity = brand
            .file
            .as_ref()
            .map(|file| (file.clone(), brand.folder.join(Brand::module(suffix))));
        (path.extension().is_some_and(|extension| extension == PYTHON) && (self.read)(&to).is_none()).then(|| {
            let moves: Vec<(PathBuf, PathBuf)> = std::iter::once((path.to_owned(), to)).chain(entity).collect();
            let froms = moves.iter().map(|(from, _)| from.clone()).collect();
            // ### The brand moves with its module, so the folder it makes shadows nothing: `moves` would refuse it.
            let edits = moves
                .iter()
                .map(|(from, to)| self.edits(from, to))
                .collect::<Result<Vec<_>, _>>()
                .and_then(|edits| Self::pooled(edits.into_iter().flatten().collect()));
            (froms, edits)
        })
    }

    pub(crate) fn literals(&self) -> &[Literal] {
        self.literals.get_or_init(|| {
            self.files
                .par_iter()
                .filter_map(|path| (self.read)(path).map(|text| Literal::all(path, &text)))
                .flatten()
                .collect()
        })
    }

    /// The literals of the project's Python files that are a module's slashed path.
    pub(crate) fn paths(&self) -> &[Literal] {
        self.paths.get_or_init(|| {
            self.files
                .par_iter()
                .filter_map(|path| (self.read)(path).map(|text| Literal::paths(path, &text)))
                .flatten()
                .collect()
        })
    }

    fn at(&self, literal: &Literal) -> String {
        let text = (self.read)(&literal.path).unwrap_or_default();
        let line = Moving::line(&text, literal.bytes.start.min(text.len()));
        format!("{}:{line}", literal.path.display())
    }

    /// Whether a file is a test's: under a `tests` folder, or named `test_*.py` or `conftest.py`.
    fn testing(path: &Path) -> bool {
        path.iter().any(|part| part == TESTS)
            || path
                .file_name()
                .and_then(|name| name.to_str())
                .is_some_and(|name| name.starts_with(TEST) || name == CONFTEST)
    }

    /// What Python names the module by a part only, never rewritten: a slashed path that ends the module's but is no
    /// spelling of it from a root, and, in a test file, a dotted name that a shorter tail of the module's begins (two
    /// segments or more) — a patch target joined at run time.
    fn partials(&self, from: &Path) -> Vec<String> {
        let spellings = self.ancestry.spellings(from);
        let written = from.to_string_lossy();
        let slashed = self.paths().iter().filter(|literal| {
            self.ancestry.repathed(&literal.value, from, from).is_none()
                && written
                    .strip_suffix(literal.value.as_str())
                    .is_some_and(|head| head.ends_with(SLASH))
        });
        let tails: Vec<String> = spellings
            .iter()
            .flat_map(|name| {
                let parts: Vec<&str> = name.split(DOT).collect();
                (1..parts.len().saturating_sub(1))
                    .map(move |start| parts[start..].join(&DOT.to_string()))
                    .collect::<Vec<_>>()
            })
            .filter(|tail| !spellings.contains(tail))
            .collect();
        let dotted = self.literals().iter().filter(|literal| {
            Self::testing(&literal.path)
                && tails.iter().any(|tail| {
                    literal
                        .value
                        .strip_prefix(tail.as_str())
                        .is_some_and(|rest| rest.is_empty() || rest.starts_with(DOT))
                })
                && !spellings.iter().any(|name| literal.value.starts_with(name.as_str()))
        });
        slashed.chain(dotted).map(|literal| self.at(literal)).collect()
    }

    /// The line of the module that reads its own path (`Path(__file__)`, `__file__`), when the move changes its depth:
    /// every `parents[n]` it climbs by then lands elsewhere.
    fn climbing(&self, from: &Path, to: Option<&Path>) -> Option<String> {
        let deeper = to.is_none_or(|to| to.components().count() != from.components().count());
        let text = (self.read)(from)?;
        let at = text.find(FILE).filter(|_| deeper)?;
        Some(format!("{}:{}", from.display(), Moving::line(&text, at)))
    }

    /// The first line of each non-Python file of the project that names the module at `from`, by a dotted name or by
    /// its path; each Python string that names it by a part only; and the module's own line that reads its path when
    /// the move to `to` changes its depth: `path:line`.
    pub(crate) fn mentions(&self, from: &Path, to: Option<&Path>) -> Vec<String> {
        self.root
            .map(|root| self.others.get_or_init(|| Others::new(root)))
            .map_or_else(Vec::new, |others| others.mentions(&self.ancestry.spellings(from), from))
            .into_iter()
            .chain(self.partials(from))
            .chain(self.climbing(from, to))
            .collect()
    }

    /// The folders a move makes that a module of the same name beside them would hide.
    pub(crate) fn shadows(&self, from: &Path, to: &Path) -> Result<(), Refusal> {
        let floor = from.parent().map_or(0, |parent| parent.components().count());
        let shadow = to
            .parent()
            .into_iter()
            .flat_map(Path::ancestors)
            .take_while(|dir| dir.components().count() > floor)
            .map(|dir| dir.with_extension(PYTHON))
            .find(|module| module != from && (self.read)(module).is_some());
        shadow.map_or(Ok(()), |path| Err(Refusal::Shadowed { path }))
    }

    /// The edits of several moves at once: each module's, the replacements pooled and ordered, the moves after them;
    /// none when two moves rewrite the same bytes of a file differently.
    pub(crate) fn moves(&self, moves: &[(PathBuf, PathBuf)]) -> Result<Vec<Edit>, Refusal> {
        let mut all = Vec::new();
        for (from, to) in moves {
            self.shadows(from, to)?;
            all.extend(self.edits(from, to)?);
        }
        Self::pooled(all)
    }

    /// The edits of a fix pooled: the replacements of each file ordered and made once, the other edits after them;
    /// none when two replacements of a file overlap.
    pub(crate) fn pooled(all: Vec<Edit>) -> Result<Vec<Edit>, Refusal> {
        let mut replaced: BTreeMap<PathBuf, Vec<(Range<usize>, String)>> = BTreeMap::new();
        let mut renames = Vec::new();
        for edit in all {
            match edit {
                Edit::Replace { path, bytes, text } => replaced.entry(path).or_default().push((bytes, text)),
                other => renames.push(other),
            }
        }
        let mut edits = Vec::new();
        for (path, mut ones) in replaced {
            ones.sort_by_key(|(bytes, _)| (bytes.start, bytes.end));
            ones.dedup();
            if ones.windows(2).any(|pair| pair[1].0.start < pair[0].0.end) {
                return Err(Refusal::Tangled { path });
            }
            edits.extend(ones.into_iter().map(|(bytes, text)| Edit::Replace {
                path: path.clone(),
                bytes,
                text,
            }));
        }
        edits.extend(renames);
        Ok(edits)
    }

    /// The tests that mirror the module at `from`, under each tier of `tests/`, and where each goes with the module at
    /// `to`: `tests/<tier>/<folders>/test_<name>.py`; one whose place is taken stays.
    fn mirrored(&self, from: &Path, to: &Path) -> Vec<(PathBuf, PathBuf)> {
        let shape = |path: &Path| -> Option<(PathBuf, String)> {
            let name = self.ancestry.named(path)?;
            let (dir, stem) = name.rsplit_once(DOT).unwrap_or(("", name.as_str()));
            (!Self::testing(path) && stem != PACKAGE)
                .then(|| (dir.split(DOT).collect(), format!("{TEST}{stem}.{PYTHON}")))
        };
        let (Some((old, was)), Some((new, now))) = (shape(from), shape(to)) else {
            return Vec::new();
        };
        let tiers: BTreeSet<&OsStr> = self
            .files
            .iter()
            .filter(|file| file.components().count() > 2)
            .filter_map(|file| {
                let mut parts = file.iter();
                (parts.next()? == TESTS).then(|| parts.next()).flatten()
            })
            .collect();
        tiers
            .into_iter()
            .map(|tier| {
                let at = |dir: &Path, file: &str| Path::new(TESTS).join(tier).join(dir).join(file);
                (at(&old, &was), at(&new, &now))
            })
            .filter(|(before, after)| before != after && self.files.contains(before) && !self.files.contains(after))
            .collect()
    }

    /// The replacements that spell, in `tach.toml`, the module at `to` where a `path = "..."` names the one at `from`
    /// whole, by any of its dotted names; the module's package, when both are folders.
    pub(crate) fn tach(&self, from: &Path, to: &Path) -> Vec<Edit> {
        let text = (self.read)(Path::new(TACH)).unwrap_or_default();
        self.ancestry
            .spellings(from)
            .into_iter()
            .filter_map(|name| self.ancestry.respelled(&name, from, to).map(|new| (name, new)))
            .flat_map(|(name, new)| {
                let quoted = format!("{QUOTE}{name}{QUOTE}");
                text.match_indices(&quoted)
                    .filter(|(at, _)| {
                        text[..*at]
                            .trim_end()
                            .strip_suffix(ASSIGN)
                            .is_some_and(|key| key.trim_end().ends_with(PATH_KEY))
                    })
                    .map(|(at, _)| Edit::Replace {
                        path: PathBuf::from(TACH),
                        bytes: at + 1..at + 1 + name.len(),
                        text: new.clone(),
                    })
                    .collect::<Vec<_>>()
            })
            .collect()
    }

    /// The edits that move the module at `from` to `to` and rewrite, exactly, every import of it in the project and
    /// every string that is its dotted name, its tests that mirror it moved with it and its `tach.toml` paths
    /// respelled: the replacements, file by file, then the moves.
    pub(crate) fn edits(&self, from: &Path, to: &Path) -> Result<Vec<Edit>, Refusal> {
        let module = self
            .graph
            .at(from)
            .ok_or_else(|| Refusal::Unnamed { path: from.to_owned() })?;
        let moving = Moving { by: self, from, to };
        moving.within()?;
        let nodes = self.graph.nodes();
        let mut found: BTreeMap<PathBuf, Vec<(Range<usize>, String)>> = BTreeMap::new();
        for importer in self.graph.importers(module) {
            let path = &nodes[importer].path;
            found
                .entry(path.clone())
                .or_default()
                .extend(moving.importer(path, nodes[importer].within())?);
        }
        for literal in self.literals() {
            if let Some(edit) = moving.literal(literal)? {
                found.entry(literal.path.clone()).or_default().push(edit);
            }
        }
        for literal in self.paths() {
            if let Some(path) = self.ancestry.repathed(&literal.value, from, to) {
                found
                    .entry(literal.path.clone())
                    .or_default()
                    .push((literal.bytes.clone(), path));
            }
        }
        let mut edits: Vec<Edit> = found
            .into_iter()
            .flat_map(|(path, mut replaced)| {
                replaced.sort_by_key(|(bytes, _)| (bytes.start, bytes.end));
                replaced.dedup();
                replaced.into_iter().map(move |(bytes, text)| Edit::Replace {
                    path: path.clone(),
                    bytes,
                    text,
                })
            })
            .collect();
        edits.extend(self.tach(from, to));
        edits.push(Edit::Move {
            from: from.to_owned(),
            to: to.to_owned(),
        });
        edits.extend(
            self.mirrored(from, to)
                .into_iter()
                .map(|(from, to)| Edit::Move { from, to }),
        );
        Ok(edits)
    }
}

impl Moving<'_> {
    pub(crate) fn text(&self, path: &Path) -> Result<String, Refusal> {
        (self.by.read)(path).ok_or_else(|| Refusal::Unread { path: path.to_owned() })
    }

    pub(crate) fn line(text: &str, at: usize) -> usize {
        text[..at].matches(LF).count() + 1
    }

    pub(crate) fn reaches(&self, module: &str) -> bool {
        self.by
            .ancestry
            .project(module, |path| self.by.graph.at(path).is_some())
            .is_some_and(|path| path == self.from)
    }

    fn rename(&self, written: &str) -> Result<String, Refusal> {
        self.by
            .ancestry
            .respelled(written, self.from, self.to)
            .ok_or_else(|| Refusal::Unnamed {
                path: self.from.to_owned(),
            })
    }

    pub(crate) fn origin(module: &Syntax<'_>) -> String {
        module.text().split_whitespace().collect()
    }

    pub(crate) fn items<'a>(node: &Syntax<'a>) -> Vec<(Syntax<'a>, Syntax<'a>, String)> {
        node.field_children(NAME)
            .filter_map(|item| {
                let (name, binding) = match &*item.kind() {
                    ALIASED => (item.field(NAME)?, item.field(ALIAS)?.text().into_owned()),
                    _ => (item.clone(), item.text().into_owned()),
                };
                Some((item.clone(), name, binding))
            })
            .collect()
    }

    /// The module's own relative imports, which would mean something else one folder deeper.
    pub(crate) fn within(&self) -> Result<(), Refusal> {
        let text = self.text(self.from)?;
        let tree = SupportLang::Python.ast_grep(&text);
        let relative = tree
            .root()
            .dfs()
            .filter(|node| node.kind() == FROM)
            .find(|node| node.field(MODULE).is_some_and(|module| module.kind() == RELATIVE));
        relative.map_or(Ok(()), |node| {
            Err(Refusal::Within {
                path: self.from.to_owned(),
                line: Self::line(&text, node.range().start),
            })
        })
    }

    fn plain(&self, node: &Syntax<'_>, found: &mut Found) -> Result<(), Refusal> {
        for (item, name, _) in Self::items(node) {
            let written: String = name.text().split_whitespace().collect();
            if self.reaches(&written) {
                let renamed = self.rename(&written)?;
                found.edits.push((name.range(), renamed.clone()));
                if item.kind() != ALIASED {
                    found.chains.push((written, renamed));
                }
            }
        }
        Ok(())
    }

    pub(crate) fn separator(text: &str, at: usize) -> String {
        let start = text[..at].rfind(LF).map_or(0, |line| line + 1);
        let prefix = &text[start..at];
        let eol = if text.contains(CRLF) { CRLF } else { LF };
        if prefix.trim().is_empty() {
            format!("{eol}{prefix}")
        } else {
            JOINT.to_owned()
        }
    }

    /// A `from` import that takes the module as a name: it takes it from the new package instead, `from a.b.m import
    /// kind as m`; the statement alone is replaced, one among others splits in two, each name moved leaving it and
    /// the new statement following it.
    fn split(
        &self,
        path: &Path,
        text: &str,
        node: &Syntax<'_>,
        moved: &[Named<'_>],
        found: &mut Found,
    ) -> Result<(), Refusal> {
        let news = moved
            .iter()
            .map(|(_, full, binding)| {
                let renamed = self.rename(full)?;
                let (parent, last) = renamed
                    .rsplit_once(DOT)
                    .ok_or_else(|| Refusal::Unnamed { path: path.to_owned() })?;
                Ok(if last == binding {
                    format!("from {parent} import {last}")
                } else {
                    format!("from {parent} import {last} as {binding}")
                })
            })
            .collect::<Result<Vec<String>, Refusal>>()?;
        Self::splice(text, node, moved, &news, &mut found.edits);
        Ok(())
    }

    /// The statements `news` standing for the items `moved` of a `from` import: the statement alone is replaced by
    /// them, one among others loses them and the new statements follow it.
    pub(crate) fn splice(
        text: &str,
        node: &Syntax<'_>,
        moved: &[Named<'_>],
        news: &[String],
        edits: &mut Vec<(Range<usize>, String)>,
    ) {
        let range = node.range();
        let separator = Self::separator(text, range.start);
        let ranges: Vec<Range<usize>> = Self::items(node).iter().map(|(item, ..)| item.range()).collect();
        if moved.len() == ranges.len() {
            edits.push((range, news.join(&separator)));
            return;
        }
        let gone = |at: usize| moved.iter().any(|(item, ..)| item.range() == ranges[at]);
        let last = (0..ranges.len()).rev().find(|&at| !gone(at)).unwrap_or_default();
        for at in (0..last).filter(|&at| gone(at)) {
            edits.push((ranges[at].start..ranges[at + 1].start, String::new()));
        }
        if let Some(end) = ranges.last().filter(|_| last + 1 < ranges.len()) {
            edits.push((ranges[last].end..end.end, String::new()));
        }
        edits.push((range.end..range.end, format!("{separator}{}", news.join(&separator))));
    }

    fn from(&self, path: &Path, text: &str, within: &str, node: &Syntax<'_>, found: &mut Found) -> Result<(), Refusal> {
        let Some(module) = node.field(MODULE) else {
            return Ok(());
        };
        let Some(base) = Ancestry::anchored(within, &Self::origin(&module)) else {
            return Ok(());
        };
        let moved: Vec<Named<'_>> = Self::items(node)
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
            .filter(|(_, full, _)| self.reaches(full))
            .collect();
        let whole = self.reaches(&base);
        if module.kind() == RELATIVE && (whole || !moved.is_empty()) {
            return Err(Refusal::Relative {
                path: path.to_owned(),
                line: Self::line(text, node.range().start),
            });
        }
        match (whole, moved.is_empty()) {
            (true, _) => {
                found.edits.push((module.range(), self.rename(&base)?));
                Ok(())
            }
            (false, true) => Ok(()),
            (false, false) => self.split(path, text, node, &moved, found),
        }
    }

    pub(crate) fn spelled(node: &Syntax<'_>) -> Option<String> {
        match &*node.kind() {
            IDENTIFIER => Some(node.text().into_owned()),
            ATTRIBUTE => {
                let object = Self::spelled(&node.field(OBJECT)?)?;
                Some(format!("{object}{DOT}{}", node.field(ATTRIBUTE)?.text()))
            }
            _ => None,
        }
    }

    fn chained(node: &Syntax<'_>, chains: &[(String, String)], found: &mut Found) {
        let whole = Self::spelled(node);
        let object = node.field(OBJECT).filter(|object| object.kind() == IDENTIFIER);
        found.edits.extend(chains.iter().filter_map(|(written, renamed)| {
            let bytes = match (&whole, &object) {
                (Some(name), _) if name == written => Some(node.range()),
                (_, Some(object)) if !written.contains(DOT) && object.text() == written.as_str() => {
                    Some(object.range())
                }
                _ => None,
            };
            bytes.map(|bytes| (bytes, renamed.clone()))
        }));
    }

    /// What a string literal says between its quotes, and the byte of the file it starts at; none for a string with a
    /// prefix other than `r` or `u`.
    pub(crate) fn contents(node: &Syntax<'_>) -> Option<(usize, String)> {
        let text = node.text();
        let open = text.find(QUOTES)?;
        if !text[..open].chars().all(|letter| PREFIXES.contains(letter)) {
            return None;
        }
        let width = if TRIPLE.iter().any(|triple| text[open..].starts_with(triple)) {
            3
        } else {
            1
        };
        let start = open + width;
        let inside = text.get(start..text.len().saturating_sub(width).max(start))?;
        Some((node.range().start + start, inside.to_owned()))
    }

    /// The dotted names written in a string annotation, each with the byte of the file it starts at.
    pub(crate) fn tokens(node: &Syntax<'_>) -> Vec<(usize, String)> {
        let Some((base, inside)) = Self::contents(node) else {
            return Vec::new();
        };
        let mut found = Vec::new();
        let mut at = 0;
        while at < inside.len() {
            let rest = &inside[at..];
            let run = rest
                .find(|letter: char| !(letter.is_alphanumeric() || letter == '_' || letter == DOT))
                .unwrap_or(rest.len());
            if run > 0 {
                found.push((base + at, rest[..run].to_owned()));
            }
            at += if run == 0 {
                rest.chars().next().map_or(1, char::len_utf8)
            } else {
                run
            };
        }
        found
    }

    /// A string annotation, its dotted names that begin with a name a plain `import` bound rewritten.
    fn quoted(node: &Syntax<'_>, chains: &[(String, String)], found: &mut Found) {
        for (at, token) in Self::tokens(node) {
            let spelled = chains.iter().find(|(written, _)| {
                token
                    .strip_prefix(written.as_str())
                    .is_some_and(|tail| tail.is_empty() || tail.starts_with(DOT))
            });
            if let Some((written, renamed)) = spelled {
                found.edits.push((at..at + written.len(), renamed.clone()));
            }
        }
    }

    /// The edits in one importer: its import statements, then the attribute chains and annotation strings that spell
    /// by a name a plain `import` of the module bound.
    fn importer(&self, path: &Path, within: &str) -> Result<Vec<(Range<usize>, String)>, Refusal> {
        let text = self.text(path)?;
        let tree = SupportLang::Python.ast_grep(&text);
        let root = tree.root();
        let mut found = Found::default();
        for node in root.dfs() {
            match &*node.kind() {
                IMPORT => self.plain(&node, &mut found)?,
                FROM => self.from(path, &text, within, &node, &mut found)?,
                _ => {}
            }
        }
        let mut chains = std::mem::take(&mut found.chains);
        chains.sort();
        chains.dedup();
        if !chains.is_empty() {
            for node in root.dfs() {
                match &*node.kind() {
                    ATTRIBUTE => Self::chained(&node, &chains, &mut found),
                    STRING if node.ancestors().any(|above| above.kind() == TYPE) => {
                        Self::quoted(&node, &chains, &mut found);
                    }
                    _ => {}
                }
            }
        }
        Ok(found.edits)
    }

    /// A string literal whose whole value is the module's dotted name, or that name followed by a dotted tail of
    /// identifiers: the name replaced, the tail kept. A name of one segment is never taken for one: `"cache"` is a
    /// word, not a path.
    fn literal(&self, literal: &Literal) -> Result<Option<(Range<usize>, String)>, Refusal> {
        let ends = literal
            .value
            .match_indices(DOT)
            .map(|(at, _)| at)
            .chain([literal.value.len()]);
        ends.map(|end| &literal.value[..end])
            .find(|name| name.contains(DOT) && self.reaches(name))
            .map(|name| {
                let start = literal.bytes.start;
                Ok((start..start + name.len(), self.rename(name)?))
            })
            .transpose()
    }
}
