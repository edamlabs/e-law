use std::collections::BTreeMap;
use std::env;
use std::fs;
use std::ops::ControlFlow;
use std::path::{Path, PathBuf};
use std::sync::Arc;

use ast_grep_language::{LanguageExt, SupportLang};
use law_config::{Config, Loaded, Selection};
use law_model::{
    Case, CaseKind, Check, Finding, FixPolicy, FixedCase, Glob, Kind, MetricSpec, Overrides, Profile, ProfileSpec,
    Rule, Safety, Snippet, Trial, Trials,
};
use tempfile::TempDir;

use crate::absolute::Absolute;
use crate::ancestry::Ancestry;
use crate::bank::Bank;
use crate::digraph::Graph;
use crate::dotenv::DotenvEngine;
use crate::engine::{BatchEngine, CaseEngine, FileEngine, ProjectEngine, Sink};
use crate::entity::{EntityEngine, EntityRule};
use crate::environment::Environment;
use crate::fault::{Fault, Feature};
use crate::graph::GraphEngine;
use crate::layout::LayoutEngine;
use crate::outline::Outline;
use crate::parity::ParityEngine;
use crate::plan::Plan;
use crate::relocate::{Relocation, Relocator};
use crate::scope::ScopeMatcher;
use crate::source::Source;
use crate::tree::TreeEngine;
use crate::walk::Walk;

const PASSES: usize = 10;
const UNPROVEN: &str = "no case: an unproven rule is not a rule";
const MIXED: &str = "a fixed case gives code and a text to expect, or files and files";
const HOMELESS: &str = "every case sits outside the homes of its kinds: an unproven rule is not a rule";
const ROOTS: [&str; 2] = ["src", "."];
const CONFIG: &str = "law.toml";
const HERE: &str = ".";

/// What proves a rule: its file engines over it alone and the resolver of their bases, forgotten before each text so
/// every case is a world of its own; the batch engine that checks it, within its scope; the graph engine over the
/// case's files alone, a project whose source roots are `src` then the project root; or the parity engine over the
/// case's files alone, which are all it lists; or the file engines and the relocator over a case's files, a project
/// of the same roots as the graph's, the module moves of whose fixes are proven across them; the tree engine over the
/// directories of a case's files, written to a directory of their own, and the relocator over the same files; or the batch engine of an external tool
/// over a case's files written there too, a project of its own, its findings kept to the rule's.
enum Prover {
    Files(Vec<Box<dyn FileEngine>>, Arc<Ancestry>),
    Case(Arc<dyn CaseEngine>, ScopeMatcher, Absolute, Ancestry),
    Graph(GraphEngine, Ancestry),
    Parity(ParityEngine),
    Dotenv(DotenvEngine),
    Entity(Vec<EntityRule>),
    Layout(LayoutEngine),
    Moved(Vec<Box<dyn FileEngine>>, Relocator, Ancestry),
    Tree(TreeEngine, Relocator, Ancestry),
    Batch(Arc<dyn BatchEngine>, ScopeMatcher),
}

/// A rule ready to be proven, and, for a `profile` rule, the homes of its kinds, one of which a case must sit in.
struct Proven {
    rule: Rule,
    prover: Prover,
    homes: Option<Vec<Glob>>,
}

/// What `law test` found: the trials, and the faults met running them.
#[derive(Debug)]
pub struct Proof {
    /// The trials.
    pub trials: Trials,
    /// The faults, in rule order.
    pub faults: Vec<Fault>,
}

/// The runner of `law test`: every selected rule against its own cases, alone, with no exception and no pragma
/// licensing; in memory, or through its batch engine.
pub struct TrialRunner {
    proven: Vec<Proven>,
}

impl Proven {
    fn findings(&self, path: &Path, text: &str, faults: &mut Vec<Fault>) -> Vec<Finding> {
        let mut sink = Sink::default();
        match &self.prover {
            Prover::Files(engines, ancestry) => {
                ancestry.clear();
                Self::checked(engines, path, text, &mut sink);
            }
            Prover::Moved(engines, ..) => Self::checked(engines, path, text, &mut sink),
            Prover::Case(engine, scope, absolute, ancestry) if scope.admits(path) => {
                engine.case(&self.rule.id, path, text, &mut sink);
                let read = |at: &Path| (at == path).then(|| text.to_owned());
                absolute.attach(ancestry, &read, &mut sink.findings);
            }
            Prover::Case(..) => {}
            Prover::Graph(engine, ancestry) => Self::graphed(engine, ancestry, [(path, text)], &mut sink),
            Prover::Parity(engine) => engine.case(&[(path, text)], &mut sink),
            Prover::Tree(..) | Prover::Batch(..) | Prover::Dotenv(..) | Prover::Entity(..) | Prover::Layout(..) => {
                sink.faults.push(Fault::Unsupported {
                    rule: self.rule.id.clone(),
                    feature: Feature::Code,
                });
            }
        }
        faults.extend(sink.faults);
        sink.findings
    }

    fn checked(engines: &[Box<dyn FileEngine>], path: &Path, text: &str, sink: &mut Sink) {
        let language = law_model::Language::of(path).unwrap_or_default();
        let tree = crate::source::grammar(language).ast_grep(text);
        let source = Source {
            path,
            text,
            root: &tree,
        };
        engines
            .iter()
            .filter(|engine| engine.reads(language) && engine.admits(path))
            .for_each(|engine| engine.check(&source, sink));
    }

    fn moved(
        engines: &[Box<dyn FileEngine>],
        relocator: &Relocator,
        ancestry: &Ancestry,
        files: &BTreeMap<PathBuf, String>,
    ) -> Vec<Finding> {
        let mut sink = Sink::default();
        for (path, text) in files {
            Self::checked(engines, path, text, &mut sink);
        }
        Self::relocated(relocator, ancestry, files, &mut sink.findings);
        sink.findings
    }

    fn relocated(
        relocator: &Relocator,
        ancestry: &Ancestry,
        files: &BTreeMap<PathBuf, String>,
        findings: &mut [Finding],
    ) {
        let outlines: Vec<Arc<Outline>> = files
            .iter()
            .map(|(path, text)| Arc::new(Outline::new(path, &SupportLang::Python.ast_grep(text).root())))
            .collect();
        let graph = Graph::new(ancestry, &outlines);
        let read = |path: &Path| files.get(path).cloned();
        let every: Vec<PathBuf> = files.keys().cloned().collect();
        relocator.attach(&Relocation::new(&graph, ancestry, &read, &every, None), findings);
    }

    fn graphed<'a>(
        engine: &GraphEngine,
        ancestry: &Ancestry,
        files: impl IntoIterator<Item = (&'a Path, &'a str)>,
        sink: &mut Sink,
    ) {
        let outlines: Vec<Arc<Outline>> = files
            .into_iter()
            .map(|(path, text)| Arc::new(Outline::new(path, &SupportLang::Python.ast_grep(text).root())))
            .collect();
        engine.check(&Graph::new(ancestry, &outlines), None, sink);
    }

    fn written(files: &BTreeMap<PathBuf, String>) -> Result<(TempDir, PathBuf), Fault> {
        let dir = tempfile::tempdir().map_err(|error| Fault::io(&env::temp_dir(), &error))?;
        let root = fs::canonicalize(dir.path()).map_err(|error| Fault::io(dir.path(), &error))?;
        files.iter().try_for_each(|(path, text)| {
            let at = root.join(path);
            at.parent()
                .map_or(Ok(()), fs::create_dir_all)
                .and_then(|()| fs::write(&at, text))
                .map_err(|error| Fault::io(&at, &error))
        })?;
        Ok((dir, root))
    }

    /// The entity rules over a case's files, the registry being the `law.toml` among them, as in a project.
    fn registered(rules: &[EntityRule], root: &Path, sink: &mut Sink) {
        let file = Path::new(CONFIG);
        let config = fs::read_to_string(root.join(file))
            .ok()
            .map(|text| Config::parse(&text, file))
            .transpose()
            .map_err(|fault| {
                sink.faults.push(Fault::Io {
                    path: file.to_owned(),
                    message: fault.to_string(),
                });
            })
            .ok()
            .flatten()
            .flatten()
            .unwrap_or_default();
        let walk = Walk::new(root, &[PathBuf::from(HERE)]);
        sink.faults.extend(walk.faults);
        EntityEngine::new(rules.to_vec(), config.entities, file.to_owned(), config.seal).check(root, &walk.files, sink);
    }

    fn walked(engine: &TreeEngine, root: &Path, sink: &mut Sink) {
        let walk = Walk::new(root, &[PathBuf::from(HERE)]);
        sink.faults.extend(walk.faults);
        let roots: Vec<PathBuf> = ROOTS.iter().map(PathBuf::from).collect();
        let ancestry = Ancestry::new(root, &roots, &Environment::discover(root));
        walk.dirs
            .iter()
            .for_each(|dir| engine.check(root, dir, &ancestry, sink));
    }

    fn batched(&self, engine: &dyn BatchEngine, scope: &ScopeMatcher, root: &Path, sink: &mut Sink) {
        let mut ran = Sink::default();
        engine.check(root, &[PathBuf::from(HERE)], &mut ran);
        sink.faults.extend(ran.faults);
        sink.findings.extend(
            ran.findings
                .into_iter()
                .filter(|finding| finding.rule == self.rule.id && scope.admits(&finding.path)),
        );
    }

    fn projected(&self, files: &BTreeMap<PathBuf, String>, faults: &mut Vec<Fault>) -> Vec<Finding> {
        let mut sink = Sink::default();
        match Self::written(files) {
            Ok((_dir, root)) => match &self.prover {
                Prover::Tree(engine, relocator, ancestry) => {
                    Self::walked(engine, &root, &mut sink);
                    Self::relocated(relocator, ancestry, files, &mut sink.findings);
                }
                Prover::Batch(engine, scope) => self.batched(engine.as_ref(), scope, &root, &mut sink),
                Prover::Dotenv(engine) => {
                    let walk = Walk::new(&root, &[PathBuf::from(HERE)]);
                    sink.faults.extend(walk.faults);
                    engine.check(&root, &walk.files, &mut sink);
                }
                Prover::Entity(rules) => Self::registered(rules, &root, &mut sink),
                Prover::Layout(engine) => {
                    let walk = Walk::new(&root, &[PathBuf::from(HERE)]);
                    sink.faults.extend(walk.faults);
                    engine.crates(&root, &walk.dirs, &walk.others, &mut sink);
                }
                _ => {}
            },
            Err(fault) => sink.faults.push(fault),
        }
        faults.extend(sink.faults);
        sink.findings
    }

    fn tree(&self, files: &BTreeMap<PathBuf, String>, faults: &mut Vec<Fault>) -> Vec<Finding> {
        match &self.prover {
            Prover::Tree(..) | Prover::Batch(..) | Prover::Dotenv(..) | Prover::Entity(..) | Prover::Layout(..) => {
                self.projected(files, faults)
            }
            Prover::Graph(engine, ancestry) => {
                let mut sink = Sink::default();
                let outlines: Vec<Arc<Outline>> = files
                    .iter()
                    .map(|(path, text)| Arc::new(Outline::new(path, &SupportLang::Python.ast_grep(text).root())))
                    .collect();
                let read = |path: &Path| files.get(path).cloned();
                engine.judge(&Graph::new(ancestry, &outlines), None, &read, &mut sink);
                faults.extend(sink.faults);
                sink.findings
            }
            Prover::Parity(engine) => {
                let mut sink = Sink::default();
                let files: Vec<(&Path, &str)> = files
                    .iter()
                    .map(|(path, text)| (path.as_path(), text.as_str()))
                    .collect();
                engine.case(&files, &mut sink);
                faults.extend(sink.faults);
                sink.findings
            }
            Prover::Moved(engines, relocator, ancestry) => Self::moved(engines, relocator, ancestry, files),
            Prover::Files(..) | Prover::Case(..) => {
                faults.push(Fault::Unsupported {
                    rule: self.rule.id.clone(),
                    feature: Feature::Files,
                });
                Vec::new()
            }
        }
    }

    fn case(&self, case: &Case, faults: &mut Vec<Fault>) -> Vec<Finding> {
        match &case.snippet {
            Snippet::Code(code) => {
                let path = case.path.clone().unwrap_or_else(|| self.rule.scope.sample());
                self.findings(&path, code, faults)
            }
            Snippet::Files(files) => self.tree(files, faults),
        }
    }

    fn trial(&self, kind: CaseKind, index: usize, detail: Option<String>) -> Trial {
        Trial {
            rule: self.rule.id.clone(),
            kind,
            index: Some(index + 1),
            pass: detail.is_none(),
            detail,
        }
    }

    fn unproven(&self, kind: CaseKind, why: &str) -> Trial {
        Trial {
            rule: self.rule.id.clone(),
            kind,
            index: None,
            pass: false,
            detail: Some(why.to_owned()),
        }
    }

    fn homeless(&self) -> bool {
        let Some(homes) = &self.homes else {
            return false;
        };
        let place = |path: &Option<PathBuf>| path.clone().unwrap_or_else(|| self.rule.scope.sample());
        let cases = &self.rule.cases;
        let mut paths = cases
            .valid
            .iter()
            .chain(&cases.invalid)
            .map(|case| place(&case.path))
            .chain(cases.fixed.iter().flat_map(|case| match &case.snippet {
                Snippet::Code(_) => vec![place(&case.path)],
                Snippet::Files(files) => files.keys().cloned().collect(),
            }));
        !paths.any(|path| homes.iter().any(|glob| glob.matches(&path)))
    }

    fn found(findings: &[Finding]) -> Option<String> {
        findings.first().map(|first| {
            format!(
                "found {} (the first at {}:{})",
                findings.len(),
                first.span.start.line,
                first.span.start.column
            )
        })
    }

    fn fixed(&self, path: &Path, code: &str, faults: &mut Vec<Fault>) -> String {
        let fixed = (0..PASSES).try_fold(code.to_owned(), |text, _| {
            let findings = self.findings(path, &text, faults);
            let (next, applied) = law_fix::patch(path, &text, &findings, Safety::Unsafe);
            faults.extend(applied.faults.into_iter().map(Fault::Fix));
            if applied.fixed.is_empty() {
                ControlFlow::Break(text)
            } else {
                ControlFlow::Continue(next)
            }
        });
        match fixed {
            ControlFlow::Break(text) | ControlFlow::Continue(text) => text,
        }
    }

    fn mended(&self, files: &BTreeMap<PathBuf, String>, faults: &mut Vec<Fault>) -> BTreeMap<PathBuf, String> {
        let mended = (0..PASSES).try_fold(files.clone(), |tree, _| {
            let findings = self.tree(&tree, faults);
            let (next, applied) = law_fix::project(&tree, &findings, Safety::Unsafe);
            faults.extend(applied.faults.into_iter().map(Fault::Fix));
            if applied.fixed.is_empty() {
                ControlFlow::Break(tree)
            } else {
                ControlFlow::Continue(next)
            }
        });
        match mended {
            ControlFlow::Break(tree) | ControlFlow::Continue(tree) => tree,
        }
    }

    fn proof(&self, case: &FixedCase, faults: &mut Vec<Fault>) -> Option<String> {
        match (&case.snippet, &case.expect) {
            (Snippet::Code(code), Snippet::Code(expect)) => {
                let path = case.path.clone().unwrap_or_else(|| self.rule.scope.sample());
                let text = self.fixed(&path, code, faults);
                (text != *expect)
                    .then(|| format!("the fix gives {text:?}, expected {expect:?}"))
                    .or_else(|| {
                        Self::found(&self.findings(&path, &text, faults)).map(|found| format!("{found} after the fix"))
                    })
            }
            (Snippet::Files(files), Snippet::Files(expect)) => {
                let tree = self.mended(files, faults);
                (tree != *expect).then(|| format!("the fix gives {tree:?}, expected {expect:?}"))
            }
            _ => Some(MIXED.to_owned()),
        }
    }

    fn run(&self, faults: &mut Vec<Fault>) -> Vec<Trial> {
        let cases = &self.rule.cases;
        let valid: Vec<Trial> = cases
            .valid
            .iter()
            .enumerate()
            .map(|(index, case)| {
                let findings = self.case(case, faults);
                let detail = Self::found(&findings).map(|found| format!("expected no finding, {found}"));
                self.trial(CaseKind::Valid, index, detail)
            })
            .collect();
        let invalid: Vec<Trial> = cases
            .invalid
            .iter()
            .enumerate()
            .map(|(index, case)| {
                let findings = self.case(case, faults);
                let detail = findings.is_empty().then(|| "expected a finding, found none".to_owned());
                self.trial(CaseKind::Invalid, index, detail)
            })
            .collect();
        let fixed: Vec<Trial> = cases
            .fixed
            .iter()
            .enumerate()
            .map(|(index, case)| {
                let detail = self.proof(case, faults);
                self.trial(CaseKind::Fixed, index, detail)
            })
            .collect();
        let fixable = matches!(self.rule.fix, FixPolicy::Safe | FixPolicy::Unsafe);
        let missing = [
            cases
                .invalid
                .is_empty()
                .then(|| self.unproven(CaseKind::Invalid, UNPROVEN)),
            (fixable && cases.fixed.is_empty()).then(|| self.unproven(CaseKind::Fixed, UNPROVEN)),
            (!cases.invalid.is_empty() && self.homeless()).then(|| self.unproven(CaseKind::Invalid, HOMELESS)),
        ];
        valid
            .into_iter()
            .chain(invalid)
            .chain(fixed)
            .chain(missing.into_iter().flatten())
            .collect()
    }
}

impl TrialRunner {
    /// The profiles as a rule's cases stand in for a project that overrides them.
    fn tuned(profiles: &BTreeMap<Kind, Profile>, overrides: &BTreeMap<Kind, Overrides>) -> BTreeMap<Kind, Profile> {
        profiles
            .iter()
            .map(|(kind, profile)| {
                (
                    kind.clone(),
                    overrides
                        .get(kind)
                        .map_or_else(|| profile.clone(), |over| profile.clone().tuned(over)),
                )
            })
            .collect()
    }

    fn homes(rule: &Rule, profiles: &BTreeMap<Kind, Profile>) -> Option<Vec<Glob>> {
        match &rule.check {
            Check::Profile(ProfileSpec { kinds, .. }) | Check::Metric(MetricSpec { kinds, .. }) => Some(
                kinds
                    .iter()
                    .filter_map(|kind| profiles.get(kind))
                    .flat_map(|profile| profile.home.iter().cloned())
                    .collect(),
            ),
            _ => None,
        }
    }

    fn prover(
        rule: &Rule,
        plan: Plan,
        cases: &[Arc<dyn CaseEngine>],
        batch: &[Arc<dyn BatchEngine>],
    ) -> Result<Prover, Vec<Fault>> {
        if !plan.faults.is_empty() {
            return Err(plan.faults);
        }
        let graphed = matches!(rule.check, Check::Graph(_));
        match plan.external.get(&rule.id) {
            None if matches!(rule.check, Check::Tree(_)) => {
                let roots: Vec<PathBuf> = ROOTS.iter().map(PathBuf::from).collect();
                let ancestry = Ancestry::new(Path::new(""), &roots, &Environment::default());
                let relocator = plan.relocator();
                Ok(Prover::Tree(
                    plan.engines(Arc::default(), Path::new("")).1,
                    relocator,
                    ancestry,
                ))
            }
            None if matches!(rule.check, Check::Dotenv(_)) => Ok(Prover::Dotenv(DotenvEngine::new(plan.dotenv))),
            None if matches!(rule.check, Check::Entity(_)) => Ok(Prover::Entity(plan.entity)),
            None if rule.check.filed() && matches!(rule.check, Check::Layout(_)) => {
                Ok(Prover::Layout(LayoutEngine::new(plan.layout, plan.layouts)))
            }
            None if matches!(rule.check, Check::Parity(_)) => {
                Ok(Prover::Parity(ParityEngine::new(plan.parity, PathBuf::new())))
            }
            None if graphed => {
                let roots: Vec<PathBuf> = ROOTS.iter().map(PathBuf::from).collect();
                let ancestry = Ancestry::new(Path::new(""), &roots, &Environment::default());
                Ok(Prover::Graph(plan.engines(Arc::default(), Path::new("")).2, ancestry))
            }
            None if !plan.relocator().is_empty() => {
                let roots: Vec<PathBuf> = ROOTS.iter().map(PathBuf::from).collect();
                let ancestry = Ancestry::new(Path::new(""), &roots, &Environment::default());
                let relocator = plan.relocator();
                Ok(Prover::Moved(
                    plan.engines(Arc::default(), Path::new("")).0,
                    relocator,
                    ancestry,
                ))
            }
            None => {
                let ancestry = Arc::new(Ancestry::default());
                Ok(Prover::Files(
                    plan.engines(Arc::clone(&ancestry), Path::new("")).0,
                    ancestry,
                ))
            }
            Some(scope) => cases
                .iter()
                .find(|engine| engine.rules().contains(&rule.id))
                .map(|engine| {
                    let roots: Vec<PathBuf> = ROOTS.iter().map(PathBuf::from).collect();
                    let ancestry = Ancestry::new(Path::new(""), &roots, &Environment::default());
                    Prover::Case(Arc::clone(engine), scope.clone(), plan.absolute(), ancestry)
                })
                .or_else(|| {
                    batch
                        .iter()
                        .find(|engine| engine.rules().contains(&rule.id))
                        .map(|engine| Prover::Batch(Arc::clone(engine), scope.clone()))
                })
                .ok_or_else(|| vec![Fault::NoEngine { rule: rule.id.clone() }]),
        }
    }

    /// Every rule the selection admits, each compiled alone, an external one proven by the case engine handed in that
    /// checks it on snippets, or by the batch engine that checks it on the files of a case.
    ///
    /// # Errors
    /// Every fault found compiling the rules, every external rule no engine handed in checks, and a bank that does
    /// not decode.
    pub fn new(
        loaded: &Loaded,
        selection: &Selection,
        cases: Vec<Box<dyn CaseEngine>>,
        batch: Vec<Box<dyn BatchEngine>>,
    ) -> Result<Self, Vec<Fault>> {
        let profiles = ScopeMatcher::profiles(&loaded.catalogues);
        let cases: Vec<Arc<dyn CaseEngine>> = cases.into_iter().map(Arc::from).collect();
        let batch: Vec<Arc<dyn BatchEngine>> = batch.into_iter().map(Arc::from).collect();
        let mut faults: Vec<Fault> = Bank::fault().into_iter().collect();
        let proven = loaded
            .catalogues
            .iter()
            .flat_map(|catalogue| &catalogue.rules)
            .filter(|rule| selection.admits(rule))
            .filter_map(|rule| {
                let tuned = Self::tuned(&profiles, &rule.cases.profiles);
                let mut plan = Plan::default().take(rule, &tuned);
                plan.layouts.clone_from(&rule.cases.layout);
                Self::prover(rule, plan, &cases, &batch)
                    .map(|prover| Proven {
                        rule: rule.clone(),
                        prover,
                        homes: Self::homes(rule, &tuned),
                    })
                    .map_err(|errors| faults.extend(errors))
                    .ok()
            })
            .collect();
        if faults.is_empty() {
            Ok(Self { proven })
        } else {
            Err(faults)
        }
    }

    /// Every rule against its cases; a rule with no `invalid` case, or a fixable one with no `fixed` case, fails.
    #[must_use]
    pub fn run(&self) -> Proof {
        let mut faults = Vec::new();
        let trials = self.proven.iter().flat_map(|proven| proven.run(&mut faults)).collect();
        Proof {
            trials: Trials::new(self.proven.len(), trials, Vec::new()),
            faults,
        }
    }
}
