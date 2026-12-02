use std::collections::BTreeMap;

use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

use crate::code::Code;
use crate::expression::Expression;
use crate::pattern::PatternSpec;
use crate::setting::Setting;

const EQUALS: &str = " = ";

/// A fix e-law writes where ruff's cannot: what it does to the place a diagnostic of the rule stands on.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "kebab-case")]
pub enum RuffRemedy {
    /// A relative import written absolute: the dotted name of the file under its source root, the dots climbed. Ruff
    /// does it only inside a regular package, which a namespace tree never holds.
    Absolute,
}

/// A ruff rule, by its code; `message` splits one code among several rules by what ruff says; `settings` are the
/// options it runs ruff with.
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct RuffSpec {
    /// The ruff code.
    pub code: Code,
    /// The expression found in ruff's message of the diagnostics this rule takes; absent, it takes every diagnostic
    /// of its code that no sibling with a `message` takes.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub message: Option<Expression>,
    /// The ruff options this rule runs with, by their dotted key (`lint.flake8-tidy-imports.banned-api`): each one
    /// replaces whatever the project sets for that key, as ruff's `--config` does. Rules whose settings differ run in
    /// separate ruff processes.
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub settings: BTreeMap<String, Setting>,
    /// Whether ruff's own message follows the rule's, after a colon; absent, the rule's message stands alone. Kept
    /// where ruff names a fact the rule's cannot (the argument, the rewrite), left out where it only repeats it.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub detail: bool,
    /// The fix e-law writes in place of ruff's; a rule that names one promises a `safe` or `unsafe` fix.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub remedy: Option<RuffRemedy>,
    /// What ruff cannot spare: a diagnostic that starts inside a node this ast-grep rule matches is no finding of the
    /// rule. Only the spec's `rule`, `constraints` and `utils` are read; its fix is ignored.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub exempt: Option<PatternSpec>,
}

impl RuffSpec {
    /// The `--config` arguments its settings make, one per key, in key order: `<key> = <value>`.
    #[must_use]
    pub fn overrides(&self) -> Vec<String> {
        self.settings
            .iter()
            .map(|(key, value)| format!("{key}{EQUALS}{}", value.toml()))
            .collect()
    }
}
