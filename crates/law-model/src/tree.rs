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
    /// The fix of the rule, at the path of each entry it flags; a rule that names one promises a `safe` or `unsafe`
    /// fix, one that does not promises none.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub remedy: Option<TreeRemedy>,
}
