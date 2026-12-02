use std::ffi::OsStr;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex, PoisonError};

use ignore::{DirEntry, WalkBuilder};
use law_model::Language;

use crate::fault::Fault;
use crate::tree::SKIPPED;

pub(crate) const PYTHON: &str = "py";
const PROJECT_MARKERS: [&str; 2] = ["pyproject.toml", "law.toml"];

/// What a walk found under the project root: Python files and directories, each from the root, in order.
#[derive(Debug, Default)]
pub struct Walk {
    /// The Python files.
    pub files: Vec<PathBuf>,
    /// The files of the other languages e-law reads (Rust): the per-file engines see them, the import graph does not.
    pub others: Vec<PathBuf>,
    /// The directories, the root itself left out.
    pub dirs: Vec<PathBuf>,
    /// The directories below a start that hold a project of their own (a `pyproject.toml` or a `law.toml`), left
    /// unwalked: each is checked from its own root.
    pub nested: Vec<PathBuf>,
    /// The paths that could not be walked.
    pub faults: Vec<Fault>,
}

impl Walk {
    fn kept(entry: &DirEntry) -> bool {
        entry.file_name() != SKIPPED
    }

    /// Whether a directory below a start is a project of its own; a start itself is what was asked for, never nested.
    fn nests(entry: &DirEntry) -> bool {
        entry.depth() > 0
            && entry.file_type().is_some_and(|kind| kind.is_dir())
            && PROJECT_MARKERS.iter().any(|marker| entry.path().join(marker).is_file())
    }

    fn take(&mut self, root: &Path, entry: Result<DirEntry, ignore::Error>) {
        match entry {
            Ok(entry) => match (entry.path().strip_prefix(root), entry.file_type()) {
                (Ok(relative), Some(kind)) if kind.is_dir() && !relative.as_os_str().is_empty() => {
                    self.dirs.push(relative.to_owned());
                }
                (Ok(relative), Some(kind)) if kind.is_file() && relative.extension() == Some(OsStr::new(PYTHON)) => {
                    self.files.push(relative.to_owned());
                }
                (Ok(relative), Some(kind)) if kind.is_file() && Language::of(relative).is_some() => {
                    self.others.push(relative.to_owned());
                }
                (Ok(_), _) => {}
                (Err(_), _) => self.faults.push(Fault::Outside {
                    path: entry.path().to_owned(),
                }),
            },
            Err(error) => self.faults.push(Fault::Io {
                path: root.to_owned(),
                message: error.to_string(),
            }),
        }
    }

    /// Every Python file and directory under the starts, `.gitignore` held, hidden entries and `__pycache__` skipped.
    #[must_use]
    pub fn new(root: &Path, starts: &[PathBuf]) -> Self {
        let mut walk = Self::default();
        let mut starts = starts.iter().map(|start| root.join(start));
        let Some(first) = starts.next() else {
            return walk;
        };
        let mut builder = WalkBuilder::new(first);
        starts.for_each(|start| {
            builder.add(start);
        });
        let nested = Arc::new(Mutex::new(Vec::new()));
        let seen = Arc::clone(&nested);
        let owner = root.to_owned();
        builder
            .require_git(false)
            .filter_entry(move |entry| {
                let nests = Self::nests(entry);
                if nests {
                    let relative = entry.path().strip_prefix(&owner).unwrap_or(entry.path());
                    seen.lock()
                        .unwrap_or_else(PoisonError::into_inner)
                        .push(relative.to_owned());
                }
                Self::kept(entry) && !nests
            })
            .build()
            .for_each(|entry| walk.take(root, entry));
        walk.nested = std::mem::take(&mut *nested.lock().unwrap_or_else(PoisonError::into_inner));
        walk.nested.sort();
        walk.nested.dedup();
        walk.files.sort();
        walk.files.dedup();
        walk.others.sort();
        walk.others.dedup();
        walk.dirs.sort();
        walk.dirs.dedup();
        walk
    }
}
