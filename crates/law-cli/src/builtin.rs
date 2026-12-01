use std::path::PathBuf;

use law_config::{Bundle, Origin};

/// The catalogs the binary carries, by name: `eager` (Python's, also `python/eager`) and `rust/eager`.
pub const NAMES: [&str; 2] = [EAGER, RUST_EAGER];
const EAGER: &str = "eager";
const PYTHON_EAGER: &str = "python/eager";
const RUST_EAGER: &str = "rust/eager";
const FILES: &[(&str, &str)] = include!(concat!(env!("OUT_DIR"), "/eager.rs"));
const RUST_FILES: &[(&str, &str)] = include!(concat!(env!("OUT_DIR"), "/rust_eager.rs"));

/// The catalogs the tool carries inside itself.
pub struct Builtin;

impl Builtin {
    fn bundle(name: &str, files: &[(&str, &str)]) -> Origin {
        Origin::Bundle(Bundle {
            name: name.to_owned(),
            files: files
                .iter()
                .map(|(path, text)| (PathBuf::from(path), (*text).to_owned()))
                .collect(),
        })
    }

    /// Where a built-in catalog is read from, by its name, from the files embedded at build; none for any other name.
    pub fn resolve(name: &str) -> Option<Origin> {
        match name {
            EAGER | PYTHON_EAGER => Some(Self::bundle(EAGER, FILES)),
            RUST_EAGER => Some(Self::bundle(RUST_EAGER, RUST_FILES)),
            _ => None,
        }
    }
}
