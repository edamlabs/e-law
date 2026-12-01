use crate::finding::Finding;
use crate::glob::Glob;
use crate::selector::Selector;

/// The rules a project silences file by file, as ruff's `per-file-ignores`: each glob with the selectors of the rules
/// none of whose findings in a matching file is reported — a library's root `__init__.py`, a generated module.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Ignores(pub Vec<(Glob, Vec<Selector>)>);

impl Ignores {
    /// Whether a finding falls in a file a glob matches, under a rule one of its selectors chooses.
    #[must_use]
    pub fn silences(&self, finding: &Finding) -> bool {
        self.0.iter().any(|(glob, selectors)| {
            glob.matches(&finding.path)
                && selectors
                    .iter()
                    .any(|selector| selector.chooses(&finding.rule, &finding.tags))
        })
    }
}
