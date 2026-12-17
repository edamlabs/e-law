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
    /// A module the layout requires (`required`) that a crate has no file for. Judged on the whole project.
    Required,
    /// A dependency of a crate's manifest on another crate of the project that the layout's `depends` does not list.
    /// Judged on the whole project.
    Depends,
}

impl LayoutAspect {
    /// Whether it is judged on the whole project (manifests and the files each crate holds) rather than file by file.
    #[must_use]
    pub fn whole(self) -> bool {
        matches!(self, Self::Required | Self::Depends)
    }
}

/// What a `layout` rule judges: one aspect of every crate the project's layouts name.
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct LayoutSpec {
    /// What is judged.
    pub aspect: LayoutAspect,
}

/// The shape a project gives the crates its glob names (a layout with no `modules` leaves their modules unjudged): `[layout.<name>]` in `law.toml`, `[tool.law.layout.<name>]` in
/// `pyproject.toml`. The module names are the project's, never the catalog's.
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Layout {
    /// The crates, as a glob of their directories from the project root: `crates/domains/*`.
    pub crates: Glob,
    /// The only top-level modules of such a crate's `src/`: each is `x.rs`, or `x/` beside `x.rs`.
    #[serde(default)]
    pub modules: Vec<String>,
    /// The modules each module may read by `use crate::<module>`; `*` lets it read every module. A module of `modules`
    /// with no entry is not judged, and every module may read itself.
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub imports: BTreeMap<String, Vec<String>>,
    /// The modules every such crate must have, each `x.rs` or `x/mod.rs` in `src/`; the rest of `modules` is optional.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub required: Vec<String>,
    /// The crates of the project such a crate's manifest may depend on (`[dependencies]`, `[build-dependencies]`), by
    /// package name; `*` lets it depend on any. Absent, its dependencies are not judged; a dependency that is no crate
    /// of the project is never judged.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub depends: Option<Vec<String>>,
}
