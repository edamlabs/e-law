use law_model::{Invalid, RuleId, Severity, Tags};

use crate::engine::Author;

/// The rules the engine itself holds, outside every catalogue; selected and ignored like any rule.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Reserved {
    /// An inline `law: ignore` pragma, or the former `ast-grep-ignore`.
    Pragma,
    /// An exception past its expiry date.
    Expired,
    /// An exception that silenced nothing in a whole-tree run, or whose rule never looks at its path.
    Unused,
    /// An exception that is no licence: a placeholder for a reason, or an entry written twice.
    Invalid,
    /// A `law: ignore` pragma on a line its rule would not flag.
    Dead,
    /// Exceptions and pragmas whose seal, the owner's signature, is missing, forged or outdated.
    Sealed,
}

/// A reserved rule, ready to sign findings.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ReservedRule {
    id: RuleId,
    message: &'static str,
    tags: Tags,
}

impl Reserved {
    fn id(self) -> &'static str {
        match self {
            Self::Pragma => "law.pragma",
            Self::Expired => "law.exception-expired",
            Self::Unused => "law.exception-unused",
            Self::Invalid => "law.exception-invalid",
            Self::Dead => "law.pragma-dead",
            Self::Sealed => "law.exception-sealed",
        }
    }

    fn message(self) -> &'static str {
        match self {
            Self::Pragma => "silenced inline: register an exception instead",
            Self::Expired => "the exception has expired: renew it or remove it",
            Self::Unused => "the exception silences nothing: remove it",
            Self::Invalid => "the exception is no licence: give it a real reason, once",
            Self::Dead => "the pragma silences nothing, its rule would not flag the line: remove it",
            Self::Sealed => "the exceptions and pragmas are not sealed by their owner",
        }
    }

    /// The rule, its id validated.
    ///
    /// # Errors
    /// Never for the ids written here; typed so a bad edit fails loudly.
    pub fn rule(self) -> Result<ReservedRule, Invalid> {
        Ok(ReservedRule {
            id: self.id().parse()?,
            message: self.message(),
            tags: Tags::default(),
        })
    }
}

impl Author for ReservedRule {
    fn id(&self) -> &RuleId {
        &self.id
    }

    fn message(&self) -> &str {
        self.message
    }

    fn severity(&self) -> Severity {
        Severity::Error
    }

    fn tags(&self) -> &Tags {
        &self.tags
    }
}
