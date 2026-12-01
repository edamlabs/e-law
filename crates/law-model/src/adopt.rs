use jiff::civil::Date;
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

use crate::exception::Expiry;
use crate::finding::Finding;
use crate::id::RuleId;
use crate::selector::Selector;
use crate::severity::Severity;

const PRAGMA: &str = "law.pragma";

/// A declared, dated adoption: until its day, the pragma rule and the rules it names report as warnings, so a project
/// wires the check into its pipeline before every pragma is licensed; after it, they are errors again.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(try_from = "AdoptionDocument")]
pub struct Adoption {
    /// The last day the adoption holds.
    #[schemars(with = "String", extend("format" = "date"))]
    pub until: Date,
    /// The rules it softens beside the pragma rule.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub rules: Vec<Selector>,
}

#[derive(Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
struct AdoptionDocument {
    #[schemars(with = "String", extend("format" = "date"))]
    until: Expiry,
    #[serde(default)]
    rules: Vec<Selector>,
}

impl From<AdoptionDocument> for Adoption {
    fn from(document: AdoptionDocument) -> Self {
        Self {
            until: document.until.0,
            rules: document.rules,
        }
    }
}

impl Adoption {
    /// Whether it holds on a day.
    #[must_use]
    pub fn holds(&self, today: Date) -> bool {
        today <= self.until
    }

    /// What a report says of it on a day: the rules it softens while it holds, that it ended once past.
    #[must_use]
    pub fn notice(&self, today: Date) -> String {
        let named: Vec<String> = std::iter::once(PRAGMA.to_owned())
            .chain(self.rules.iter().map(ToString::to_string))
            .collect();
        if self.holds(today) {
            format!(
                "Adoption until {}: {} report as warnings.",
                self.until,
                named.join(", ")
            )
        } else {
            format!(
                "Adoption ended on {}: {} are errors again.",
                self.until,
                named.join(", ")
            )
        }
    }

    /// A finding softened to a warning when the adoption holds and the finding is the pragma rule's or a named rule's.
    pub fn soften(&self, today: Date, pragma: &RuleId, finding: &mut Finding) {
        let named = &finding.rule == pragma
            || self
                .rules
                .iter()
                .any(|selector| selector.chooses(&finding.rule, &finding.tags));
        if self.holds(today) && named {
            finding.severity = Severity::Warning;
        }
    }
}
