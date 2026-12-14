use std::fmt;

use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

use crate::glob::Glob;

/// What a `graph` rule judges of the project's import graph.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "kebab-case")]
pub enum GraphAspect {
    /// Modules that import one another round, or a module that imports itself.
    Cycle,
    /// A module no other module imports, none of the entries; when `importers` is given, only the modules it names count
    /// as importers (`src/**`: a module only the tests import is an orphan).
    Orphan,
    /// A module of `importers` that imports a module of `targets`, though it is no entry and no target itself.
    Edge,
    /// A module of `targets` read by fewer than `spread` layers: the layer of an importer is the folder, or the module,
    /// right under its source package (`src/<package>/<layer>`), and only importers of `importers` count.
    Spread,
    /// A top-level class name that two modules of one entity (the folders `depth` deep under the source package) both
    /// write, a finding at each definition; the modules judged are the `targets`, every module when absent.
    Twice,
    /// A module of `targets` whose docstring does not end `Serves <n> entities: a, b.` with the entities that read it,
    /// counted as `spread` counts them; a safe fix writes the line.
    Serves,
}

/// What a `graph` rule judges: one aspect of the import graph of every module under the roots.
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct GraphSpec {
    /// What is judged.
    pub aspect: GraphAspect,
    /// The doors: `orphan` never judges them, `edge` lets them import a target.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub entries: Vec<Glob>,
    /// The modules `edge` judges and `spread` counts: the importers; absent, every module.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub importers: Vec<Glob>,
    /// The modules `edge` guards, only an entry or another target importing one, and `spread` judges.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub targets: Vec<Glob>,
    /// The layers `spread` asks of every target; absent, two.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub spread: Option<u32>,
    /// The most entities other than its own that `spread` lets read a target: a target read by more is a finding.
    /// Absent, no ceiling; given without `spread`, no floor.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub most: Option<u32>,
    /// The folders `spread` and `serves` judge as one: a module inside one counts the importers of every module of the
    /// folder, those inside the folder left out.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub units: Vec<Glob>,
    /// Whether `spread` counts only entities other than the target's own layer, the folder or module right under its
    /// tree (`models/<layer>`): a layer's model read by that layer alone belongs beside its entity.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub foreign: bool,
    /// Whether `spread` counts among a target's readers those of every target that contains it — names it as a class's
    /// base, in a field's annotation, a generic argument or a union member of a class or of a type alias —, through any
    /// chain of them: a module that reads the container reads what it holds, a subclass's reader its base's fields.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub contained: bool,
    /// How many folders under the source package name an importer's entity (`src/<package>/<entity>`); absent, one.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub depth: Option<u32>,
    /// The entities counted one level deeper than `depth` (`providers`: its drivers and its adapters are two kinds).
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub deeper: Vec<String>,
    /// Whether an import under `if TYPE_CHECKING:` closes a cycle.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub typing: bool,
}

impl GraphAspect {
    /// The name it is written by.
    #[must_use]
    pub fn name(self) -> &'static str {
        match self {
            Self::Cycle => "cycle",
            Self::Orphan => "orphan",
            Self::Edge => "edge",
            Self::Spread => "spread",
            Self::Serves => "serves",
            Self::Twice => "twice",
        }
    }
}

impl fmt::Display for GraphAspect {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.name())
    }
}
