use std::path::Path;

use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

/// The language a catalog judges, and the files it reads: named by their extension.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "lowercase")]
pub enum Language {
    /// `.py`
    #[default]
    Python,
    /// `.rs`
    Rust,
}

impl Language {
    /// Every language e-law reads.
    pub const ALL: [Self; 2] = [Self::Python, Self::Rust];

    /// The extension of its files.
    #[must_use]
    pub fn extension(self) -> &'static str {
        match self {
            Self::Python => "py",
            Self::Rust => "rs",
        }
    }

    /// The language a file is written in, by its extension; none for a file of no language e-law reads.
    #[must_use]
    pub fn of(path: &Path) -> Option<Self> {
        let extension = path.extension()?.to_str()?;
        Self::ALL.into_iter().find(|language| language.extension() == extension)
    }

    /// Whether it is Python, the default a rule omits.
    #[must_use]
    pub fn is_python(&self) -> bool {
        *self == Self::Python
    }

    /// Its name, as a catalog and ast-grep spell it.
    #[must_use]
    pub fn name(self) -> &'static str {
        match self {
            Self::Python => "python",
            Self::Rust => "rust",
        }
    }
}
