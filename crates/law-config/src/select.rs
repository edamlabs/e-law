use law_model::{Category, Check, Level, Levels, Rule, RuleId, Selector, Tags};

use crate::config::Config;

/// The rules a run checks: the configuration's selection, replaced by the command line's where given.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Selection {
    /// The rules selected.
    pub select: Vec<Selector>,
    /// The rules ignored; ignoring wins.
    pub ignore: Vec<Selector>,
    /// The level each rule is set to: `ignore` keeps it from running, `warn` and `error` set its findings' severity.
    pub levels: Levels,
    /// Only the rules an edit is checked by in milliseconds: none whose engine reads the whole project (graph, ty,
    /// tach).
    pub fast: bool,
    /// The project's category: a rule scoped to others is not checked; none (a catalog's own trial) checks them all.
    pub category: Option<Category>,
}

impl Selection {
    /// The configuration's selection, each list replaced by the command line's when given.
    #[must_use]
    pub fn new(config: &Config, select: Option<Vec<Selector>>, ignore: Option<Vec<Selector>>) -> Self {
        Self {
            select: select.unwrap_or_else(|| config.select.clone()),
            ignore: ignore.unwrap_or_else(|| config.ignore.clone()),
            levels: Levels {
                config: config.levels.clone(),
                given: Vec::new(),
            },
            fast: false,
            category: Some(config.category),
        }
    }

    /// Whether a rule is checked: some selector chooses it and no ignored one does.
    #[must_use]
    pub fn admits(&self, rule: &Rule) -> bool {
        let whole = matches!(rule.check, Check::Graph(_) | Check::Ty(_) | Check::Tach(_));
        let judged = self
            .category
            .is_none_or(|category| rule.category.is_empty() || rule.category.contains(&category));
        judged && self.chooses(&rule.id, &rule.tags) && !(self.fast && whole)
    }

    /// Whether a rule of this id and these tags is checked; the engine's reserved rules have no catalogue entry.
    #[must_use]
    pub fn chooses(&self, id: &RuleId, tags: &Tags) -> bool {
        self.select.iter().any(|selector| selector.chooses(id, tags))
            && !self.ignore.iter().any(|selector| selector.chooses(id, tags))
            && self.levels.of(id, tags) != Some(Level::Ignore)
    }
}
