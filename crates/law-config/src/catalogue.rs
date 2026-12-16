use law_model::{Language, Prose};
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

/// The file name of a catalogue's manifest.
pub(crate) const MANIFEST: &str = "catalog.toml";
/// The manifest's former name, read when a catalog directory has no `catalog.toml`.
pub(crate) const LEGACY: &str = "catalogue.toml";
/// Where a project tracks its catalogs, from its root: a name in `catalog` is a directory below it.
pub const TRACKED: &str = ".law/catalog";
/// The directory of a catalogue's rule files.
pub(crate) const RULES: &str = "rules";
/// The directory of a catalogue's profile files.
pub(crate) const PROFILES: &str = "profiles";
/// The extension of a catalogue's YAML files.
pub(crate) const YAML: &str = "yml";

/// A catalogue's `catalogue.toml`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Manifest {
    /// Its name.
    pub name: String,
    /// Its version.
    pub version: String,
    /// What it holds.
    pub description: String,
    /// Whether every rule must carry the cases that prove it; off, the engine stays agnostic.
    #[serde(default, rename = "require-cases")]
    pub require_cases: bool,
    /// What stays prose, no engine checking it.
    #[serde(default)]
    pub prose: Vec<Prose>,
    /// The language its rules judge; absent, Python.
    #[serde(default)]
    pub language: Language,
    /// The named sets its rules and prose may be tagged with (`set`): a registry, more added at will; absent, any set
    /// is let through.
    #[serde(default)]
    pub sets: Vec<String>,
}
