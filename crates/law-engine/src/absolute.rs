use std::path::Path;

use ast_grep_language::{LanguageExt, SupportLang};
use law_model::{Edit, Finding, Fix, RuleId, Safety};

use crate::ancestry::Ancestry;
use crate::relocate::{FROM, MODULE, RELATIVE, Reader};

const DOT: char = '.';
const PACKAGE: &str = "__init__";

/// The rules whose fix writes a relative import absolute, and the safety of each: the dotted name of the file under
/// its source root, exactly as the import graph resolves it, with the dots of the import climbed.
pub(crate) struct Absolute {
    rules: Vec<(RuleId, Safety)>,
}

impl Absolute {
    /// The package a file's relative imports resolve against: the file itself when a package's `__init__`, else the
    /// package it sits in; none outside every source root, or where the name would not be writable.
    fn within(ancestry: &Ancestry, path: &Path) -> Option<String> {
        let name = ancestry.nearest(path)?;
        let init = path.file_stem().is_some_and(|stem| stem == PACKAGE);
        Some(if init {
            name
        } else {
            name.rsplit_once(DOT)
                .map_or(String::new(), |(parent, _)| parent.to_owned())
        })
    }

    fn edit(ancestry: &Ancestry, read: Reader<'_>, finding: &Finding) -> Option<Edit> {
        let text = read(&finding.path)?;
        let within = Self::within(ancestry, &finding.path)?;
        let tree = SupportLang::Python.ast_grep(&text);
        let at = finding.span.bytes.start;
        let module = tree
            .root()
            .dfs()
            .filter(|node| node.kind() == FROM)
            .filter(|node| node.range().contains(&at))
            .find_map(|node| node.field(MODULE).filter(|module| module.kind() == RELATIVE))?;
        let written: String = module.text().split_whitespace().collect();
        let base = Ancestry::anchored(&within, &written).filter(|base| !base.is_empty() && Ancestry::writable(base))?;
        Some(Edit::Replace {
            path: finding.path.clone(),
            bytes: module.range(),
            text: base,
        })
    }

    /// The rules that write imports absolute.
    pub(crate) fn new(rules: Vec<(RuleId, Safety)>) -> Self {
        Self { rules }
    }

    /// The fix of every finding of those rules whose import can be written absolute; one that cannot — a file under
    /// no source root, dots that climb above the top — keeps the fix its tool gave it, if any.
    pub(crate) fn attach(&self, ancestry: &Ancestry, read: Reader<'_>, findings: &mut [Finding]) {
        for finding in findings {
            let safety = self
                .rules
                .iter()
                .find(|(rule, _)| *rule == finding.rule)
                .map(|(_, safety)| *safety);
            let fix = safety.and_then(|safety| {
                Self::edit(ancestry, read, finding).map(|edit| Fix {
                    safety,
                    edits: vec![edit],
                })
            });
            finding.fix = fix.or_else(|| finding.fix.take());
        }
    }
}
