use std::borrow::Cow;
use std::collections::BTreeMap;
use std::fmt;
use std::path::{Path, PathBuf};

use law_model::{
    Adoption, Category, Entities, Exception, Glob, Ignores, Kind, Layout, Level, Overrides, RuleId, Selector,
};
use schemars::{JsonSchema, Schema, SchemaGenerator, json_schema};
use serde::{Deserialize, Serialize};

use crate::fault::Fault;

/// The file name of a project's own configuration.
pub(crate) const LAW: &str = "law.toml";
/// The file name of a Python project's manifest, whose `[tool.law]` is a configuration.
pub(crate) const PYPROJECT: &str = "pyproject.toml";
/// The threshold a GENOS tree's cap is.
const CAP: &str = "cap";

/// A catalogue to load: a name of the project's tracked catalogs (`.law/catalog/<name>/`), or a directory.
///
/// A name is one lowercase word (`findr`) or a language and a word (`rust/eager`); anything else is a path, from the
/// project root or absolute. A directory that would read as a name takes a `./` or a trailing `/`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(from = "String", into = "String")]
pub enum Source {
    /// A catalogue the project tracks, by name.
    Name(String),
    /// A catalogue directory.
    Dir(PathBuf),
}

/// A project's configuration: `law.toml`, or `[tool.law]` in `pyproject.toml`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Config {
    /// The software category the project declares: `application` (the default) or `library`; a rule scoped to
    /// other categories does not judge it.
    #[serde(default)]
    pub category: Category,
    /// The directories checked, from the project root.
    #[serde(default = "Config::here")]
    pub roots: Vec<PathBuf>,
    /// The catalogs loaded, in order; a later one extends the earlier. `catalogues` is its former name.
    #[serde(default, alias = "catalogues")]
    pub catalog: Vec<Source>,
    /// The rules selected.
    #[serde(default = "Config::all")]
    pub select: Vec<Selector>,
    /// The rules ignored; ignoring wins over selecting.
    #[serde(default)]
    pub ignore: Vec<Selector>,
    /// A separate exceptions file, from the project root: the former form, still read; the exceptions live in the
    /// configuration itself (`exception`).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub exceptions: Option<PathBuf>,
    /// The places a rule may break, declared in the configuration itself: `[[exception]]` in `law.toml`,
    /// `[[tool.law.exception]]` in `pyproject.toml` — one syntax for both.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub exception: Vec<Exception>,
    /// Per profile kind, the values overridden.
    #[serde(default)]
    pub profiles: BTreeMap<Kind, Overrides>,
    /// Each rule's level as the project sets it, by selector, as ty's `[tool.ty.rules]`: `"ignore"`, `"warn"`,
    /// `"error"`.
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub rules: BTreeMap<String, Level>,
    /// `rules` read: each key as a selector, at load.
    #[serde(skip)]
    #[schemars(skip)]
    pub levels: Vec<(Selector, Level)>,
    /// The rules silenced file by file, as ruff's `per-file-ignores`: a glob from the project root, and the selectors
    /// of the rules none of whose findings there is reported.
    #[serde(default, rename = "per-file-ignores", skip_serializing_if = "BTreeMap::is_empty")]
    pub per_file_ignores: BTreeMap<String, Vec<String>>,
    /// `per-file-ignores` read: each glob and selector parsed, at load.
    #[serde(skip)]
    #[schemars(skip)]
    pub ignores: Ignores,
    /// A declared, dated adoption: until its day, `law.pragma` and the rules it names report as warnings.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub adopt: Option<Adoption>,
    /// The seal of the exceptions: when set, `law check` demands an SSH signature, by an allowed signer, of the
    /// exceptions and the pragma counts (`law seal canonical`).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub seal: Option<Seal>,
    /// The entities the owner approved, signed with the exceptions: `natures.entity-declared` finds every entity
    /// (a class bearing a nature's surname, a folder of a layer) not listed here, and every entry that names none.
    #[serde(default, skip_serializing_if = "Entities::is_empty")]
    pub entities: Entities,
    /// The shape of the crates the project names: their top-level modules and the imports between them, judged by the
    /// `layout` rules.
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub layout: BTreeMap<String, Layout>,
    /// GENOS — the trees cut by a closed list of categories, each with what the project adds and its cap; a view
    /// over the kind's profile, folded into `profiles` at load.
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub genos: BTreeMap<Genos, GenosTree>,
    /// KATOPTRON — the trees cut by the entity they serve, each with the names it allows beyond the mirrored
    /// entities; a view over the kind's profile, folded into `profiles` at load.
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub katoptron: BTreeMap<Katoptron, KatoptronTree>,
}

/// Where the seal of the exceptions is kept: `[seal]` in `law.toml`, `[tool.law.seal]` in `pyproject.toml`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Seal {
    /// An OpenSSH `allowed_signers` file, from the project root: who may sign.
    pub signers: PathBuf,
    /// The SSH signature file, from the project root, as `ssh-keygen -Y sign` writes it.
    pub signature: PathBuf,
    /// The namespace the signature is made under (`ssh-keygen -n`).
    #[serde(default = "Seal::namespace")]
    pub namespace: String,
}

impl Seal {
    fn namespace() -> String {
        "law-exceptions".to_owned()
    }
}

/// A GENOS tree: one cut by a declared, closed list of categories.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "lowercase")]
pub enum Genos {
    /// `providers/drivers/`.
    Drivers,
    /// `providers/adapters/`.
    Adapters,
    /// `ops/`.
    Ops,
}

/// A KATOPTRON tree: one cut by the entity it serves.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "lowercase")]
pub enum Katoptron {
    /// `models/`.
    Models,
    /// `ports/`.
    Ports,
    /// `api/lifespan/`.
    Lifespan,
}

/// What a project declares of a GENOS tree.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct GenosTree {
    /// The most categories the tree may hold, the house's and the project's together.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub cap: Option<u32>,
    /// The categories the project adds to the house's.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub categories: Vec<String>,
}

/// What a project declares of a KATOPTRON tree.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct KatoptronTree {
    /// The names allowed beyond the mirrored entities.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub extra: Vec<String>,
}

impl Genos {
    fn kind(self) -> &'static str {
        match self {
            Self::Drivers => "driver",
            Self::Adapters => "adapter",
            Self::Ops => "op",
        }
    }

    fn section(self) -> &'static str {
        match self {
            Self::Drivers => "genos.drivers",
            Self::Adapters => "genos.adapters",
            Self::Ops => "genos.ops",
        }
    }
}

impl Katoptron {
    fn kind(self) -> &'static str {
        match self {
            Self::Models => "model",
            Self::Ports => "port",
            Self::Lifespan => "lifespan",
        }
    }

    fn section(self) -> &'static str {
        match self {
            Self::Models => "katoptron.models",
            Self::Ports => "katoptron.ports",
            Self::Lifespan => "katoptron.lifespan",
        }
    }
}

#[derive(Deserialize)]
struct Pyproject {
    #[serde(default)]
    tool: Option<Tool>,
}

#[derive(Deserialize)]
struct Tool {
    #[serde(default)]
    law: Option<Config>,
}

impl Config {
    fn here() -> Vec<PathBuf> {
        vec![PathBuf::from(".")]
    }

    fn all() -> Vec<Selector> {
        vec![Selector::All]
    }

    /// The configuration a file holds: `[tool.law]` when it is a `pyproject.toml`, the whole file otherwise.
    ///
    /// # Errors
    /// When the text does not decode into a configuration.
    pub fn parse(text: &str, path: &Path) -> Result<Option<Self>, Fault> {
        let config = match path.file_name().and_then(|name| name.to_str()) {
            Some(PYPROJECT) => toml::from_str::<Pyproject>(text)
                .map(|pyproject| pyproject.tool.and_then(|tool| tool.law))
                .map_err(|error| Fault::toml(path, text, &error)),
            _ => toml::from_str(text)
                .map(Some)
                .map_err(|error| Fault::toml(path, text, &error)),
        }?;
        config.map(|config| config.folded(path)).transpose()
    }

    /// The sets' sections folded into the profiles they view: a GENOS tree's categories and cap, a KATOPTRON tree's
    /// extra names; a field the kind's own `[profiles.<kind>]` names too is refused.
    fn folded(mut self, path: &Path) -> Result<Self, Fault> {
        let invalid = |invalid| Fault::Invalid {
            path: path.to_owned(),
            line: None,
            invalid,
        };
        self.ignores = Ignores(
            self.per_file_ignores
                .iter()
                .map(|(glob, selectors)| {
                    let glob = glob.parse::<Glob>().map_err(invalid)?;
                    let selectors = selectors
                        .iter()
                        .map(|selector| selector.parse::<Selector>().map_err(invalid))
                        .collect::<Result<Vec<_>, _>>()?;
                    Ok((glob, selectors))
                })
                .collect::<Result<_, Fault>>()?,
        );
        self.levels = self
            .rules
            .iter()
            .map(|(key, level)| {
                key.parse::<Selector>()
                    .map(|selector| (selector, *level))
                    .map_err(|invalid| Fault::Invalid {
                        path: path.to_owned(),
                        line: None,
                        invalid,
                    })
            })
            .collect::<Result<_, _>>()?;
        let two = |kind: &Kind, field: &str, section: &str| Fault::TwoSources {
            path: path.to_owned(),
            kind: kind.clone(),
            field: field.to_owned(),
            section: section.to_owned(),
        };
        for (tree, declared) in std::mem::take(&mut self.genos) {
            let kind = Kind::try_from(tree.kind().to_owned()).map_err(|invalid| Fault::Invalid {
                path: path.to_owned(),
                line: None,
                invalid,
            })?;
            let over = self.profiles.entry(kind.clone()).or_default();
            if !declared.categories.is_empty() {
                if !over.categories.is_empty() {
                    return Err(two(&kind, "categories", tree.section()));
                }
                over.categories = declared.categories;
            }
            if let Some(cap) = declared.cap {
                if over.thresholds.contains_key(CAP) {
                    return Err(two(&kind, CAP, tree.section()));
                }
                over.thresholds.insert(CAP.to_owned(), cap);
            }
        }
        for (tree, declared) in std::mem::take(&mut self.katoptron) {
            let kind = Kind::try_from(tree.kind().to_owned()).map_err(|invalid| Fault::Invalid {
                path: path.to_owned(),
                line: None,
                invalid,
            })?;
            let over = self.profiles.entry(kind.clone()).or_default();
            if !declared.extra.is_empty() {
                if !over.categories.is_empty() {
                    return Err(two(&kind, "categories", tree.section()));
                }
                over.categories = declared.extra;
            }
        }
        Ok(self)
    }
}

impl Default for Config {
    fn default() -> Self {
        Self {
            category: Category::default(),
            roots: Self::here(),
            catalog: Vec::new(),
            select: Self::all(),
            ignore: Vec::new(),
            exceptions: None,
            exception: Vec::new(),
            profiles: BTreeMap::new(),
            adopt: None,
            seal: None,
            entities: Entities::default(),
            layout: BTreeMap::new(),
            rules: BTreeMap::new(),
            per_file_ignores: BTreeMap::new(),
            ignores: Ignores::default(),
            levels: Vec::new(),
            genos: BTreeMap::new(),
            katoptron: BTreeMap::new(),
        }
    }
}

impl From<String> for Source {
    fn from(text: String) -> Self {
        let languaged = text.split_once('/').is_some_and(|(language, name)| {
            law_model::Language::ALL.iter().any(|known| known.name() == language) && RuleId::word(name)
        });
        if RuleId::word(&text) || languaged {
            Self::Name(text)
        } else {
            Self::Dir(PathBuf::from(text))
        }
    }
}

impl From<Source> for String {
    fn from(source: Source) -> Self {
        source.to_string()
    }
}

impl fmt::Display for Source {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Name(name) => f.write_str(name),
            Self::Dir(dir) => {
                let text = dir.to_string_lossy();
                let slash = if RuleId::word(&text) { "/" } else { "" };
                write!(f, "{text}{slash}")
            }
        }
    }
}

impl JsonSchema for Source {
    fn schema_name() -> Cow<'static, str> {
        "Source".into()
    }

    fn json_schema(_: &mut SchemaGenerator) -> Schema {
        json_schema!({
            "type": "string",
            "minLength": 1,
            "description": "A tracked catalog's name (one lowercase word, or a language and a word: `rust/eager`; the directory `.law/catalog/<name>/`), or a directory path.",
        })
    }
}
