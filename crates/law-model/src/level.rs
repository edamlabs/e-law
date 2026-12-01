use std::collections::BTreeMap;

use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

use crate::id::RuleId;
use crate::selector::Selector;
use crate::severity::Severity;
use crate::tags::Tags;

/// What a project makes of a rule, as ty's `[tool.ty.rules]`: not run, a warning, or an error.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "lowercase")]
pub enum Level {
    /// The rule is not run.
    Ignore,
    /// Its findings are warnings.
    Warn,
    /// Its findings are errors.
    Error,
}

/// The levels a project sets: its configuration's `[rules]`, and the command line's `--error`/`--warn`, which win.
/// Among the selectors that choose a rule, the most specific sets it — an id over an id glob over a tag over `ALL`
/// — and at equal rank the more severe.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Levels {
    /// The configuration's.
    pub config: Vec<(Selector, Level)>,
    /// The command line's, in the order given.
    pub given: Vec<(Selector, Level)>,
}

impl Level {
    /// The severity a finding takes at this level; none for a rule not run.
    #[must_use]
    pub fn severity(self) -> Option<Severity> {
        match self {
            Self::Ignore => None,
            Self::Warn => Some(Severity::Warning),
            Self::Error => Some(Severity::Error),
        }
    }
}

impl Levels {
    fn rank(selector: &Selector) -> u8 {
        match selector {
            Selector::All => 0,
            Selector::Tag { .. } => 1,
            Selector::Glob(_) => 2,
            Selector::Id(_) => 3,
        }
    }

    fn best<'a>(levels: impl Iterator<Item = (&'a Selector, &'a Level)>, id: &RuleId, tags: &Tags) -> Option<Level> {
        levels
            .filter(|(selector, _)| selector.chooses(id, tags))
            .max_by_key(|(selector, level)| (Self::rank(selector), **level))
            .map(|(_, level)| *level)
    }

    /// The level set for a rule of this id and these tags; none when nothing sets it.
    #[must_use]
    pub fn of(&self, id: &RuleId, tags: &Tags) -> Option<Level> {
        Self::best(self.given.iter().map(|(selector, level)| (selector, level)), id, tags)
            .or_else(|| Self::best(self.config.iter().map(|(selector, level)| (selector, level)), id, tags))
    }

    /// Every level set, the command line's over the configuration's, by selector.
    #[must_use]
    pub fn listed(&self) -> BTreeMap<String, Level> {
        self.config
            .iter()
            .chain(&self.given)
            .map(|(selector, level)| (selector.to_string(), *level))
            .collect()
    }
}
