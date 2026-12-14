use std::borrow::Cow;
use std::collections::BTreeMap;
use std::ffi::OsStr;
use std::fmt;
use std::path::Path;
use std::str::FromStr;

use schemars::{JsonSchema, Schema, SchemaGenerator, json_schema};
use serde::{Deserialize, Serialize};

use crate::glob::Glob;
use crate::id::RuleId;
use crate::invalid::{Invalid, Refusal};

/// What separates the parts of a dotted name.
const DOT: char = '.';

/// The name of an entity kind: one lowercase word.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(try_from = "String", into = "String")]
pub struct Kind(String);

/// An entity kind: where its modules live, how its entity classes are named, what each holds, what it descends from.
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Profile {
    /// The kind.
    pub kind: Kind,
    /// The paths its modules live at, from the project root.
    pub home: Vec<Glob>,
    /// The ending of an entity class's name; absent, every top-level class of a module in its home is one.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub suffix: Option<String>,
    /// The class an entity class writes among its own direct bases, dotted as its module resolves it or by its bare
    /// name: entities named by what they are, not by a surname (`base: Piece`). Beside a suffix, an entity meets both.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub base: Option<String>,
    /// The methods each entity class has, its own or inherited.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub methods: Vec<String>,
    /// The methods an entity class writes `async def` when it has them, its own or inherited: one it lacks is not asked for.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub coroutines: Vec<String>,
    /// The names each entity class binds in its body, its own or inherited.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub attributes: Vec<String>,
    /// The dotted names one of which an entity class descends from.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub line: Vec<String>,
    /// The dotted names one of which an entity class writes among its own direct bases.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub bases: Vec<String>,
    /// The dotted names none of which an entity class descends from.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub never: Vec<String>,
    /// The numbers a metric reads, by name; a project overrides only these.
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub thresholds: BTreeMap<String, u32>,
    /// The folders its entities are cut into, directly under the kind's layer: the house's default, a project adds
    /// its own (`[profiles.<kind>] categories = [...]`); empty and undeclared, the kind is not judged.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub categories: Vec<String>,
    /// The stems of the companions an entity package of the kind admits beside `<kind>.py`, each meaning `<stem>.py` or
    /// `<stem>/`: a closed list, a project extends it (`[profiles.<kind>] companions = [...]`).
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub companions: Vec<String>,
    /// The companions a family of the kind's entities shares in a folder of its home, read by several of them without
    /// being their `base.py` (`shared: [models, bank]`); empty, a shared companion is the family's base.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub shared: Vec<String>,
    /// The file names owed no mirror (`test_*.py` of a kind of tests that checks the tree, not a module): globs a project
    /// extends (`[profiles.<kind>] exempt = [...]`) for the tests it allows.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub exempt: Vec<String>,
}

/// The values a project overrides in a profile: its thresholds, and the names its entity classes descend from; or,
/// for a kind no catalog declares, the kind itself, by its `home` and its `suffix` or `base`.
#[derive(Debug, Clone, Default, PartialEq, Eq, Hash, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Overrides {
    /// The paths a new kind's modules live at: only a kind no catalog declares has one here.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub home: Vec<Glob>,
    /// The ending of a new kind's entity classes.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub suffix: Option<String>,
    /// The class a new kind's entity classes write among their direct bases.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub base: Option<String>,
    /// The companions a family of the kind shares, beside the profile's own.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub shared: Vec<String>,
    /// Thresholds, by the name the profile declares.
    #[serde(default)]
    pub thresholds: BTreeMap<String, u32>,
    /// The dotted names one of which an entity class descends from, in place of the profile's own `line`: the port a
    /// project names for a kind. Empty, the profile's own stands.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub line: Vec<String>,
    /// The categories the project adds to the profile's own under the kind's layer: a folder outside both is a
    /// finding. The default list is only ever extended, never replaced.
    #[serde(default, alias = "layers", skip_serializing_if = "Vec::is_empty")]
    pub categories: Vec<String>,
    /// The companions the project declares beside the profile's own: the list is closed, and a new member is a
    /// decision of the project's owner, written here. Distinct from the `companions` threshold, a count.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub companions: Vec<String>,
    /// The file names the project exempts from a mirror, beside the profile's own: tests that name no module, allowed
    /// one by one.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub exempt: Vec<String>,
}

/// What a `profile` rule judges of the entity classes of its kinds.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "kebab-case")]
pub enum Aspect {
    /// A module in a home declares at least one entity class.
    Present,
    /// Every top-level class of a module in a home ends with the suffix.
    Surname,
    /// Each entity class has every method of the profile.
    Methods,
    /// Each method of the profile's `coroutines` an entity class has is `async def`.
    Coroutines,
    /// Each entity class binds every attribute of the profile.
    Attributes,
    /// Each entity class descends from one name of the profile's `line`.
    Line,
    /// Each entity class writes one name of the profile's `bases` among its own direct bases.
    Bases,
    /// No entity class descends from a name of the profile's `never`.
    Never,
    /// No entity class writes a name of the profile's `never` among its own direct bases.
    Barred,
    /// A module holds a class named for it: the module's name in `CapWords`, then the suffix. Case is not judged, so an
    /// acronym keeps its capitals (`http.py` holds `HTTPDriver`). A module named for the kind itself (`processor.py`) is
    /// named by its folder: `ocr/processor.py` holds `OCRProcessor`.
    Stem,
}

/// A `profile` check as written: the spec before it is checked.
#[derive(Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Profiled {
    /// The kinds judged.
    #[schemars(length(min = 1))]
    pub kinds: Vec<Kind>,
    /// What is judged.
    pub aspect: Aspect,
    /// A profile that gives no data for the aspect is not a fault: the rule is silent for it, until a project feeds it.
    #[serde(default)]
    pub optional: bool,
    /// The kinds whose stateless classes owe the aspect nothing: a class holds state when its line defines
    /// `__init__`, `__post_init__`, `__enter__` or `__aenter__`, or its body declares a field (an annotation without a
    /// value that is not a `ClassVar`).
    #[serde(default)]
    pub stateless: Vec<Kind>,
}

/// What a `profile` rule judges: one aspect of the entity classes of one or more kinds.
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize, JsonSchema)]
#[serde(try_from = "Profiled")]
pub struct ProfileSpec {
    /// The kinds judged.
    #[schemars(length(min = 1))]
    pub kinds: Vec<Kind>,
    /// What is judged.
    pub aspect: Aspect,
    /// A profile that gives no data for the aspect is not a fault: the rule is silent for it, until a project feeds it
    /// (`[profiles.<kind>] line = [...]` in `law.toml`).
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub optional: bool,
    /// The kinds whose stateless classes owe the aspect nothing.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub stateless: Vec<Kind>,
}

impl Aspect {
    /// The name it is written by.
    #[must_use]
    pub fn name(self) -> &'static str {
        match self {
            Self::Present => "present",
            Self::Surname => "surname",
            Self::Methods => "methods",
            Self::Coroutines => "coroutines",
            Self::Attributes => "attributes",
            Self::Line => "line",
            Self::Bases => "bases",
            Self::Never => "never",
            Self::Barred => "barred",
            Self::Stem => "stem",
        }
    }
}

impl fmt::Display for Aspect {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.name())
    }
}

impl Profile {
    /// Whether a module, by its path from the project root, is one of the kind's: its home holds it, and it is no
    /// declared companion — neither `<stem>.py` nor a module of a `<stem>/` folder.
    #[must_use]
    pub fn houses(&self, path: &Path) -> bool {
        let companion = |part: Option<&OsStr>| {
            part.and_then(OsStr::to_str)
                .is_some_and(|name| self.companions.iter().any(|stem| stem == name))
        };
        self.home.iter().any(|glob| glob.matches(path))
            && !companion(path.file_stem())
            && !companion(path.parent().and_then(Path::file_name))
    }

    /// Whether it names its entities by itself: by a suffix or a base.
    #[must_use]
    pub fn names(&self) -> bool {
        self.suffix.is_some() || self.base.is_some()
    }

    /// Whether a class, by its name and the dotted names of its direct bases as its module writes them, is one of the
    /// kind's entities: it bears the suffix and writes the base, each when the kind declares one. A bare base matches
    /// the last part of a dotted one.
    #[must_use]
    pub fn identifies(&self, name: &str, bases: &[String]) -> bool {
        let writes = |base: &String| {
            bases.iter().any(|written| {
                written == base || (!base.contains(DOT) && written.rsplit(DOT).next() == Some(base.as_str()))
            })
        };
        self.suffix
            .as_ref()
            .is_none_or(|suffix| name.ends_with(suffix.as_str()))
            && self.base.as_ref().is_none_or(writes)
    }

    /// Whether it gives the data an aspect judges: a suffix for `present` and `surname`, a non-empty list otherwise.
    #[must_use]
    pub fn feeds(&self, aspect: Aspect) -> bool {
        match aspect {
            Aspect::Present | Aspect::Surname | Aspect::Stem => self.suffix.is_some(),
            Aspect::Methods => !self.methods.is_empty(),
            Aspect::Coroutines => !self.coroutines.is_empty(),
            Aspect::Attributes => !self.attributes.is_empty(),
            Aspect::Line => !self.line.is_empty(),
            Aspect::Bases => !self.bases.is_empty(),
            Aspect::Never | Aspect::Barred => !self.never.is_empty(),
        }
    }
}

impl Profile {
    /// The profile with the thresholds a project overrides in place of its own, a name it does not declare left, its
    /// `line` in place of the profile's when it names one, and its `categories` and `companions` added to the
    /// profile's: a default list is only ever extended.
    #[must_use]
    pub fn tuned(mut self, overrides: &Overrides) -> Self {
        self.thresholds
            .iter_mut()
            .filter_map(|(name, number)| overrides.thresholds.get(name).map(|over| (number, over)))
            .for_each(|(number, over)| *number = *over);
        if !overrides.line.is_empty() {
            self.line.clone_from(&overrides.line);
        }
        let added: Vec<String> = overrides
            .categories
            .iter()
            .filter(|name| !self.categories.contains(name))
            .cloned()
            .collect();
        self.categories.extend(added);
        let declared: Vec<String> = overrides
            .companions
            .iter()
            .filter(|stem| !self.companions.contains(stem))
            .cloned()
            .collect();
        self.companions.extend(declared);
        let exempt: Vec<String> = overrides
            .exempt
            .iter()
            .filter(|name| !self.exempt.contains(name))
            .cloned()
            .collect();
        self.exempt.extend(exempt);
        let shared: Vec<String> = overrides
            .shared
            .iter()
            .filter(|stem| !self.shared.contains(stem))
            .cloned()
            .collect();
        self.shared.extend(shared);
        self
    }
}

impl Overrides {
    /// The fields a project writes that only a new kind may: the catalog's kind keeps its own home and name.
    #[must_use]
    pub fn declaring(&self) -> Vec<&'static str> {
        [
            (!self.home.is_empty()).then_some("home"),
            self.suffix.is_some().then_some("suffix"),
            self.base.is_some().then_some("base"),
        ]
        .into_iter()
        .flatten()
        .collect()
    }

    /// The profile of a kind no catalog declares, as the project writes it: its home, its suffix or base, and the
    /// lists and thresholds it names.
    #[must_use]
    pub fn declared(&self, kind: Kind) -> Profile {
        Profile {
            kind,
            home: self.home.clone(),
            suffix: self.suffix.clone(),
            base: self.base.clone(),
            methods: Vec::new(),
            coroutines: Vec::new(),
            attributes: Vec::new(),
            line: self.line.clone(),
            bases: Vec::new(),
            never: Vec::new(),
            thresholds: self.thresholds.clone(),
            categories: self.categories.clone(),
            companions: self.companions.clone(),
            shared: self.shared.clone(),
            exempt: self.exempt.clone(),
        }
    }
}

impl TryFrom<Profiled> for ProfileSpec {
    type Error = Invalid;

    fn try_from(profiled: Profiled) -> Result<Self, Self::Error> {
        match profiled {
            Profiled { kinds, .. } if kinds.is_empty() => Err(Invalid::new(
                Refusal::EmptyKinds,
                "a profile check names at least one kind",
            )),
            Profiled {
                kinds,
                aspect,
                optional,
                stateless,
            } => Ok(Self {
                kinds,
                aspect,
                optional,
                stateless,
            }),
        }
    }
}

impl Kind {
    /// The kind as written.
    #[must_use]
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

impl FromStr for Kind {
    type Err = Invalid;

    fn from_str(text: &str) -> Result<Self, Self::Err> {
        RuleId::word(text)
            .then(|| Self(text.to_owned()))
            .ok_or_else(|| Invalid::new(Refusal::BadKind, format!("`{text}` is not one lowercase word")))
    }
}

impl TryFrom<String> for Kind {
    type Error = Invalid;

    fn try_from(text: String) -> Result<Self, Self::Error> {
        text.parse()
    }
}

impl From<Kind> for String {
    fn from(kind: Kind) -> Self {
        kind.0
    }
}

impl fmt::Display for Kind {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0)
    }
}

impl JsonSchema for Kind {
    fn schema_name() -> Cow<'static, str> {
        "Kind".into()
    }

    fn json_schema(_: &mut SchemaGenerator) -> Schema {
        json_schema!({
            "type": "string",
            "pattern": "^[a-z][a-z0-9-]*$",
            "description": "An entity kind: one lowercase word.",
        })
    }
}
