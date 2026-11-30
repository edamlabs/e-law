use std::path::{Path, PathBuf};

use ast_grep_language::{LanguageExt, SupportLang};

use crate::outline::Outline;

const PYTHON: &str = "py";

/// A provider's brand: the entity of a capability folder is the brand, one file of its own (`ground.py` holding
/// `GroundCommandDriver`) or one package (`ground/driver.py`), never a module named for what every brand is.
pub(crate) struct Brand;

/// A brand found in a directory: its package folder, whether or not it has one yet, and its file when it is not one.
pub(crate) struct Found {
    pub(crate) folder: PathBuf,
    pub(crate) file: Option<PathBuf>,
}

impl Brand {
    /// A name as one word to compare: no underscores, no capitals.
    fn flat(text: &str) -> String {
        text.chars()
            .filter(|letter| *letter != '_')
            .flat_map(char::to_lowercase)
            .collect()
    }

    /// The classes a module's text writes at its top level.
    pub(crate) fn classes(path: &Path, text: &str) -> Vec<String> {
        let tree = SupportLang::Python.ast_grep(text);
        Outline::new(path, &tree.root()).classes.into_keys().collect()
    }

    /// Whether a module named `stem` in a directory named `dir` is a brand's file: a class ending in `suffix` opens
    /// with the module's name. The module that bears its directory's name, or its kind's, is the entity of a package,
    /// never a brand beside others.
    pub(crate) fn file(dir: &str, stem: &str, classes: &[String], suffix: &str) -> bool {
        let opening = Self::flat(stem);
        stem != dir
            && opening != Self::flat(suffix)
            && classes
                .iter()
                .any(|class| class.ends_with(suffix) && Self::flat(class).starts_with(&opening))
    }

    /// The module that names a package's entity: `driver.py` for a `Driver`.
    pub(crate) fn module(suffix: &str) -> String {
        format!("{}.{PYTHON}", suffix.to_lowercase())
    }
}

impl Found {
    /// Whether a module is this brand's, its file or inside its folder.
    pub(crate) fn owns(&self, path: &Path) -> bool {
        self.file.as_deref() == Some(path) || path.starts_with(&self.folder)
    }
}
