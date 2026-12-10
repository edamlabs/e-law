use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

/// A `dotenv` rule: the project's dotenv files against the settings its classes declare. It takes nothing: the rule's
/// scope names the files that hold the settings classes.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct DotenvSpec {}
