use std::collections::BTreeSet;
use std::fs;
use std::path::Path;

use ast_grep_language::{LanguageExt, SupportLang};
use law_model::{Edit, Expression, Fix, FixPolicy, Rule, Safety, TreeRemedy, TreeSpec};

use crate::engine::Sink;
use crate::fault::Fault;
use crate::mirror::Mirroring;
use crate::relocate::{Relocating, Way};
use crate::scope::ScopeMatcher;

/// The directory name never read as an entry, nor checked as a directory.
pub(crate) const SKIPPED: &str = "__pycache__";
const PYTHON: &str = ".py";
const COMMENT: &str = "comment";
const STATEMENT: &str = "expression_statement";
const STRING: &str = "string";
const INTERPOLATION: &str = "interpolation";
const PREFIXED: [char; 6] = ['f', 'F', 'b', 'B', 'r', 'R'];

/// A `tree` rule with its scope; `dirs` is where it looks, the scope only fences.
pub struct TreeRule {
    rule: Rule,
    scope: ScopeMatcher,
    spec: TreeSpec,
    safety: Option<Safety>,
}

/// The `tree` engine: what each directory holds.
pub struct TreeEngine {
    rules: Vec<TreeRule>,
}

impl TreeRule {
    fn looks(&self, dir: &Path) -> bool {
        self.spec.dirs.iter().any(|glob| glob.matches(dir)) && !self.scope.fences(dir)
    }

    /// Whether a module holds nothing a deletion would lose: no statement but, at most, a docstring.
    fn bare(text: &str) -> bool {
        let tree = SupportLang::Python.ast_grep(text);
        let mut docstrings = 0;
        let only = tree.root().children().all(|node| match &*node.kind() {
            COMMENT => true,
            STATEMENT => node.child(0).is_some_and(|string| {
                let plain = string.kind() == STRING
                    && !string.text().starts_with(PREFIXED)
                    && !string.children().any(|part| part.kind() == INTERPOLATION);
                docstrings += usize::from(plain);
                plain && node.children().count() == 1
            }),
            _ => false,
        });
        only && docstrings <= 1
    }

    fn drop(&self, root: &Path, path: &Path) -> Option<Fix> {
        let safety = self.safety?;
        let file = path.to_str()?.ends_with(PYTHON);
        let text = fs::read_to_string(root.join(path)).ok().filter(|_| file)?;
        Self::bare(&text).then(|| Fix {
            safety,
            edits: vec![Edit::Delete { path: path.to_owned() }],
        })
    }

    fn found(&self, root: &Path, dir: &Path, entry: &str, detail: &str, sink: &mut Sink) {
        let (path, fix) = match &self.spec.remedy {
            None => (dir.to_owned(), None),
            Some(remedy) => {
                let path = dir.join(entry.trim_end_matches('/'));
                let fix = match remedy {
                    TreeRemedy::Drop => self.drop(root, &path),
                    TreeRemedy::Split | TreeRemedy::Nest(_) => None,
                };
                (path, fix)
            }
        };
        sink.report(&self.rule, &path, Sink::origin(), Some(detail), fix);
    }

    /// What a name that fails its expression is told: the name it becomes when the remedy moves it, never the regex.
    fn mismatch(&self, name: &Expression, entry: &str) -> String {
        match self.spec.remedy {
            Some(TreeRemedy::Split) => Relocating::split(Path::new(entry)).map_or_else(
                || format!("{entry} is not one word"),
                |to| format!("{entry} → {}", to.display()),
            ),
            _ => format!("{entry} does not match {}", name.as_str()),
        }
    }

    fn check(&self, root: &Path, dir: &Path, entries: &BTreeSet<String>, sink: &mut Sink) {
        self.spec.allow.iter().for_each(|allow| {
            entries
                .iter()
                .filter(|entry| !allow.iter().any(|glob| glob.matches(entry.as_str())))
                .for_each(|entry| self.found(root, dir, entry, &format!("{entry} is not allowed"), sink));
        });
        self.spec.deny.iter().for_each(|deny| {
            entries
                .iter()
                .filter(|entry| deny.matches(entry.as_str()))
                .for_each(|entry| self.found(root, dir, entry, &format!("{entry} is banned"), sink));
        });
        self.spec
            .require
            .iter()
            .filter(|glob| !entries.iter().any(|entry| glob.matches(entry.as_str())))
            .for_each(|glob| {
                sink.report(
                    &self.rule,
                    dir,
                    Sink::origin(),
                    Some(&format!("{glob} is missing")),
                    None,
                );
            });
        self.spec.name.iter().for_each(|name| {
            entries
                .iter()
                .filter(|entry| {
                    self.spec
                        .only
                        .as_ref()
                        .is_none_or(|only| only.iter().any(|glob| glob.matches(entry.as_str())))
                })
                .filter(|entry| !name.matches(entry.trim_end_matches('/')))
                .for_each(|entry| self.found(root, dir, entry, &self.mismatch(name, entry), sink));
        });
        self.spec.mirror.iter().for_each(|mirror| {
            Mirroring(mirror)
                .judge(root, dir, entries)
                .iter()
                .for_each(|(entry, detail)| {
                    sink.report(&self.rule, &dir.join(entry), Sink::origin(), Some(detail), None);
                });
        });
    }

    fn safety(rule: &Rule, spec: &TreeSpec) -> Result<Option<Safety>, Fault> {
        match (&rule.fix, &spec.remedy) {
            (FixPolicy::Safe, Some(_)) => Ok(Some(Safety::Safe)),
            (FixPolicy::Unsafe, Some(_)) => Ok(Some(Safety::Unsafe)),
            (FixPolicy::None { .. }, None) => Ok(None),
            _ => Err(Fault::FixMismatch { rule: rule.id.clone() }),
        }
    }

    /// What moves the entries this rule flags, when its remedy does.
    pub(crate) fn relocating(&self) -> Option<Relocating> {
        let way = match self.spec.remedy.as_ref()? {
            TreeRemedy::Drop => return None,
            TreeRemedy::Split => Way::Split,
            TreeRemedy::Nest(under) => Way::Nest(under.clone()),
        };
        Some(Relocating {
            rule: self.rule.id.clone(),
            safety: self.safety?,
            way,
        })
    }

    /// A rule over directories.
    ///
    /// # Errors
    /// A fix policy and a `remedy` in the spec that disagree.
    pub fn new(rule: &Rule, spec: &TreeSpec, scope: ScopeMatcher) -> Result<Self, Fault> {
        Ok(Self {
            rule: rule.clone(),
            scope,
            spec: spec.clone(),
            safety: Self::safety(rule, spec)?,
        })
    }
}

impl TreeEngine {
    fn entries(root: &Path, dir: &Path) -> Result<BTreeSet<String>, Fault> {
        let full = root.join(dir);
        fs::read_dir(&full)
            .and_then(|read| {
                read.map(|entry| {
                    entry.and_then(|entry| {
                        let name = entry.file_name().to_string_lossy().into_owned();
                        let slash = if entry.file_type()?.is_dir() { "/" } else { "" };
                        Ok((name, slash))
                    })
                })
                .filter(|entry| !entry.as_ref().is_ok_and(|(name, _)| name == SKIPPED))
                .map(|entry| entry.map(|(name, slash)| format!("{name}{slash}")))
                .collect()
            })
            .map_err(|error| Fault::io(&full, &error))
    }

    /// The engine over its rules.
    #[must_use]
    pub fn new(rules: Vec<TreeRule>) -> Self {
        Self { rules }
    }

    /// The findings of every rule that looks at a directory, its path from `root`.
    pub fn check(&self, root: &Path, dir: &Path, sink: &mut Sink) {
        let looking: Vec<&TreeRule> = self.rules.iter().filter(|rule| rule.looks(dir)).collect();
        if looking.is_empty() {
            return;
        }
        match Self::entries(root, dir) {
            Ok(entries) => looking.iter().for_each(|rule| rule.check(root, dir, &entries, sink)),
            Err(fault) => sink.faults.push(fault),
        }
    }
}
