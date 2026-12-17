use std::fmt;
use std::io;
use std::path::{Path, PathBuf};

use law_model::{Aspect, Former, Invalid, Kind, Measure, Rooted, RuleId};

use crate::catalogue::TRACKED;

/// What a profile gives no data for, when a `metric` rule needs it.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum Lacking {
    /// A threshold, by its name.
    #[error("threshold `{0}`")]
    Threshold(String),
}

/// What is wrong with a project profile that declares a kind.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum Misdeclared {
    /// A new kind with nowhere to live.
    #[error("declares a new kind with no `home`")]
    Homeless,
    /// A new kind that names no entity.
    #[error("declares a new kind with neither `suffix` nor `base`")]
    Nameless,
    /// A catalog's kind given a field only a new kind writes.
    #[error("redeclares `{0}` of a catalog's kind")]
    Redeclared(&'static str),
}

/// Why a configuration or a catalogue could not be loaded; every one is collected, never the first alone.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum Fault {
    /// A rule id declared twice.
    #[error("{}: rule `{id}` is already declared in {}", second.display(), first.display())]
    DuplicateRule {
        /// The rule id.
        id: RuleId,
        /// Where it was declared first.
        first: PathBuf,
        /// Where it was declared again.
        second: PathBuf,
    },
    /// A former id claimed by two rules.
    #[error("{}: former id `{id}` of `{second}` is already `{first}`'s", path.display())]
    DuplicateFormer {
        /// The former id.
        id: Former,
        /// The rule that claimed it first.
        first: RuleId,
        /// The rule that claimed it again.
        second: RuleId,
        /// Where the second is declared.
        path: PathBuf,
    },
    /// A profile kind declared twice.
    #[error("{}: profile `{kind}` is already declared in {}", second.display(), first.display())]
    DuplicateProfile {
        /// The kind.
        kind: Kind,
        /// Where it was declared first.
        first: PathBuf,
        /// Where it was declared again.
        second: PathBuf,
    },
    /// Two rules taking the same external diagnostics, with nothing to tell them apart.
    #[error("{}: rules `{first}` and `{second}` both take every {key} diagnostic: nothing tells them apart", path.display())]
    Indistinct {
        /// What both take: the tool and its code or rule name.
        key: String,
        /// The rule declared first.
        first: RuleId,
        /// The rule declared again.
        second: RuleId,
        /// Where the second is declared.
        path: PathBuf,
    },
    /// A kind no loaded profile declares.
    #[error("{}: no profile declares kind `{kind}`", path.display())]
    UnknownKind {
        /// Where the kind is named.
        path: PathBuf,
        /// The kind.
        kind: Kind,
    },
    /// A project profile declaring a kind wrongly.
    #[error("{}: profile `{kind}` {why}", path.display())]
    MisdeclaredKind {
        /// The configuration.
        path: PathBuf,
        /// The kind.
        kind: Kind,
        /// What is wrong.
        why: Misdeclared,
    },
    /// A `profile` rule judging an aspect one of its kinds' profiles gives no data for.
    #[error("{}: rule `{rule}` judges `{aspect}`, which profile `{kind}` gives no data for", path.display())]
    UnfedAspect {
        /// Where the rule is declared.
        path: PathBuf,
        /// The rule.
        rule: RuleId,
        /// The kind whose profile is silent.
        kind: Kind,
        /// The aspect.
        aspect: Aspect,
    },
    /// A `metric` rule measuring what its kind's profile gives no data for.
    #[error("{}: rule `{rule}` measures `{measure}`, which profile `{kind}` gives no {lacking} for", path.display())]
    UnfedMeasure {
        /// Where the rule is declared.
        path: PathBuf,
        /// The rule.
        rule: RuleId,
        /// The kind whose profile is silent.
        kind: Kind,
        /// The measure.
        measure: Measure,
        /// What the profile lacks.
        lacking: Lacking,
    },
    /// A threshold override its profile does not declare.
    #[error("{}: profile `{kind}` declares no threshold `{name}`", path.display())]
    UnknownThreshold {
        /// The configuration naming it.
        path: PathBuf,
        /// The profile's kind.
        kind: Kind,
        /// The threshold's name.
        name: String,
    },
    /// A rule whose engine proves no `files` case, given one.
    #[error("{}: rule `{rule}` runs on `{engine}`, which proves no `files` case", path.display())]
    FilesCase {
        /// Where the rule is declared.
        path: PathBuf,
        /// The rule.
        rule: RuleId,
        /// Its engine.
        engine: &'static str,
    },
    /// A rule on an engine proven by `files` cases, given a `code` case, which proves nothing of it.
    #[error("{}: rule `{rule}` runs on `{engine}`, a {engine} rule is proven by `files` cases, not a `code` case", path.display())]
    CodeCase {
        /// Where the rule is declared.
        path: PathBuf,
        /// The rule.
        rule: RuleId,
        /// Its engine.
        engine: &'static str,
    },
    /// A rule of a catalogue that requires its proof, lacking the cases that give it.
    #[error("{}: rule `{rule}` lacks {lacking}, and its catalogue requires cases", path.display())]
    Unproven {
        /// Where the rule is declared.
        path: PathBuf,
        /// The rule.
        rule: RuleId,
        /// What it lacks, in words.
        lacking: String,
    },
    /// A rule whose engine cannot read its catalog's language.
    #[error("{}: rule `{rule}` runs on {engine}, which reads Python only; a {language} catalog holds pattern, tree, metric and layout rules", path.display())]
    UnreadLanguage {
        /// Where the rule is declared.
        path: PathBuf,
        /// The rule.
        rule: RuleId,
        /// Its engine.
        engine: String,
        /// The catalog's language.
        language: String,
    },
    /// One field of a kind declared both under `[profiles.<kind>]` and under its set's section (`genos`,
    /// `katoptron`): one source only.
    #[error("{}: `{field}` of kind `{kind}` is declared under both [profiles.{kind}] and [{section}]: keep one", path.display())]
    TwoSources {
        /// The configuration file.
        path: PathBuf,
        /// The kind.
        kind: Kind,
        /// The field.
        field: String,
        /// The set's section that names it again.
        section: String,
    },
    /// A `set` tag the catalogue's registry of sets does not hold.
    #[error("{}: {owner} is tagged set `{set}`, which the catalogue's `sets` does not register", path.display())]
    UnknownSet {
        /// Where the tag is written.
        path: PathBuf,
        /// The rule, or the prose, that carries it.
        owner: String,
        /// The set.
        set: String,
    },
    /// A catalog named in the configuration the project does not track.
    #[error(
        "{}: no catalog `{name}`: the project must track it at {TRACKED}/{name}/ (`taxis law sync` lands it)",
        path.display()
    )]
    UnknownCatalogue {
        /// The configuration naming it.
        path: PathBuf,
        /// The name.
        name: String,
    },
    /// A value a validated type refused: a bad id, glob, selector or message, an exception without target.
    #[error("{at}: {invalid}", at = At(path, *line))]
    Invalid {
        /// The file.
        path: PathBuf,
        /// The 1-based line, when known.
        line: Option<u64>,
        /// What was refused.
        invalid: Invalid,
    },
    /// Both `law.toml` and `[tool.law]` in `pyproject.toml` in one directory.
    #[error("{}: two configurations, this and {}", law.display(), pyproject.display())]
    TwoConfigs {
        /// The `law.toml`.
        law: PathBuf,
        /// The `pyproject.toml` holding `[tool.law]`.
        pyproject: PathBuf,
    },
    /// A file that does not decode into its model.
    #[error("{at}: {message}", at = At(path, *line))]
    Parse {
        /// The file.
        path: PathBuf,
        /// The 1-based line, when known.
        line: Option<u64>,
        /// What the decoder said.
        message: String,
    },
    /// A file or directory that could not be read.
    #[error("{}: {message}", path.display())]
    Io {
        /// The file or directory.
        path: PathBuf,
        /// What the system said.
        message: String,
    },
}

struct At<'a>(&'a Path, Option<u64>);

impl fmt::Display for At<'_> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self.1 {
            Some(line) => write!(f, "{}:{line}", self.0.display()),
            None => write!(f, "{}", self.0.display()),
        }
    }
}

impl Fault {
    /// A failed read of a path.
    #[must_use]
    pub fn io(path: &Path, error: &io::Error) -> Self {
        Self::Io {
            path: path.to_owned(),
            message: error.to_string(),
        }
    }

    /// A YAML document that did not decode.
    #[must_use]
    pub fn yaml(path: &Path, error: &serde_saphyr::Error) -> Self {
        let line = error.location().map(|location| location.line());
        match error.without_snippet() {
            serde_saphyr::Error::Message { msg, .. } => Self::decoded(path, line, msg),
            other => Self::decoded(path, line, &other.to_string()),
        }
    }

    /// A TOML document that did not decode.
    #[must_use]
    pub fn toml(path: &Path, text: &str, error: &toml::de::Error) -> Self {
        let line = error.span().and_then(|span| Self::line(text, span.start));
        Self::decoded(path, line, error.message())
    }

    pub(crate) fn line(text: &str, offset: usize) -> Option<u64> {
        text.get(..offset)
            .map(|before| 1 + before.bytes().filter(|&byte| byte == b'\n').count() as u64)
    }

    pub(crate) fn every(first: Self, each: impl Iterator<Item = Self>) -> Vec<Self> {
        std::iter::once(first).chain(each.skip(1)).collect()
    }

    pub(crate) fn decoded(path: &Path, line: Option<u64>, message: &str) -> Self {
        message.parse::<Invalid>().map_or_else(
            |()| Self::Parse {
                path: path.to_owned(),
                line,
                message: message.to_owned(),
            },
            |invalid| Self::Invalid {
                path: path.to_owned(),
                line,
                invalid,
            },
        )
    }
}

impl Fault {
    fn rooted_case(self, root: &Path) -> Self {
        match self {
            Self::FilesCase { path, rule, engine } => Self::FilesCase {
                path: path.rooted(root),
                rule,
                engine,
            },
            Self::CodeCase { path, rule, engine } => Self::CodeCase {
                path: path.rooted(root),
                rule,
                engine,
            },
            Self::Unproven { path, rule, lacking } => Self::Unproven {
                path: path.rooted(root),
                rule,
                lacking,
            },
            Self::UnknownSet { path, owner, set } => Self::UnknownSet {
                path: path.rooted(root),
                owner,
                set,
            },
            Self::TwoSources {
                path,
                kind,
                field,
                section,
            } => Self::TwoSources {
                path: path.rooted(root),
                kind,
                field,
                section,
            },
            Self::UnreadLanguage {
                path,
                rule,
                engine,
                language,
            } => Self::UnreadLanguage {
                path: path.rooted(root),
                rule,
                engine,
                language,
            },
            untouched @ (Self::DuplicateRule { .. }
            | Self::DuplicateFormer { .. }
            | Self::DuplicateProfile { .. }
            | Self::Indistinct { .. }
            | Self::UnknownKind { .. }
            | Self::MisdeclaredKind { .. }
            | Self::UnfedAspect { .. }
            | Self::UnfedMeasure { .. }
            | Self::UnknownThreshold { .. }
            | Self::UnknownCatalogue { .. }
            | Self::Invalid { .. }
            | Self::TwoConfigs { .. }
            | Self::Parse { .. }
            | Self::Io { .. }) => untouched,
        }
    }
}

impl Rooted for Fault {
    fn rooted(self, root: &Path) -> Self {
        match self {
            Self::DuplicateRule { id, first, second } => Self::DuplicateRule {
                id,
                first: first.rooted(root),
                second: second.rooted(root),
            },
            Self::DuplicateFormer {
                id,
                first,
                second,
                path,
            } => Self::DuplicateFormer {
                id,
                first,
                second,
                path: path.rooted(root),
            },
            Self::DuplicateProfile { kind, first, second } => Self::DuplicateProfile {
                kind,
                first: first.rooted(root),
                second: second.rooted(root),
            },
            Self::Indistinct {
                key,
                first,
                second,
                path,
            } => Self::Indistinct {
                key,
                first,
                second,
                path: path.rooted(root),
            },
            Self::UnknownKind { path, kind } => Self::UnknownKind {
                path: path.rooted(root),
                kind,
            },
            Self::MisdeclaredKind { path, kind, why } => Self::MisdeclaredKind {
                path: path.rooted(root),
                kind,
                why,
            },
            Self::UnfedAspect {
                path,
                rule,
                kind,
                aspect,
            } => Self::UnfedAspect {
                path: path.rooted(root),
                rule,
                kind,
                aspect,
            },
            Self::UnfedMeasure {
                path,
                rule,
                kind,
                measure,
                lacking,
            } => Self::UnfedMeasure {
                path: path.rooted(root),
                rule,
                kind,
                measure,
                lacking,
            },
            Self::UnknownThreshold { path, kind, name } => Self::UnknownThreshold {
                path: path.rooted(root),
                kind,
                name,
            },
            case @ (Self::FilesCase { .. }
            | Self::CodeCase { .. }
            | Self::Unproven { .. }
            | Self::UnknownSet { .. }
            | Self::TwoSources { .. }
            | Self::UnreadLanguage { .. }) => case.rooted_case(root),
            Self::UnknownCatalogue { path, name } => Self::UnknownCatalogue {
                path: path.rooted(root),
                name,
            },
            Self::Invalid { path, line, invalid } => Self::Invalid {
                path: path.rooted(root),
                line,
                invalid,
            },
            Self::TwoConfigs { law, pyproject } => Self::TwoConfigs {
                law: law.rooted(root),
                pyproject: pyproject.rooted(root),
            },
            Self::Parse { path, line, message } => Self::Parse {
                path: path.rooted(root),
                line,
                message,
            },
            Self::Io { path, message } => Self::Io {
                path: path.rooted(root),
                message,
            },
        }
    }
}
