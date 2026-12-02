use std::borrow::Cow;
use std::fmt;
use std::str::FromStr;

use schemars::{JsonSchema, Schema, SchemaGenerator, json_schema};
use serde::{Deserialize, Serialize};

use crate::expression::Expression;
use crate::glob::Glob;
use crate::invalid::{Invalid, Refusal};

const DIR: &str = "{Dir}";
const STEM: &str = "{Stem}";
const RAW_DIR: &str = "{dir}";
const RAW_STEM: &str = "{stem}";
const SINGLE: &str = "{Single}";
const PLACEHOLDERS: [&str; 5] = ["Dir", "Stem", "dir", "stem", "Single"];

/// A name glob where `{Dir}` and `{Stem}` stand for the module's directory and stem in `PascalCase`, `{Single}` for the
/// stem in the singular, and `{dir}` and `{stem}` for them as they are named on disk.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(try_from = "String", into = "String")]
pub struct Template(String);

/// The classes a module may define.
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Classes {
    /// Exactly how many; absent, any number.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub count: Option<u32>,
    /// How each is named.
    #[serde(default = "Template::any")]
    pub name: Template,
    /// The glob at least one base's bare name must match; absent, any bases.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub bases: Option<Glob>,
}

/// The top-level functions a module may define.
#[derive(Debug, Clone, Default, PartialEq, Eq, Hash, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Functions {
    /// At most how many; absent, any number.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub max: Option<u32>,
    /// Whether every one must be `async`.
    #[serde(default)]
    pub asynchronous: bool,
    /// How each is named.
    #[serde(default = "Template::any")]
    pub name: Template,
}

/// The top-level assignments a module may hold.
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Constants {
    /// At most how many; absent, any number.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub max: Option<u32>,
    /// The expression each annotation must match, an assignment with none being the empty text; absent, any.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub annotation: Option<Expression>,
    /// Whether a string literal may appear in their values.
    #[serde(default = "Constants::allowed")]
    pub literals: bool,
    /// Whether each one sits above the first class or function, but one whose value reads a definition above it, or a
    /// constant that stays so.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub top: bool,
}

/// Private and public methods under their headers, split by a rule: judged in a class that has both.
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Split {
    /// The comment line over the private methods.
    pub private: String,
    /// The comment line over the public methods.
    pub public: String,
    /// The comment line between the two sections.
    pub rule: String,
}

/// Public methods under their header: judged in a class with no private method and so many publics at least.
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Alone {
    /// The comment line over the public methods.
    pub public: String,
    /// The fewest public methods, by distinct name, that call for the header.
    pub least: u32,
}

/// What the body of every class in scope holds, in order.
#[derive(Debug, Clone, Default, PartialEq, Eq, Hash, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Body {
    /// Whether each attribute sits above the first method, but one whose value reads a method above it.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub top: bool,
    /// The methods that open a body before its sections, and belong to none: the constructors.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub preamble: Vec<String>,
    /// The sections of a class with private and public methods.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub split: Option<Split>,
    /// The section of a class with public methods only.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub alone: Option<Alone>,
}

/// What the top level of every module in scope holds.
#[derive(Debug, Clone, Default, PartialEq, Eq, Hash, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct ShapeSpec {
    /// Its classes.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub classes: Option<Classes>,
    /// Its functions.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub functions: Option<Functions>,
    /// Its constants.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub constants: Option<Constants>,
    /// The bodies of its classes, nested ones included.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub body: Option<Body>,
}

impl ShapeSpec {
    /// Whether the shape writes a fix: it orders what it finds out of place.
    #[must_use]
    pub fn orders(&self) -> bool {
        self.constants.as_ref().is_some_and(|constants| constants.top)
            || self
                .body
                .as_ref()
                .is_some_and(|body| body.top || body.split.is_some() || body.alone.is_some())
    }
}

impl Template {
    fn any() -> Self {
        Self("*".to_owned())
    }

    fn pascal(name: &str) -> String {
        name.split('_')
            .flat_map(|part| {
                let mut chars = part.chars();
                chars
                    .next()
                    .into_iter()
                    .flat_map(char::to_uppercase)
                    .chain(chars.flat_map(char::to_lowercase))
            })
            .collect()
    }

    fn unknown(text: &str) -> Option<&str> {
        text.split('{')
            .skip(1)
            .filter_map(|part| part.split_once('}').map(|(word, _)| word))
            .find(|word| {
                !word.is_empty()
                    && word.chars().all(|char| char.is_alphanumeric() || char == '_')
                    && !PLACEHOLDERS.contains(word)
            })
    }

    /// The template as text for a module in a directory and with a stem, as they are named on disk, both read as
    /// `PascalCase`.
    #[must_use]
    pub fn spelled(&self, dir: &str, stem: &str) -> String {
        self.0
            .replace(RAW_DIR, dir)
            .replace(RAW_STEM, stem)
            .replace(DIR, &Self::pascal(dir))
            .replace(SINGLE, &Self::single(&Self::pascal(stem)))
            .replace(STEM, &Self::pascal(stem))
    }

    /// The glob for a module in a directory and with a stem, both already in `PascalCase`.
    ///
    /// # Errors
    /// When the directory or the stem breaks the glob.
    pub fn fill(&self, dir: &str, stem: &str) -> Result<Glob, Invalid> {
        self.0
            .replace(DIR, dir)
            .replace(SINGLE, &Self::single(stem))
            .replace(STEM, stem)
            .parse()
    }

    /// A `PascalCase` word in the singular: `Wrappers` → `Wrapper`, `Registries` → `Registry`; a word that is no plural
    /// stays as it is.
    fn single(word: &str) -> String {
        word.strip_suffix("ies").map_or_else(
            || word.strip_suffix('s').unwrap_or(word).to_owned(),
            |stem| format!("{stem}y"),
        )
    }

    /// The glob for a module in a directory and with a stem, as they are named on disk: both read as `PascalCase`.
    ///
    /// # Errors
    /// When the directory or the stem breaks the glob.
    pub fn of(&self, dir: &str, stem: &str) -> Result<Glob, Invalid> {
        Self(self.0.replace(RAW_DIR, dir).replace(RAW_STEM, stem)).fill(&Self::pascal(dir), &Self::pascal(stem))
    }

    /// The template as written.
    #[must_use]
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

impl FromStr for Template {
    type Err = Invalid;

    fn from_str(text: &str) -> Result<Self, Self::Err> {
        if text.is_empty() {
            return Err(Invalid::new(Refusal::BadTemplate, "a template is not empty"));
        }
        if let Some(word) = Self::unknown(text) {
            return Err(Invalid::new(
                Refusal::BadTemplate,
                format!(
                    "`{text}`: unknown placeholder `{{{word}}}`, only {DIR}, {STEM}, {SINGLE}, {RAW_DIR} and {RAW_STEM}"
                ),
            ));
        }
        Self(text.replace(RAW_DIR, "dir").replace(RAW_STEM, "stem"))
            .fill("Dir", "Stem")
            .map(|_| Self(text.to_owned()))
            .map_err(|invalid| Invalid::new(Refusal::BadTemplate, invalid.detail))
    }
}

impl Default for Template {
    fn default() -> Self {
        Self::any()
    }
}

impl TryFrom<String> for Template {
    type Error = Invalid;

    fn try_from(text: String) -> Result<Self, Self::Error> {
        text.parse()
    }
}

impl From<Template> for String {
    fn from(template: Template) -> Self {
        template.0
    }
}

impl fmt::Display for Template {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0)
    }
}

impl JsonSchema for Template {
    fn schema_name() -> Cow<'static, str> {
        "Template".into()
    }

    fn json_schema(_: &mut SchemaGenerator) -> Schema {
        json_schema!({
            "type": "string",
            "minLength": 1,
            "description": "A name glob; {Dir} and {Stem} stand for the module's directory and stem in PascalCase, {dir} and {stem} for them as named on disk.",
        })
    }
}

impl Constants {
    fn allowed() -> bool {
        true
    }
}
