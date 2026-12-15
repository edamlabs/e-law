use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};

use globset::Glob;
use law_config::{Loaded, Seal};
use law_model::{Entities, Exception};
use ssh_key::{HashAlg, PublicKey, SshSig};
use thiserror::Error;

use crate::pragma::Pragma;

const HEADER: &str = "law-exceptions/1";
const BARE: &str = "*";
const NAMESPACES: &str = "namespaces";
const KEY_TYPES: [&str; 3] = ["ssh-", "ecdsa-", "sk-"];
const QUOTE: char = '"';

/// Why a seal does not hold.
#[derive(Debug, Error)]
pub enum Refusal {
    /// There is no signature file.
    #[error("no signature at {0}")]
    Missing(PathBuf),
    /// The signature file is not an SSH signature.
    #[error("{0} is not an SSH signature")]
    Malformed(PathBuf),
    /// The signature was made under another namespace.
    #[error("the signature is of namespace `{found}`, not `{wanted}`")]
    Namespace {
        /// The namespace it carries.
        found: String,
        /// The namespace the seal demands.
        wanted: String,
    },
    /// There is no allowed signers file.
    #[error("no allowed signers at {0}")]
    NoSigners(PathBuf),
    /// The key that signed is not an allowed signer's of the namespace.
    #[error("no allowed signer holds the key {0}")]
    Unknown(String),
    /// The signature does not verify for the canonical text.
    #[error("the signature does not verify for the current exceptions and pragmas: they changed since it was signed")]
    Drift,
}

/// The seal of a project's exceptions: what is signed, and who may sign it.
#[derive(Debug, Clone)]
pub struct Sealer {
    root: PathBuf,
    file: PathBuf,
    spec: Option<Seal>,
    exceptions: Vec<Exception>,
    entities: Entities,
}

impl Sealer {
    /// A string as the canonical text writes it: quoted, escaped as JSON.
    fn quoted(text: &str) -> String {
        serde_json::to_string(text).unwrap_or_default()
    }

    fn optional(text: Option<&str>) -> String {
        text.map_or_else(|| "null".to_owned(), Self::quoted)
    }

    /// One exception as a line: every field, named, in alphabetical order.
    fn line(exception: &Exception) -> String {
        let reach = serde_json::to_value(exception.reach())
            .ok()
            .and_then(|value| value.as_str().map(str::to_owned))
            .unwrap_or_default();
        format!(
            "exception approved={} expires={} path={} reach={} reason={} rule={} symbol={}",
            Self::quoted(exception.approved()),
            Self::optional(exception.expires().map(|day| day.to_string()).as_deref()),
            Self::optional(exception.path().map(ToString::to_string).as_deref()),
            Self::quoted(&reach),
            Self::quoted(exception.reason()),
            Self::quoted(&exception.rule().to_string()),
            Self::optional(exception.symbol()),
        )
    }

    /// The pragmas per file and rule: a pragma naming several rules counts once for each, one naming none for `*`.
    fn counts(pragmas: &[Pragma]) -> BTreeMap<(String, String), usize> {
        pragmas
            .iter()
            .flat_map(|pragma| {
                let path = pragma.path.to_string_lossy().replace('\\', "/");
                let ids: Vec<String> = if pragma.ids.is_empty() {
                    vec![BARE.to_owned()]
                } else {
                    pragma.ids.iter().cloned().collect()
                };
                ids.into_iter().map(move |id| (path.clone(), id))
            })
            .fold(BTreeMap::new(), |mut counts, key| {
                *counts.entry(key).or_insert(0) += 1;
                counts
            })
    }

    /// The `allowed_signers` keys that may sign a namespace: an entry with an option other than `namespaces` is not
    /// read (a validity window or a certificate authority this seal does not honour is never silently ignored).
    fn allowed(text: &str, namespace: &str) -> Vec<PublicKey> {
        text.lines()
            .map(str::trim)
            .filter(|line| !line.is_empty() && !line.starts_with('#'))
            .filter_map(|line| {
                let words = Self::words(line);
                let at = words
                    .iter()
                    .skip(1)
                    .position(|word| KEY_TYPES.iter().any(|kind| word.starts_with(kind)))?
                    + 1;
                let held = words[1..at].iter().all(|options| {
                    Self::options(options).iter().all(|(name, value)| {
                        name == NAMESPACES
                            && value.split(',').any(|pattern| {
                                Glob::new(pattern).is_ok_and(|glob| glob.compile_matcher().is_match(namespace))
                            })
                    })
                });
                held.then(|| PublicKey::from_openssh(&format!("{} {}", words[at], words.get(at + 1)?)).ok())
                    .flatten()
            })
            .collect()
    }

    /// The words of a line, split at blanks outside double quotes.
    fn words(line: &str) -> Vec<String> {
        let mut quoted = false;
        line.split(|letter: char| {
            quoted ^= letter == QUOTE;
            letter.is_whitespace() && !quoted
        })
        .filter(|word| !word.is_empty())
        .map(str::to_owned)
        .collect()
    }

    /// The `name="value"` options of a word, split at commas outside double quotes.
    fn options(word: &str) -> Vec<(String, String)> {
        let mut quoted = false;
        word.split(|letter: char| {
            quoted ^= letter == QUOTE;
            letter == ',' && !quoted
        })
        .map(|option| {
            option.split_once('=').map_or_else(
                || (option.to_owned(), String::new()),
                |(name, value)| (name.to_owned(), value.trim_matches(QUOTE).to_owned()),
            )
        })
        .collect()
    }

    fn read(&self, path: &Path) -> Option<String> {
        fs::read_to_string(self.root.join(path)).ok()
    }

    /// The seal of a loaded project's exceptions, which are declared in `file`, from the root.
    #[must_use]
    pub fn new(loaded: &Loaded, file: PathBuf) -> Self {
        Self {
            root: loaded.project.root.clone(),
            file,
            spec: loaded.project.config.seal.clone(),
            exceptions: loaded.exceptions.clone(),
            entities: loaded.project.config.entities.clone(),
        }
    }

    /// The file the exceptions are declared in: where a refusal is reported.
    #[must_use]
    pub fn file(&self) -> &Path {
        &self.file
    }

    /// The text that is signed: a version line, every exception as a line (all its fields, sorted, the lines sorted
    /// too), every entity of the registry as a line (the classes, then the folders, each sorted), then the pragma count
    /// of each file and rule. Nothing in it moves with a line number.
    #[must_use]
    pub fn canonical(&self, pragmas: &[Pragma]) -> String {
        let mut exceptions: Vec<String> = self.exceptions.iter().map(Self::line).collect();
        exceptions.sort();
        let counts = Self::counts(pragmas).into_iter().map(|((path, rule), count)| {
            format!(
                "pragma count={count} path={} rule={}",
                Self::quoted(&path),
                Self::quoted(&rule)
            )
        });
        let entities = self
            .entities
            .classes
            .iter()
            .map(|class| format!("entity class={}", Self::quoted(class)))
            .chain(self.entities.folders.iter().map(|folder| {
                format!(
                    "entity folder={}",
                    Self::quoted(&folder.to_string_lossy().replace('\\', "/"))
                )
            }));
        std::iter::once(HEADER.to_owned())
            .chain(exceptions)
            .chain(entities)
            .chain(counts)
            .map(|line| line + "\n")
            .collect()
    }

    /// Whether the signature verifies the canonical text, by an allowed signer, or what refuses it, told with who
    /// re-signs and how; none when the project asks for no seal.
    #[must_use]
    pub fn verify(&self, canonical: &str) -> Option<Result<(), String>> {
        let spec = self.spec.as_ref()?;
        Some(
            self.judged(spec, canonical)
                .map_err(|refusal| Self::detail(spec, &refusal)),
        )
    }

    fn judged(&self, spec: &Seal, canonical: &str) -> Result<(), Refusal> {
        let text = self
            .read(&spec.signature)
            .ok_or_else(|| Refusal::Missing(spec.signature.clone()))?;
        let signature = SshSig::from_pem(&text).map_err(|_| Refusal::Malformed(spec.signature.clone()))?;
        (signature.namespace() == spec.namespace)
            .then_some(())
            .ok_or_else(|| Refusal::Namespace {
                found: signature.namespace().to_owned(),
                wanted: spec.namespace.clone(),
            })?;
        let signers = self
            .read(&spec.signers)
            .ok_or_else(|| Refusal::NoSigners(spec.signers.clone()))?;
        let signer = Self::allowed(&signers, &spec.namespace)
            .into_iter()
            .find(|key| key.key_data() == signature.public_key())
            .ok_or_else(|| Refusal::Unknown(signature.public_key().fingerprint(HashAlg::Sha256).to_string()))?;
        signer
            .verify(&spec.namespace, canonical.as_bytes(), &signature)
            .map_err(|_| Refusal::Drift)
    }

    /// Who signs again, and how: what every finding that asks for a new signature says.
    pub(crate) fn resign(spec: &Seal) -> String {
        format!(
            "only Damien re-signs: `law seal canonical | ssh-keygen -Y sign -f ~/.ssh/id_damien -n {} > {}`",
            spec.namespace,
            spec.signature.display()
        )
    }

    /// What a finding says to whoever meets a refusal: only the owner signs again, and how.
    fn detail(spec: &Seal, refusal: &Refusal) -> String {
        format!("{refusal}; {}", Self::resign(spec))
    }
}
