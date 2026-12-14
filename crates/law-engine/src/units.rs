use std::collections::BTreeSet;
use std::fs;
use std::path::{Component, Path, PathBuf};

use ast_grep_language::{LanguageExt, SupportLang};
use law_model::Fold;

const PYTHON: &str = ".py";
const DUNDER: &str = "__";
const MODELS: &str = "models";
const CLASS: &str = "class_definition";
const FUNCTION: &str = "function_definition";
const DECORATED: &str = "decorated_definition";
const DEFINITION: &str = "definition";
const NAME: &str = "name";
const SECTION: &str = "#####";
const HASH: char = '#';

/// One module of a directory read for its units: its top-level classes, each with the row it starts at, the rows of its
/// section headers, its functions and its code lines.
struct Module {
    entry: String,
    classes: Vec<(String, usize)>,
    headers: Vec<(usize, String)>,
    functions: bool,
    lines: usize,
}

/// The units of a contract's directory, one a file but a parity fold, judged one directory at a time.
pub(crate) struct Folding<'a>(pub(crate) &'a Fold);

impl Module {
    fn read(root: &Path, dir: &Path, entry: &str) -> Option<Self> {
        let text = fs::read_to_string(root.join(dir).join(entry)).ok()?;
        let tree = SupportLang::Python.ast_grep(text.as_str());
        let top: Vec<_> = tree
            .root()
            .children()
            .filter_map(|node| match &*node.kind() {
                DECORATED => node.field(DEFINITION).map(|inner| (inner, node.start_pos().line())),
                _ => Some((node.clone(), node.start_pos().line())),
            })
            .collect();
        let classes = top
            .iter()
            .filter(|(node, _)| node.kind() == CLASS)
            .filter_map(|(node, row)| node.field(NAME).map(|name| (name.text().into_owned(), *row)))
            .collect();
        let functions = top.iter().any(|(node, _)| node.kind() == FUNCTION);
        let rows: Vec<&str> = text.lines().collect();
        let headers = rows
            .iter()
            .enumerate()
            .filter_map(|(row, line)| {
                let line = line.trim();
                let word = line.strip_prefix(SECTION)?.strip_suffix(SECTION)?.trim();
                (!word.is_empty()).then(|| (row, word.to_owned()))
            })
            .collect();
        let lines = rows
            .iter()
            .map(|line| line.trim())
            .filter(|line| !line.is_empty() && !line.starts_with(HASH))
            .count();
        Some(Self {
            entry: entry.to_owned(),
            classes,
            headers,
            functions,
            lines,
        })
    }

    /// The classes not under a header of their own: the nearest header above each, between it and the class before,
    /// spells its name, word by word.
    fn headless(&self) -> Vec<&str> {
        let key = |text: &str| -> String {
            text.chars()
                .filter(char::is_ascii_alphanumeric)
                .map(|char| char.to_ascii_lowercase())
                .collect()
        };
        self.classes
            .iter()
            .enumerate()
            .filter(|(at, (name, row))| {
                let floor = at.checked_sub(1).map_or(0, |before| self.classes[before].1);
                self.headers
                    .iter()
                    .rev()
                    .find(|(header, _)| header < row && *header >= floor)
                    .is_none_or(|(_, word)| key(word) != key(name))
            })
            .map(|(_, (name, _))| name.as_str())
            .collect()
    }
}

impl Folding<'_> {
    /// The path a `models/` directory mirrors: `src/<pkg>/models/<layer>/<path>` is `src/<pkg>/<layer>/<path>`.
    fn mirrored(dir: &Path) -> PathBuf {
        dir.components()
            .enumerate()
            .filter(|(at, part)| !(*at == 2 && *part == Component::Normal(MODELS.as_ref())))
            .map(|(_, part)| part)
            .collect()
    }

    /// Whether the use case a module mirrors exists: its twin module (`<stem>.py`) or its twin package (`<stem>/`).
    fn twinned(root: &Path, twin: &Path, entry: &str) -> bool {
        let module = root.join(twin).join(entry);
        module.is_file() || module.with_extension("").is_dir()
    }

    /// The modules of a directory that hold more than one unit and fold no strict tree, each with what it breaks.
    pub(crate) fn judge(&self, root: &Path, dir: &Path, entries: &BTreeSet<String>) -> Vec<(String, String)> {
        let modules: Vec<Module> = entries
            .iter()
            .filter(|entry| entry.ends_with(PYTHON) && !entry.starts_with(DUNDER))
            .filter_map(|entry| Module::read(root, dir, entry))
            .collect();
        let part = usize::try_from(self.0.part).unwrap_or(usize::MAX);
        let most = usize::try_from(self.0.lines).unwrap_or(usize::MAX);
        let twin = Self::mirrored(dir);
        modules
            .iter()
            .filter(|module| module.classes.len() > 1)
            .filter_map(|module| {
                let count = module.classes.len();
                let headless = module.headless();
                let broken: Vec<String> = [
                    (!Self::twinned(root, &twin, &module.entry))
                        .then(|| format!("no twin {}", twin.join(&module.entry).display())),
                    (count > part).then(|| format!("{count} units, over {part}")),
                    (module.lines > most).then(|| format!("{} lines, over {most}", module.lines)),
                    (!headless.is_empty()).then(|| {
                        format!(
                            "no `{SECTION} <UNIT> {SECTION}` of its own over {}",
                            headless.join(", ")
                        )
                    }),
                    module.functions.then(|| "a function beside the units".to_owned()),
                ]
                .into_iter()
                .flatten()
                .collect();
                (!broken.is_empty()).then(|| {
                    (
                        module.entry.clone(),
                        format!("{count} units in one file, and no parity fold: {}", broken.join("; ")),
                    )
                })
            })
            .collect()
    }
}
