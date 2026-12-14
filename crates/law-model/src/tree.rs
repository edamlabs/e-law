use std::path::PathBuf;

use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

use crate::expression::Expression;
use crate::glob::Glob;
use crate::profile::Kind;

/// What a `tree` rule's fix does to the entry it flags; the finding is then at the entry's own path.
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "kebab-case")]
pub enum TreeRemedy {
    /// A Python file that is empty or holds only a docstring and comments, deleted; any other entry is left as it
    /// is, with no fix.
    Drop,
    /// A module `a_b.py` moved to `a/b.py`, every import of it rewritten; a package, a module whose folder name is
    /// taken by a module beside it, and a name that cannot be split are left with no fix.
    Split,
    /// A folder moved under a sibling folder of that name: `<dir>/<name>/` becomes `<dir>/<under>/<name>/`, every
    /// import of its modules rewritten.
    Nest(String),
    /// The module holding the only entity of a directory renamed to the entity's kind, `entity` in lowercase, every
    /// import of it rewritten; needs `entity`.
    Rename,
    /// An `enums.py` merged into the `models.py` beside it, under `##### ENUMS #####` ahead of the models, every import
    /// of it rewritten; refused where it would make an import cycle or bind one name twice. Any other entry is left as
    /// it is, with no fix.
    Fold,
    /// A module beside the brands of a folder moved into the one brand that reads it, every import of it rewritten: a
    /// brand file `<dir>/<brand>.py` becomes `<dir>/<brand>/<kind>.py` and the module goes beside it, `<kind>` the
    /// `brand` suffix in lowercase; needs `brand`. A module read by no brand or by several, and one that would
    /// overwrite a file of the package, are left with no fix.
    Adopt,
}

/// What a `companions` check judges in a directory that holds an entity of the kind. A directory named for a declared
/// companion, or whose parent is, is a companion's folder: no check of the rule judges it.
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "kebab-case")]
pub enum Judge {
    /// Every entry is the entity's module (`<kind>.py`), a declared companion (`<stem>.py` or `<stem>/`), or a module
    /// or a folder that holds an entity: a brand, a brand's package, a category.
    Free,
    /// No entry but the entity's module and the declared companions holds an entity: the directory is one entity's
    /// package, never a level of brands.
    Lone,
    /// A module that holds an entity and is no companion holds that one class: each other top-level class is a
    /// finding, routed to the companion it reads as.
    Single,
    /// A declared companion's folder holds modules only: each entry of it that is no Python module, a folder above all,
    /// is a finding at the entry — a companion is one level, never a tree.
    Flat,
    /// A declared companion beside brand files that fewer than two brands read, directly or through another companion
    /// of the folder: the one brand that reads it owns it, and none does when no brand reads it.
    Shared,
    /// A folder of several entities, an entity being a module or a folder that holds a class bearing the surname of a
    /// folder above it (`agents/` → `Agent`) or the kind's suffix: a declared companion read by no entity is nobody's,
    /// one read by a single entity is that entity's and lives in its package, and one read by several belongs to the
    /// family — `base.py`, or a stem named in `allowed`. The companions of the family are read through one another.
    Family {
        /// The companions that may be shared by several entities: a family's `base`, a need `ports`.
        #[serde(default)]
        allowed: Vec<String>,
    },
    /// A class ending in the kind's suffix in a declared companion, but the stems named in `allowed` (a family's
    /// `base`).
    Entity {
        /// The companions that may hold an entity class.
        #[serde(default)]
        allowed: Vec<String>,
    },
    /// A class whose direct base resolves to a third-party class (a module under a `site-packages`), outside the
    /// companion named `home` and the companions named in `data`, whose classes are declarations bound to a library's
    /// data base by their nature (a `msgspec.Struct`, a `BaseModel`). A class ending in the kind's suffix is the
    /// entity and may inherit a library base; a base that does not resolve proves nothing.
    Vendor {
        /// The companion that holds the corrected classes.
        home: String,
        /// The companions whose classes are declarations.
        #[serde(default)]
        data: Vec<String>,
    },
}

/// The companions a kind declares, judged one way.
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Companions {
    /// The kind whose profile declares the companions and the suffix of the entity class.
    pub kind: Kind,
    /// What is judged.
    pub judge: Judge,
}

/// How many flat modules a directory may hold.
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Crowd {
    /// The most flat modules allowed.
    pub most: u32,
    /// The stems not counted: the companions that stand beside the modules.
    #[serde(default)]
    pub beside: Vec<String>,
}

/// The modules whose classes must be named somewhere, and the tree that names them.
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Used {
    /// The stems of the modules whose classes are judged: `errors`.
    pub modules: Vec<String>,
    /// The tree read for names, from the project root: `src`.
    pub within: PathBuf,
    /// The file that marks an application at the package's root (`main.py`): a package without it is a library,
    /// whose classes its consumers name, and is not judged.
    pub when: String,
}

/// One hook: its folder and the methods that override it, sync and async.
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Hook {
    /// The folder of the entities that apply there: `before`.
    pub folder: String,
    /// The methods of the hook: `before_agent`, `abefore_agent`.
    pub methods: Vec<String>,
}

/// The folder cut by hooks, the suffix of its entities, the companions beside the hooks' folders, and the hooks in the
/// order they run.
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Hooks {
    /// The folder's name: `middlewares`.
    pub anchor: String,
    /// The suffix of an entity class: `Middleware`.
    pub suffix: String,
    /// The module stems allowed beside the hooks' folders.
    #[serde(default)]
    pub beside: Vec<String>,
    /// The class attribute that declares an entity's main hook by a method's name (`HOOK: ClassVar[str] =
    /// "after_model"`): when bound, it rules over the first override, and must name a hook the class overrides.
    pub declared: String,
    /// The hooks, in the order they run.
    pub order: Vec<Hook>,
}

/// The companion a promotion moves, and the share of categories past which it moves.
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Promote {
    /// The companion's stem: `ports`.
    pub companion: String,
    /// The share of categories, in percent, past which it is promoted.
    pub percent: u32,
}

/// The folders `deny` judges: only those holding a module of the language, at any depth.
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Holding {
    /// The language's module suffix, `.py`: a folder with no file ending in it is another language's and is not judged.
    pub suffix: String,
}

/// The classes a twin check reads.
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Twin {
    /// The fewest tokens a body holds to be read: below it, two stubs alike prove nothing.
    pub least: u32,
    /// The stems not read.
    #[serde(default)]
    pub beside: Vec<String>,
}

/// Where a provider's capability ports live, and the modules a capability check does not read.
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Capability {
    /// The folder of the capability ports under the package, `ports/providers`.
    pub ports: PathBuf,
    /// The stems not read: a family's `base`, the companions.
    #[serde(default)]
    pub beside: Vec<String>,
}

/// The modules of a directory an entity-port check does not read: the companions that hold no entity.
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Ported {
    /// The stems not read.
    #[serde(default)]
    pub beside: Vec<String>,
    /// Whether a class with no method of its own, bearing the surname, is judged too once a sibling of its folder
    /// descends from a contract: an entity class that only declares data is still the category's entity.
    #[serde(default)]
    pub bare: bool,
    /// Whether a class that has every member (method or attribute) of a Protocol of a ports module above it, named
    /// for the class (`Reopen` → `ReopenPort`, `AZSCarRequirement` → `RequirementPort`), yet does not descend from
    /// it, is a finding: it meets the port by shape alone, a contract nobody declared.
    #[serde(default)]
    pub shape: bool,
}

/// When a module of a contract may hold several units — the strict tree folded: it is the twin of a module of the
/// tree it mirrors (`models/<layer>/<path>/<stem>.py` beside `<layer>/<path>/<stem>.py`), its folder one unit a file
/// would pass `part` files, it stays within `part` units and `lines` code lines, and each class sits under its own
/// `##### <UNIT> #####` header, named as the strict file would be, with no function beside them.
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Fold {
    /// The units a part holds at most, and the files a folder holds before it folds.
    pub part: u32,
    /// The code lines a folded module holds at most.
    pub lines: u32,
}

/// A tree that mirrors another: every `test_<name>.py` a directory of a tier holds is owed a module of the same path
/// under a source root; the tier's own root, `conftest.py` and every other entry are not judged.
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Mirror {
    /// The tiers that mirror, from the project root: `tests/unit` holds `tests/unit/<pkg>/a/test_b.py` for `<root>/<pkg>/a/b.py`.
    pub tiers: Vec<PathBuf>,
    /// The source roots the tiers mirror, from the project root; a module under any of them answers.
    pub sources: Vec<PathBuf>,
    /// The test files owed no module, by name: a parity or a gate test checks the tree, not a module.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub exempt: Vec<Glob>,
    /// Whether the stem of a test must equal a module of the mirrored folder: `test_b_extra.py` for `b.py` is a finding
    /// where `exact`, an aspect no module bears; absent, the aspect of a module passes.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub exact: bool,
    /// The kind whose profile's `exempt` globs the project extends: the test files it allows beside `exempt`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub by: Option<Kind>,
}

/// What each directory matching `dirs` may hold, must not hold and must hold; an entry is a name, a subdirectory's with a trailing `/`.
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct TreeSpec {
    /// The directories looked at, from the project root.
    pub dirs: Vec<Glob>,
    /// The entries allowed; absent, anything is.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub allow: Option<Vec<Glob>>,
    /// The entries banned: any entry matching one is a finding.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub deny: Vec<Glob>,
    /// Which of the folders `deny` names are judged: only those holding a module of the language; absent, every one.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub holding: Option<Box<Holding>>,
    /// The entries required.
    #[serde(default)]
    pub require: Vec<Glob>,
    /// The entries `name` looks at; absent, every one.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub only: Option<Vec<Glob>>,
    /// The expression every entry's name must match.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub name: Option<Expression>,
    /// The test files of the tiers named, each owed a module under the sources; a finding is at the test file.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub mirror: Option<Mirror>,
    /// The suffix of an entity class: a directory whose modules hold exactly one class ending in it holds one entity,
    /// and the module that holds it is named by the suffix in lowercase (`Processor` in `processor.py`); a directory
    /// holding several such classes is a family and is not judged.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub entity: Option<String>,
    /// The suffix of a provider class: a module of a directory holding a class ending in it that opens with the module's
    /// own name (`ground.py` holding `GroundCommandDriver`) is a brand's file, and a subdirectory holding the kind's
    /// module (`ground/driver.py`) a brand's package. A brand file is never asked to be named by its kind unless its
    /// name is its directory's, and every check but `entity`'s is narrowed to the directories that hold a brand.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub brand: Option<String>,
    /// The kinds whose declared categories (`[profiles.<kind>] categories = [...]`) the names `only` looks at must be
    /// among, a name outside every one a finding; a project that declares none for any of them is not judged.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub categories: Vec<Kind>,
    /// The companions a kind's profile declares, and how a directory holding one of its entities is judged by them;
    /// a directory named for a companion, or inside one, is then judged by no check of the rule.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub companions: Option<Companions>,
    /// The suffix of an entity class that a directory may hold once: a directory under which two classes end in it is
    /// a family, a finding at the directory — one entity a package, and an entity a sibling alone uses is its node.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub alone: Option<String>,
    /// Whether a module `<x>.py` beside a folder `<x>/` is a finding, at the module: the folder is shadowed by it.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub twins: bool,
    /// Whether a directory holding nothing is a finding, at the directory: no file and no folder, a `__pycache__`
    /// left by a module that was moved or deleted not counted.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub stray: bool,
    /// Whether a directory of declarations is a finding, at the directory: one that holds modules and no folder, none
    /// of them holding an entity — a function, a class with a method of its own beyond the dunders, or a class that
    /// descends from a class of a `base.py` in it or above it. Its declarations are a companion of the parent's,
    /// folded there.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub thin: bool,
    /// Whether an entity of a category must descend from its category's contract, a finding at each class that does
    /// not: a class with a method of its own beyond the dunders, named with the surname of a folder it sits under (the
    /// folder's name in the singular, `agents` → `Agent`), whose line reaches no class of a ports module, of a
    /// `base.py` in its directory or above it, nor of a library. A class whose line breaks proves nothing and is
    /// left; a Protocol is a port itself; the modules named in `beside` are not read.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub ported: Option<Box<Ported>>,
    /// Whether a provider must descend from its category's capability port, a finding at each that does not: a class
    /// ending in the nature's suffix (`Driver` under `drivers/`, `Adapter` under `adapters/`) in a category folder
    /// (`providers/drivers/<category>/…`) whose line reaches no class of `<ports>/<category>.py` or of a module under
    /// `<ports>/<category>/`. A lifecycle base alone does not meet it; a category with no port module, a broken line
    /// and the modules named in `beside` are not judged.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub capability: Option<Box<Capability>>,
    /// Whether two classes of a directory whose bodies read the same but for their name are a finding, at each: one
    /// class written twice, its body owed to a `base.py`. A body is read as its tokens, docstrings and comments out
    /// and the class's own name made one word; only a class with a method beyond the dunders and at least `least`
    /// tokens is read, and the modules named in `beside` are not.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub twin: Option<Box<Twin>>,
    /// Whether a companion is promoted, judged at the root of an infrastructure (`logic/`, `api/`): when more than
    /// `percent` of its categories (its folders, `ports/` aside) hold the companion at any depth or an entity bearing
    /// the category's surname, the companion leaves them for `<root>/<companion>/<category>.py`, and any left under a
    /// category is a finding; a promoted module with no category of its name is one too; at or below `percent` both
    /// forms stand, never mixed.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub promote: Option<Box<Promote>>,
    /// Whether a class nobody names is a finding, at the class: each top-level class of the modules named in `modules`
    /// whose name the Python files under `within` (from the project root) write once only, its own definition. A
    /// subclass, an `except`, a `raise`, an annotation and a facade's re-export each name it.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub used: Option<Box<Used>>,
    /// Whether the entities under a folder are cut by when they apply: the folder (`anchor`) holds only the hooks'
    /// folders and the companions named in `beside`, and a class ending in `suffix` under a hook's folder overrides
    /// first, in the hooks' order, a method of that hook — the first override is where it applies; a class that
    /// overrides none is not judged.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub hooks: Option<Box<Hooks>>,
    /// The most flat modules a directory holds before it is cut into kinds: its own `*.py`, the stems named in `beside`
    /// (its companions) and dunder files not counted, nor its folders.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub crowd: Option<Crowd>,
    /// One unit a file in each Python module of the directory, but a parity fold: a module holding several units passes
    /// only when every condition of the fold holds.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub units: Option<Fold>,
    /// The fix of the rule, at the path of each entry it flags; a rule that names one promises a `safe` or `unsafe`
    /// fix, one that does not promises none.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub remedy: Option<TreeRemedy>,
}
