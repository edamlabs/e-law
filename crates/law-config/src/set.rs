use std::fs;
use std::io::ErrorKind;
use std::path::{Path, PathBuf};

use crate::catalogue::{LEGACY, MANIFEST, PROFILES, RULES, YAML};
use crate::fault::Fault;

/// A catalogue directory's files, each by its path from the directory: the one set a catalogue is loaded from.
#[derive(Debug, Clone)]
pub(crate) struct Set {
    pub(crate) dir: PathBuf,
    pub(crate) files: Vec<(PathBuf, String)>,
}

impl Set {
    fn yaml(dir: &Path, faults: &mut Vec<Fault>) -> Vec<PathBuf> {
        let mut found = Vec::new();
        let mut pending = vec![dir.to_owned()];
        while let Some(current) = pending.pop() {
            match fs::read_dir(&current) {
                Ok(entries) => entries.for_each(|entry| match entry.map(|entry| entry.path()) {
                    Ok(path) if path.is_dir() => pending.push(path),
                    Ok(path) if path.extension().is_some_and(|extension| extension == YAML) => found.push(path),
                    Ok(_) => {}
                    Err(error) => faults.push(Fault::io(&current, &error)),
                }),
                Err(error) if current == dir && error.kind() == ErrorKind::NotFound => {}
                Err(error) => faults.push(Fault::io(&current, &error)),
            }
        }
        found
    }

    /// The files of a catalogue directory, and the faults met reading them.
    pub(crate) fn read(dir: &Path) -> (Self, Vec<Fault>) {
        let mut faults = Vec::new();
        let legacy = dir.join(LEGACY);
        let manifest = if !dir.join(MANIFEST).is_file() && legacy.is_file() {
            legacy
        } else {
            dir.join(MANIFEST)
        };
        let paths: Vec<PathBuf> = std::iter::once(manifest)
            .chain(
                [RULES, PROFILES]
                    .iter()
                    .flat_map(|sub| Self::yaml(&dir.join(sub), &mut faults)),
            )
            .collect();
        let files = paths
            .into_iter()
            .filter_map(|path| {
                let relative = path.strip_prefix(dir).map(Path::to_owned).ok()?;
                fs::read_to_string(&path)
                    .map(|text| (relative, text))
                    .map_err(|error| faults.push(Fault::io(&path, &error)))
                    .ok()
            })
            .collect();
        let set = Self {
            dir: dir.to_owned(),
            files,
        };
        (set, faults)
    }
}
