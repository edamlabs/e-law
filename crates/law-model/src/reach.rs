use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

/// What an exception does where it matches: drop the rule's findings, license its inline pragmas, or stand as a lifted
/// limit that drops whatever the path grows into.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "kebab-case")]
pub enum Reach {
    /// Every finding of the rule in the matching paths is dropped.
    #[default]
    File,
    /// Nothing is dropped; inline pragmas naming the rule in the matching paths are licensed.
    Pragma,
    /// Every finding of the rule in the matching paths is dropped, and the exception stands while it drops none: a
    /// limit lifted on a path that grows (a folder of middlewares past the crowd), declared once, never unused.
    Standing,
}
