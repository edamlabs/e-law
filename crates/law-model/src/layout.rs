use std::collections::BTreeMap;

use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

use crate::glob::Glob;

/// What a `layout` rule judges of a project's crates.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "kebab-case")]
pub enum LayoutAspect {
    /// A top-level module of a crate's `src/` (`x.rs`, or `x/mod.rs`) that the layout does not declare.
    Modules,
    /// A `use crate::<module>` of a module the layout's import table does not let the importing module read.
    Imports,
}

/// What a `layout` rule judges: one aspect of every crate the project's layouts name.
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct LayoutSpec {
    /// What is judged.
    pub aspect: LayoutAspect,
}

/// The shape a project gives the crates its glob names: `[layout.<name>]` in `law.toml`, `[tool.law.layout.<name>]` in
/// `pyproject.toml`. The module names are the project's, never the catalog's.
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Layout {
    /// The crates, as a glob of their directories from the project root: `crates/domains/*`.
    pub crates: Glob,
    /// The only top-level modules of such a crate's `src/`: each is `x.rs`, or `x/` beside `x.rs`.
    #[schemars(length(min = 1))]
    pub modules: Vec<String>,
    /// The modules each module may read by `use crate::<module>`; `*` lets it read every module. A module of `modules`
    /// with no entry is not judged, and every module may read itself.
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub imports: BTreeMap<String, Vec<String>>,
}
