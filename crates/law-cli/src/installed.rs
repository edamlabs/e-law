use std::collections::BTreeMap;
use std::env;
use std::fs;
use std::path::{Path, PathBuf};

use law_config::Origin;
use law_engine::Environment;

const VENV: &str = ".venv";
const GROUP: &str = "[e_law.catalog]";
const ENTRY_POINTS: &str = "entry_points.txt";
const DIST_INFO: &str = ".dist-info";
const PTH: &str = "pth";
const MANIFEST: &str = "catalog.toml";

/// Where an installed catalog was found: the project's virtual environment, or the one `law` itself runs from.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Place {
    /// The project's `.venv` (`uv add --dev`).
    Project,
    /// The tool's own environment (`uv tool install e-law --with`).
    Tool,
}

/// A catalog a distribution declares under the `e_law.catalog` entry-point group.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Found {
    /// The name the configuration loads it by.
    pub name: String,
    /// Its directory, holding `catalog.toml`.
    pub dir: PathBuf,
    /// The distribution that declares it.
    pub dist: String,
    /// The distribution's version.
    pub version: String,
    /// Where it is installed.
    pub place: Place,
}

/// Every catalog installed where `law` looks: the project's venv, then the tool's environment.
#[derive(Debug, Clone, Default)]
pub struct Installed(pub Vec<Found>);

impl Place {
    /// How a listing names it.
    #[must_use]
    pub fn word(self) -> &'static str {
        match self {
            Self::Project => "project venv",
            Self::Tool => "tool environment",
        }
    }
}

impl Installed {
    /// The environment `law` runs from: the directory above the one its binary sits in.
    fn tool() -> Option<PathBuf> {
        let exe = fs::canonicalize(env::current_exe().ok()?).ok()?;
        exe.parent()?.parent().map(Path::to_owned)
    }

    /// The directories a site-packages imports from: itself, and every directory a `.pth` file names (an editable
    /// install).
    fn bases(site: &Path) -> Vec<PathBuf> {
        let named = fs::read_dir(site)
            .into_iter()
            .flatten()
            .flatten()
            .map(|entry| entry.path())
            .filter(|path| path.extension().is_some_and(|extension| extension == PTH))
            .filter_map(|path| fs::read_to_string(path).ok())
            .flat_map(|text| text.lines().map(str::trim).map(PathBuf::from).collect::<Vec<_>>())
            .filter(|path| path.is_absolute() && path.is_dir());
        std::iter::once(site.to_owned()).chain(named).collect()
    }

    /// The catalogs one `entry_points.txt` declares, resolved under the bases.
    fn declared(info: &Path, bases: &[PathBuf], place: Place) -> Vec<Found> {
        let stem = info
            .file_name()
            .and_then(|name| name.to_str())
            .and_then(|name| name.strip_suffix(DIST_INFO))
            .unwrap_or_default();
        let (dist, version) = stem.rsplit_once('-').unwrap_or((stem, ""));
        let Ok(text) = fs::read_to_string(info.join(ENTRY_POINTS)) else {
            return Vec::new();
        };
        let mut inside = false;
        text.lines()
            .map(str::trim)
            .filter(|line| {
                if line.starts_with('[') {
                    inside = *line == GROUP;
                    return false;
                }
                inside && !line.is_empty()
            })
            .filter_map(|line| line.split_once('='))
            .filter_map(|(name, target)| {
                let relative: PathBuf = target.trim().split(['.', ':']).collect();
                let dir = bases
                    .iter()
                    .map(|base| base.join(&relative))
                    .find(|dir| dir.join(MANIFEST).is_file())?;
                Some(Found {
                    name: name.trim().to_owned(),
                    dir: fs::canonicalize(&dir).unwrap_or(dir),
                    dist: dist.to_owned(),
                    version: version.to_owned(),
                    place,
                })
            })
            .collect()
    }

    fn of(environment: &Path, place: Place) -> Vec<Found> {
        Environment::sites(environment)
            .iter()
            .flat_map(|site| {
                let bases = Self::bases(site);
                fs::read_dir(site)
                    .into_iter()
                    .flatten()
                    .flatten()
                    .map(|entry| entry.path())
                    .filter(|path| path.to_string_lossy().ends_with(DIST_INFO))
                    .flat_map(|info| Self::declared(&info, &bases, place))
                    .collect::<Vec<_>>()
            })
            .collect()
    }

    /// The catalogs installed in the project's `.venv` and in the tool's environment; one directory found through both
    /// counts once.
    #[must_use]
    pub fn discover(root: &Path) -> Self {
        let mut found: Vec<Found> = Self::of(&root.join(VENV), Place::Project);
        found.sort_by(|a, b| (&a.name, &a.dist, &a.dir).cmp(&(&b.name, &b.dist, &b.dir)));
        let tool = Self::tool()
            .map(|tool| Self::of(&tool, Place::Tool))
            .unwrap_or_default();
        for one in tool {
            if !found.iter().any(|seen| seen.name == one.name && seen.dir == one.dir) {
                found.push(one);
            }
        }
        Self(found)
    }

    /// The installed catalog of a name, when exactly one directory declares it.
    #[must_use]
    pub fn resolve(&self, name: &str) -> Option<Origin> {
        match self.named(name).as_slice() {
            [one] => Some(Origin::Dir(one.dir.clone())),
            _ => None,
        }
    }

    fn named(&self, name: &str) -> Vec<&Found> {
        self.0.iter().filter(|found| found.name == name).collect()
    }

    /// One fault per name two sources declare: two installed distributions, or one and a built-in.
    #[must_use]
    pub fn twice(&self, builtins: &[&str]) -> Vec<String> {
        let mut by: BTreeMap<&str, Vec<String>> = BTreeMap::new();
        self.0.iter().for_each(|found| {
            by.entry(found.name.as_str()).or_default().push(format!(
                "{} {} ({})",
                found.dist,
                found.version,
                found.place.word()
            ));
        });
        by.into_iter()
            .filter_map(|(name, sources)| {
                let builtin = builtins.contains(&name);
                (sources.len() + usize::from(builtin) > 1).then(|| {
                    let all: Vec<String> = builtin
                        .then(|| "built-in".to_owned())
                        .into_iter()
                        .chain(sources)
                        .collect();
                    format!(
                        "catalog `{name}` is declared {} times: {}; keep one",
                        all.len(),
                        all.join(", ")
                    )
                })
            })
            .collect()
    }
}
