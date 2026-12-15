use std::collections::BTreeSet;
use std::path::PathBuf;

use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

use crate::glob::Glob;

/// What an `entity` rule judges: the project's entities against the registry its configuration holds. An entity is a
/// top-level class whose name ends in a nature's surname, or a folder holding Python modules under a layer's root.
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct EntitySpec {
    /// The endings of a class name that make it an entity: `Engine`, `Runner`, `Port`.
    #[schemars(length(min = 1))]
    pub surnames: Vec<String>,
    /// The layers' roots, as globs from the project root: every folder below one that holds a Python module is an
    /// entity (the root itself is not).
    #[schemars(length(min = 1))]
    pub layers: Vec<Glob>,
}

/// The entities the project's owner has approved: `[entities]` in `law.toml`, `[tool.law.entities]` in
/// `pyproject.toml`. It is signed with the exceptions (`[seal]`): a new entity is a decision, written here and sealed
/// again, never a side effect of a change.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Entities {
    /// The entity classes, by name.
    #[serde(default, skip_serializing_if = "BTreeSet::is_empty")]
    pub classes: BTreeSet<String>,
    /// The entity folders, from the project root.
    #[serde(default, skip_serializing_if = "BTreeSet::is_empty")]
    pub folders: BTreeSet<PathBuf>,
}

impl Entities {
    /// Whether nothing is listed.
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.classes.is_empty() && self.folders.is_empty()
    }
}
