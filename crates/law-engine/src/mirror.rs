use std::collections::BTreeSet;
use std::path::{Path, PathBuf};

use law_model::{Glob, Mirror};

const TEST: &str = "test_";
const PYTHON: &str = ".py";
const STUB: &str = ".pyi";
const PRIVATE: char = '_';
const INIT: &str = "init";
const PACKAGE: &str = "__init__";
const ASPECT: char = '_';

/// What a source root answers for one test file.
enum Verdict {
    /// A module of the path, or the module whose aspect the test names.
    Mirrors,
    /// `test_<a>_<b>.py` where `<a>/<b>.py` exists: the filename absorbed a folder.
    Absorbs(PathBuf, PathBuf),
    /// `test_<a>.py` where `<a>/` is a folder: a package is no module.
    Package(PathBuf, PathBuf),
    /// Nothing of that name.
    Stray(PathBuf),
}

/// The mirror of a tree of tests on a tree of sources, judged one directory at a time.
pub(crate) struct Mirroring<'a>(pub(crate) &'a Mirror, pub(crate) &'a [Glob]);

impl Verdict {
    fn of(base: &Path, shown: &Path, stem: &str, tier: &Path, exact: bool) -> Self {
        let module = |name: &str| {
            let word = (name == INIT).then_some(PACKAGE);
            let own = [format!("{name}{PYTHON}"), format!("{name}{STUB}")];
            let private = [format!("{PRIVATE}{name}{PYTHON}"), format!("{PRIVATE}{name}{STUB}")];
            own.into_iter()
                .chain(private)
                .chain(word.map(|word| format!("{word}{PYTHON}")))
                .any(|file| base.join(file).is_file())
        };
        // ### A stub is a module, a private one is tested without its underscore, and `test_init` tests `__init__.py`.
        let aspect = stem.split_once(ASPECT);
        match aspect {
            _ if module(stem) => Self::Mirrors,
            Some((first, _)) if module(first) && !exact => Self::Mirrors,
            Some((first, tail)) if base.join(first).join(format!("{tail}{PYTHON}")).is_file() => Self::Absorbs(
                shown.join(first).join(format!("{tail}{PYTHON}")),
                tier.join(first).join(format!("{TEST}{tail}{PYTHON}")),
            ),
            _ if base.join(stem).is_dir() => Self::Package(shown.join(stem), tier.join(stem)),
            _ => Self::Stray(shown.join(format!("{stem}{PYTHON}"))),
        }
    }

    fn told(&self, entry: &str) -> Option<String> {
        match self {
            Self::Mirrors => None,
            Self::Absorbs(module, moved) => Some(format!(
                "{entry} absorbs the path of {}: it moves to {}",
                module.display(),
                moved.display()
            )),
            Self::Package(folder, tests) => Some(format!(
                "{entry} mirrors a package: {}/ is a folder, its tests live in {}/",
                folder.display(),
                tests.display()
            )),
            Self::Stray(module) => Some(format!(
                "{entry} mirrors no module: {} does not exist, so the test moves beside the module it tests or is renamed test_<module>.py",
                module.display()
            )),
        }
    }
}

impl Mirroring<'_> {
    /// The tier a directory sits in and its path under it; the tier's own root holds parity tests and is not judged.
    fn under<'d>(&self, dir: &'d Path) -> Option<(&Path, &'d Path)> {
        self.0.tiers.iter().find_map(|tier| {
            dir.strip_prefix(tier)
                .ok()
                .filter(|rel| rel.components().next().is_some())
                .map(|rel| (tier.as_path(), rel))
        })
    }

    /// Whether the first folder under the tier is a package of a source root: any other tests something the sources
    /// do not hold (a `gates/` tool, the acceptance harness), and owes them no mirror.
    fn sourced(&self, root: &Path, rel: &Path) -> bool {
        rel.components().next().is_some_and(|package| {
            self.0
                .sources
                .iter()
                .any(|source| root.join(source).join(package).is_dir())
        })
    }

    /// Each test file of the directory with no module to mirror, with what it is told.
    pub(crate) fn judge(&self, root: &Path, dir: &Path, entries: &BTreeSet<String>) -> Vec<(String, String)> {
        let Some((tier, rel)) = self.under(dir).filter(|(_, rel)| self.sourced(root, rel)) else {
            return Vec::new();
        };
        entries
            .iter()
            .filter(|entry| !self.0.exempt.iter().chain(self.1).any(|glob| glob.matches(entry)))
            .filter_map(|entry| {
                let stem = entry.strip_prefix(TEST)?.strip_suffix(PYTHON)?;
                let told = self
                    .0
                    .sources
                    .iter()
                    .map(|source| {
                        Verdict::of(
                            &root.join(source).join(rel),
                            &source.join(rel),
                            stem,
                            &tier.join(rel),
                            self.0.exact,
                        )
                    })
                    .try_fold(None, |first, verdict| match verdict {
                        Verdict::Mirrors => Err(()),
                        other => Ok(first.or(Some(other))),
                    })
                    .ok()??;
                Some((entry.clone(), told.told(entry)?))
            })
            .collect()
    }
}
