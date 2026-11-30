use std::path::PathBuf;

use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

use crate::expression::Expression;
use crate::glob::Glob;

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
    /// The suffix of an entity class, narrowing every other check but `entity`'s to the packages that hold one entity: a
    /// directory whose only class ending in it sits in a module of its own, the others (a family, a package with
    /// no entity) are not judged; the module that holds the entity is not read by `allow`, its name being `entity`'s.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub package: Option<String>,
    /// The fix of the rule, at the path of each entry it flags; a rule that names one promises a `safe` or `unsafe`
    /// fix, one that does not promises none.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub remedy: Option<TreeRemedy>,
}
