use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

/// A `dotenv` rule: the project's dotenv files against the settings its classes declare; the rule's scope names the
/// files that hold the settings classes.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct DotenvSpec {
    /// Whether the file is judged by its clusters instead of its keys: each section is `##### CLUSTER #####` (the
    /// settings cluster that declares its keys, the file's stem under `config/` in capitals) or `##### NAME (foreign)
    /// #####`, a key sits under the cluster that declares it, and no line is anything but the file's first comment, a
    /// section, a key (commented or not) or blank.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub clusters: bool,
}
