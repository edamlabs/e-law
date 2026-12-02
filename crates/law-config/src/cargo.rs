//! The build scripts a Cargo manifest names with `build = "…"`: a rule that leaves `build.rs` alone leaves them alone.

use std::fs;
use std::path::{Component, Path, PathBuf};

use ignore::WalkBuilder;
use law_model::{Catalogue, Glob};

const MANIFEST: &str = "Cargo.toml";
const PACKAGE: &str = "package";
const BUILD: &str = "build";
const BUILD_RS: &str = "**/build.rs";

/// The path with `.` and `..` resolved lexically, as Cargo reads a manifest's relative paths.
fn lexical(path: &Path) -> PathBuf {
    path.components().fold(PathBuf::new(), |mut out, component| {
        match component {
            Component::CurDir => {}
            Component::ParentDir => {
                out.pop();
            }
            other => out.push(other),
        }
        out
    })
}

/// The build script one manifest names, from the project root; none for the default `build.rs` or `build = false`.
fn named(root: &Path, manifest: &Path) -> Option<Glob> {
    let table: toml::Table = fs::read_to_string(manifest).ok()?.parse().ok()?;
    let script = table.get(PACKAGE)?.get(BUILD)?.as_str()?;
    let path = lexical(&manifest.parent()?.join(script));
    path.strip_prefix(root).ok()?.to_str()?.parse().ok()
}

/// Every build script a manifest under the root names, as a glob from the root.
#[must_use]
pub(crate) fn scripts(root: &Path) -> Vec<Glob> {
    WalkBuilder::new(root)
        .build()
        .filter_map(Result::ok)
        .filter(|entry| entry.file_name() == MANIFEST)
        .filter_map(|entry| named(root, entry.path()))
        .collect()
}

/// The catalogues with every named build script excluded wherever `**/build.rs` already is.
#[must_use]
pub(crate) fn excluded(mut catalogues: Vec<Catalogue>, scripts: &[Glob]) -> Vec<Catalogue> {
    catalogues
        .iter_mut()
        .flat_map(|catalogue| catalogue.rules.iter_mut())
        .filter(|rule| rule.scope.exclude.iter().any(|glob| glob.as_str() == BUILD_RS))
        .for_each(|rule| rule.scope.exclude.extend(scripts.iter().cloned()));
    catalogues
}
