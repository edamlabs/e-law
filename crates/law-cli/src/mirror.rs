use std::convert::Infallible;
use std::ffi::OsStr;
use std::fs;
use std::io;
use std::path::{Component, Path, PathBuf};
use std::str::FromStr;

const MARKER: &str = ".law-fixed";
const SUFFIX: &str = "_fixed";
const SKIPPED: [&str; 4] = [".git", "__pycache__", "target", ".ruff_cache"];
const LINKED: [&str; 1] = [".venv"];
const RUFF_CACHE: &str = ".ruff_cache";

/// A link at `link` to `original`: a symlink on Unix; on Windows a directory or file symlink by what `original` is.
#[cfg(unix)]
fn symlink(original: impl AsRef<Path>, link: impl AsRef<Path>) -> io::Result<()> {
    std::os::unix::fs::symlink(original, link)
}

/// A link at `link` to `original`: a symlink on Unix; on Windows a directory or file symlink by what `original` is.
#[cfg(windows)]
fn symlink(original: impl AsRef<Path>, link: impl AsRef<Path>) -> io::Result<()> {
    let original = original.as_ref();
    match original.is_dir() {
        true => std::os::windows::fs::symlink_dir(original, link),
        false => std::os::windows::fs::symlink_file(original, link),
    }
}

/// Why a copy of the project could not be made.
#[derive(Debug, thiserror::Error)]
pub enum Fault {
    /// The destination lies inside the root it copies.
    #[error("{}: --fix-into inside the project root {}: the copy would copy itself", dir.display(), root.display())]
    Inside {
        /// The destination.
        dir: PathBuf,
        /// The project root.
        root: PathBuf,
    },
    /// The destination holds the root: replacing it would delete the project.
    #[error("{}: --fix-into holds the project root {}: nothing is written", dir.display(), root.display())]
    Around {
        /// The destination.
        dir: PathBuf,
        /// The project root.
        root: PathBuf,
    },
    /// The destination exists and law did not make it.
    #[error("{}: exists and holds no `{MARKER}`, it is not a copy law made: nothing is written", dir.display())]
    Foreign {
        /// The destination.
        dir: PathBuf,
    },
    /// A file the copy reads or writes failed.
    #[error("{}: {source}", path.display())]
    Io {
        /// The path.
        path: PathBuf,
        /// The failure.
        source: io::Error,
    },
}

/// Where the copy lands: beside the root as `<root>_fixed`, or in the directory named.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Destination {
    /// `<root>_fixed`, a sibling of the root.
    Beside,
    /// The directory named, from the working directory.
    At(PathBuf),
}

impl FromStr for Destination {
    type Err = Infallible;

    fn from_str(text: &str) -> Result<Self, Infallible> {
        Ok(if text.is_empty() {
            Self::Beside
        } else {
            Self::At(PathBuf::from(text))
        })
    }
}

/// A corrected copy of a project, beside it: the root it copies, and the directory it lands in, a copy law made
/// before being the only kind of directory it replaces.
#[derive(Debug)]
pub struct Mirror {
    root: PathBuf,
    dir: PathBuf,
}

impl Mirror {
    fn io(path: &Path) -> impl FnOnce(io::Error) -> Fault + '_ {
        |source| Fault::Io {
            path: path.to_owned(),
            source,
        }
    }

    /// The path made absolute and free of `.` and `..`, its deepest existing part canonical: the destination is
    /// compared with the root before it exists.
    fn absolute(cwd: &Path, path: &Path) -> Result<PathBuf, Fault> {
        let lexical = cwd.join(path).components().fold(PathBuf::new(), |mut so_far, part| {
            match part {
                Component::ParentDir => {
                    so_far.pop();
                }
                Component::CurDir => {}
                other => so_far.push(other),
            }
            so_far
        });
        let mut missing = Vec::new();
        let mut head = lexical.as_path();
        loop {
            match fs::canonicalize(head) {
                Ok(found) => return Ok(missing.iter().rev().fold(found, |dir, name: &&OsStr| dir.join(name))),
                Err(error) => match (head.file_name(), head.parent()) {
                    (Some(name), Some(parent)) => {
                        missing.push(name);
                        head = parent;
                    }
                    _ => return Err(Self::io(head)(error)),
                },
            }
        }
    }

    fn skipped(&self, name: &OsStr) -> bool {
        SKIPPED.iter().any(|skipped| *skipped == name)
            || self
                .root
                .file_name()
                .is_some_and(|root| name.to_string_lossy() == format!("{}{SUFFIX}", root.to_string_lossy()))
    }

    fn linked(name: &OsStr) -> bool {
        LINKED.iter().any(|linked| *linked == name)
    }

    fn copy(&self, from: &Path, to: &Path) -> Result<(), Fault> {
        fs::create_dir_all(to).map_err(Self::io(to))?;
        fs::read_dir(from).map_err(Self::io(from))?.try_for_each(|entry| {
            let entry = entry.map_err(Self::io(from))?;
            let (source, target) = (entry.path(), to.join(entry.file_name()));
            let kind = entry.file_type().map_err(Self::io(&source))?;
            let name = entry.file_name();
            match (
                self.skipped(&name) && kind.is_dir(),
                Self::linked(&name) && kind.is_dir(),
                kind.is_dir(),
                kind.is_symlink(),
            ) {
                (true, _, _, _) => Ok(()),
                (false, true, _, _) => fs::canonicalize(&source)
                    .and_then(|original| symlink(original, &target))
                    .map_err(Self::io(&source)),
                (false, false, true, _) => self.copy(&source, &target),
                (false, false, false, true) => fs::read_link(&source)
                    .and_then(|link| symlink(link, &target))
                    .map_err(Self::io(&source)),
                (false, false, false, false) => fs::copy(&source, &target).map(drop).map_err(Self::io(&source)),
            }
        })
    }

    /// The mirror of a root, at the directory named from a working directory, or beside the root as `<root>_fixed`.
    ///
    /// # Errors
    /// When the directory is inside the root or holds it, or exists without law's marker.
    pub fn new(root: &Path, cwd: &Path, destination: &Destination) -> Result<Self, Fault> {
        let root = fs::canonicalize(root).map_err(Self::io(root))?;
        let named = match destination {
            Destination::Beside => {
                let name = root.file_name().unwrap_or_default().to_string_lossy();
                root.with_file_name(format!("{name}{SUFFIX}"))
            }
            Destination::At(dir) => dir.clone(),
        };
        let dir = Self::absolute(cwd, &named)?;
        match (dir.starts_with(&root), root.starts_with(&dir)) {
            (true, _) => Err(Fault::Inside { dir, root }),
            (_, true) => Err(Fault::Around { dir, root }),
            _ => match (dir.exists(), dir.join(MARKER).is_file()) {
                (true, false) => Err(Fault::Foreign { dir }),
                _ => Ok(Self { root, dir }),
            },
        }
    }

    /// The directory the copy lands in.
    #[must_use]
    pub fn dir(&self) -> &Path {
        &self.dir
    }

    /// The copy made, over what a previous one left: the root's files but its version control, bytecode, tool
    /// caches, environments, builds and earlier copies; an empty marker first, so a copy cut short stays replaceable.
    ///
    /// # Errors
    /// When a file cannot be read, written or removed.
    pub fn make(&self) -> Result<(), Fault> {
        if self.dir.exists() {
            fs::remove_dir_all(&self.dir).map_err(Self::io(&self.dir))?;
        }
        self.copy(&self.root, &self.dir)?;
        fs::write(self.dir.join(MARKER), "").map_err(Self::io(&self.dir))
    }

    /// The copy sealed: the re-check's text in its marker, and the cache the re-check left removed, which is no part
    /// of the piece.
    ///
    /// # Errors
    /// When the marker cannot be written or the cache removed.
    pub fn seal(&self, recheck: &[u8]) -> Result<(), Fault> {
        let cache = self.dir.join(RUFF_CACHE);
        match fs::remove_dir_all(&cache) {
            Err(error) if error.kind() != io::ErrorKind::NotFound => return Err(Self::io(&cache)(error)),
            _ => {}
        }
        fs::write(self.dir.join(MARKER), recheck).map_err(Self::io(&self.dir))
    }
}
