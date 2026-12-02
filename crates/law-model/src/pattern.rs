use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use serde_json::Value;

/// A fix that renames the class a finding is at: the name with a suffix added, written wherever the project names it.
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Rename {
    /// What the new name adds to the end of the old one.
    pub suffix: String,
}

/// An ast-grep rule in ast-grep's own grammar, carried verbatim and validated by the engine at load.
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct PatternSpec {
    /// The ast-grep rule.
    pub rule: Value,
    /// The constraints on its metavariables.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub constraints: Option<Value>,
    /// The utility rules it refers to.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub utils: Option<Value>,
    /// The transforms of its metavariables.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub transform: Option<Value>,
    /// The ast-grep fix.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub fix: Option<Value>,
    /// The names the fix writes that the file must import, each as `module.Name`: a fix that writes one the file does
    /// not bind yet adds `from module import Name` to the file's leading imports.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub imports: Vec<String>,
    /// The class rename that is the fix, in place of an ast-grep `fix`: the finding must be at a top-level class, and
    /// the class takes its old name with the suffix added in its own module and in every module that imports it —
    /// import statements, attribute chains, annotations, strings that are its dotted path and `__all__` entries. An
    /// `as` alias is kept and only the imported name is rewritten. Refused, with the finding left as it is, where the
    /// new name is already in use in any of those modules, an importer takes the module by `*`, or one imports it
    /// relatively.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub rename: Option<Rename>,
}
