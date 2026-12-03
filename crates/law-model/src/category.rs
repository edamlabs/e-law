use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

/// The software category a project declares: which part of the law binds it.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "lowercase")]
pub enum Category {
    /// A program run on its own — a service, a CLI, a worker: the default.
    #[default]
    Application,
    /// A package others import: its import paths are its public surface.
    Library,
}
