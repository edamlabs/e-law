use std::collections::{BTreeMap, BTreeSet, HashSet};
use std::fmt::Write;
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::thread::{self, Scope, ScopedJoinHandle};
use std::time::{Duration, Instant};

use ast_grep_language::{LanguageExt, SupportLang};
use jiff::Timestamp;
use jiff::civil::Date;
use law_config::{Loaded, Selection};
use law_model::{
    Adoption, Catalogue, Check, Entities, Former, Kind, Language, Profile, Report, RuleId, Safety, Stamp, Tags, Version,
};
use rayon::prelude::{IntoParallelRefIterator, ParallelIterator};
use serde_json::Value;
use sha2::{Digest, Sha256};

use crate::absolute::Absolute;
use crate::ancestry::Ancestry;
use crate::bank::Bank;
use crate::census::Census;
use crate::digraph::{Extent, Graph};
use crate::dotenv::DotenvEngine;
use crate::engine::{Author, BatchEngine, FileEngine, ProjectEngine, Sink};
use crate::entity::EntityEngine;
use crate::environment::Environment;
use crate::exception::{ExceptionLedger, Roster};
use crate::fault::Fault;
use crate::graph::GraphEngine;
use crate::layout::LayoutEngine;
use crate::outline::Outline;
use crate::plan::Plan;
use crate::pragma::{Pragma, PragmaEngine};
use crate::relocate::{Relocation, Relocator};
use crate::reserved::{Reserved, ReservedRule};
use crate::scope::ScopeMatcher;
use crate::seal::Sealer;
use crate::source::Source;
use crate::timing::Timing;
use crate::tree::TreeEngine;
use crate::walk::Walk;

const HERE: &str = ".";
const SHA256: &str = "sha256:";
const PANICKED: &str = "the engine panicked";
const WALK: &str = "walk";
const PARSE: &str = "parse";
const TREE: &str = "tree";
const GRAPH: &str = "graph";

/// A run planned once: the admitted rules compiled into their engines, the exceptions split by date.
pub struct Run {
    root: PathBuf,
    roots: Vec<PathBuf>,
    selection: Selection,
    stamps: Vec<Stamp>,
    files: Vec<Box<dyn FileEngine>>,
    tree: TreeEngine,
    graph: GraphEngine,
    dotenv: DotenvEngine,
    entity: EntityEngine,
    crates: LayoutEngine,
    relocator: Relocator,
    absolute: Absolute,
    batch: Vec<Box<dyn BatchEngine>>,
    external: BTreeMap<RuleId, ScopeMatcher>,
    ledger: ExceptionLedger,
    sealer: Sealer,
    roster: Roster,
    messages: BTreeMap<RuleId, String>,
    admitted: Vec<(RuleId, Tags)>,
    pragma: ReservedRule,
    expired: ReservedRule,
    unused: ReservedRule,
    invalid: ReservedRule,
    dead: ReservedRule,
    sealed: ReservedRule,
    scopes: BTreeMap<RuleId, ScopeMatcher>,
    ancestry: Arc<Ancestry>,
    profiled: bool,
    metered: bool,
    adoption: Option<Adoption>,
    today: Date,
    ignores: law_model::Ignores,
}

/// What a run produced: its report, the faults of the paths it could not check, the classes it judged, how big the
/// import graph was, when a rule judged it, and how long each phase took.
#[derive(Debug)]
pub struct Outcome {
    /// The report.
    pub report: Report,
    /// The faults, in walk order.
    pub faults: Vec<Fault>,
    /// The classes the `members` engine judged and skipped.
    pub census: Census,
    /// The import graph's extent, when a `graph` rule ran or a fix moves modules.
    pub graph: Option<Extent>,
    /// The fixes that could not be made, each with its safety: a module that cannot be moved with every import of it
    /// rewritten exactly. A fault only to whoever asked for fixes of that safety.
    pub declined: Vec<(Safety, Fault)>,
    /// The phases, in the order they ended.
    pub timings: Vec<Timing>,
    /// The projects of their own the walk left alone, from the project root.
    pub nested: Vec<PathBuf>,
    /// The text the exceptions' seal signs: the exceptions and the pragma counts of the tree.
    pub canonical: String,
    /// Whether the seal the project demands holds, or what refuses it; none when it demands none.
    pub sealing: Option<Result<(), String>>,
}

impl Run {
    fn canonical(value: Value) -> Value {
        match value {
            Value::Object(map) => {
                let mut entries: Vec<(String, Value)> = map
                    .into_iter()
                    .map(|(key, value)| (key, Self::canonical(value)))
                    .collect();
                entries.sort_by(|(a, _), (b, _)| a.cmp(b));
                Value::Object(entries.into_iter().collect())
            }
            Value::Array(items) => Value::Array(items.into_iter().map(Self::canonical).collect()),
            other => other,
        }
    }

    /// A catalog's stamp: its name, version and the sha256 of its canonical form, as every report carries it.
    ///
    /// # Errors
    /// When the catalog does not serialize.
    pub fn stamp(catalogue: &Catalogue) -> Result<Stamp, Fault> {
        let text = serde_json::to_value(catalogue)
            .and_then(|value| serde_json::to_vec(&Self::canonical(value)))
            .map_err(|error| Fault::Digest {
                catalogue: catalogue.name.clone(),
                message: error.to_string(),
            })?;
        let digest = Sha256::digest(&text).iter().fold(SHA256.to_owned(), |mut out, byte| {
            let _ = write!(out, "{byte:02x}");
            out
        });
        Ok(Stamp {
            name: catalogue.name.clone(),
            version: catalogue.version.clone(),
            digest,
        })
    }

    fn read(root: &Path, path: &Path) -> Result<String, Fault> {
        fs::read(root.join(path))
            .map_err(|error| Fault::io(path, &error))
            .and_then(|bytes| {
                String::from_utf8(bytes).map_err(|error| Fault::Io {
                    path: path.to_owned(),
                    message: error.to_string(),
                })
            })
    }

    fn file(&self, root: &Path, path: &Path) -> (Sink, Vec<Arc<Outline>>) {
        let mut sink = Sink::default();
        let language = Language::of(path).unwrap_or_default();
        let engines: Vec<&dyn FileEngine> = self
            .files
            .iter()
            .map(AsRef::as_ref)
            .filter(|engine| engine.reads(language) && engine.admits(path))
            .collect();
        let outlined = language.is_python() && self.drawn() && self.ancestry.named(path).is_some();
        if engines.is_empty() && !outlined {
            return (sink, Vec::new());
        }
        match Self::read(root, path) {
            Ok(text) => {
                let tree = crate::source::grammar(language).ast_grep(&text);
                let source = Source {
                    path,
                    text: &text,
                    root: &tree,
                };
                for engine in &engines {
                    engine.check(&source, &mut sink);
                }
                let outline = outlined.then(|| Arc::new(Outline::new(path, &tree.root())));
                (sink, outline.into_iter().collect())
            }
            Err(fault) => {
                sink.faults.push(fault);
                (sink, Vec::new())
            }
        }
    }

    /// Whether every file's outline is kept while the files are parsed: only a `graph` rule needs the whole project's.
    /// A move reads them afterwards, and only when a finding asks for it, so a run without one pays nothing.
    fn drawn(&self) -> bool {
        self.graph.judges()
    }

    fn outlined(root: &Path, path: &Path) -> Result<Arc<Outline>, Fault> {
        let text = Self::read(root, path)?;
        let tree = SupportLang::Python.ast_grep(&text);
        Ok(Arc::new(Outline::new(path, &tree.root())))
    }

    fn graphed(
        &self,
        root: &Path,
        files: &[PathBuf],
        explicit: bool,
        mut outlines: Vec<Arc<Outline>>,
        sink: &mut Sink,
        declined: &mut Vec<(Safety, Fault)>,
    ) -> Extent {
        let walked: HashSet<&Path> = files.iter().map(PathBuf::as_path).collect();
        let mut every: BTreeSet<PathBuf> = files.iter().cloned().collect();
        let wide = self.relocator.wants(&sink.findings);
        if explicit || !self.drawn() || wide {
            let starts = if wide {
                vec![PathBuf::from(HERE)]
            } else {
                Self::starts(root, &self.roots, &mut sink.faults)
            };
            let modules = Walk::new(root, &starts);
            sink.faults.extend(modules.faults);
            every.extend(modules.files.iter().cloned());
            let kept: HashSet<&Path> = outlines.iter().map(|outline| outline.path.as_path()).collect();
            let unread: Vec<&PathBuf> = modules
                .files
                .iter()
                .filter(|path| !kept.contains(path.as_path()) && (wide || self.ancestry.named(path).is_some()))
                .collect();
            let read: Vec<Result<Arc<Outline>, Fault>> =
                unread.par_iter().map(|path| Self::outlined(root, path)).collect();
            for outline in read {
                match outline {
                    Ok(outline) => outlines.push(outline),
                    Err(fault) => sink.faults.push(fault),
                }
            }
        }
        let graph = Graph::new(&self.ancestry, &outlines);
        let mut found = Sink::default();
        self.graph.check(&graph, explicit.then_some(&walked), &mut found);
        found.findings.retain(|finding| walked.contains(finding.path.as_path()));
        sink.absorb(found);
        let read = |path: &Path| fs::read_to_string(root.join(path)).ok();
        let every: Vec<PathBuf> = every.into_iter().collect();
        let reaching = wide.then(|| Graph::wide(&self.ancestry, &outlines));
        let relocation = Relocation::new(
            reaching.as_ref().unwrap_or(&graph),
            &self.ancestry,
            &read,
            &every,
            Some(root),
        );
        declined.extend(
            self.relocator
                .attach(&relocation, &mut sink.findings)
                .into_iter()
                .map(|refused| {
                    let fault = Fault::Unmovable {
                        path: refused.path,
                        why: refused.why.to_string(),
                    };
                    (refused.safety, fault)
                }),
        );
        graph.extent()
    }

    fn spawn<'scope>(
        &'scope self,
        scope: &'scope Scope<'scope, '_>,
        root: &'scope Path,
        starts: &'scope [PathBuf],
    ) -> Vec<(&'scope str, ScopedJoinHandle<'scope, (Sink, Duration)>)> {
        self.batch
            .iter()
            .map(|engine| {
                let running = scope.spawn(move || {
                    let started = Instant::now();
                    let mut sink = Sink::default();
                    engine.check(root, starts, &mut sink);
                    (sink, started.elapsed())
                });
                (engine.name(), running)
            })
            .collect()
    }

    fn joined(&self, running: Vec<(&str, ScopedJoinHandle<'_, (Sink, Duration)>)>, timings: &mut Vec<Timing>) -> Sink {
        let mut sink = running.into_iter().fold(Sink::default(), |mut all, (name, running)| {
            if let Ok((one, elapsed)) = running.join() {
                all.absorb(one);
                timings.push(Timing::new(name, elapsed));
            } else {
                all.faults.push(Fault::External {
                    engine: name.to_owned(),
                    message: PANICKED.to_owned(),
                });
            }
            all
        });
        sink.faults.sort_by_cached_key(ToString::to_string);
        sink.faults.dedup();
        sink.findings.retain(|finding| {
            self.external
                .get(&finding.rule)
                .is_some_and(|scope| scope.admits(&finding.path))
        });
        sink
    }

    fn starts(root: &Path, paths: &[PathBuf], faults: &mut Vec<Fault>) -> Vec<PathBuf> {
        paths
            .iter()
            .filter_map(|path| {
                fs::canonicalize(root.join(path))
                    .map_err(|error| Fault::io(path, &error))
                    .and_then(|full| {
                        full.strip_prefix(root)
                            .map(|relative| {
                                let here = relative.as_os_str().is_empty();
                                if here { PathBuf::from(HERE) } else { relative.to_owned() }
                            })
                            .map_err(|_| Fault::Outside { path: path.clone() })
                    })
                    .map_err(|fault| faults.push(fault))
                    .ok()
            })
            .collect()
    }

    /// The file the exceptions are declared in, from the root: the former separate file, or the configuration itself.
    fn ledgered(loaded: &Loaded) -> PathBuf {
        loaded
            .project
            .config
            .exceptions
            .clone()
            .unwrap_or_else(|| Self::configured(loaded))
    }

    /// The engines that judge the project as a whole, never the paths asked: the dotenv files, and the entities against
    /// the registry of the configuration, which the seal signs; the plan is also handed the project's layouts.
    fn whole(plan: &mut Plan, loaded: &Loaded) -> (DotenvEngine, EntityEngine, LayoutEngine) {
        let config = &loaded.project.config;
        plan.layouts.clone_from(&config.layout);
        (
            DotenvEngine::new(std::mem::take(&mut plan.dotenv)),
            EntityEngine::new(
                std::mem::take(&mut plan.entity),
                config.entities.clone(),
                Self::configured(loaded),
                config.seal.clone(),
            ),
            LayoutEngine::new(plan.layout.clone(), config.layout.clone()),
        )
    }

    /// The file the configuration is, from the root: where the registry of entities is written.
    fn configured(loaded: &Loaded) -> PathBuf {
        let project = &loaded.project;
        project
            .path
            .strip_prefix(&project.root)
            .map_or_else(|_| project.path.clone(), Path::to_owned)
    }

    /// The profiles of the catalogues, each tuned by the project's overrides, and the kinds the project declares.
    fn declared(loaded: &Loaded) -> BTreeMap<Kind, Profile> {
        let overrides = &loaded.project.config.profiles;
        let mut profiles: BTreeMap<Kind, Profile> = ScopeMatcher::profiles(&loaded.catalogues)
            .into_iter()
            .map(|(kind, profile)| match overrides.get(&kind) {
                Some(over) => (kind, profile.tuned(over)),
                None => (kind, profile),
            })
            .collect();
        let own: Vec<(Kind, Profile)> = overrides
            .iter()
            .filter(|(kind, _)| !profiles.contains_key(*kind))
            .map(|(kind, over)| (kind.clone(), over.declared(kind.clone())))
            .collect();
        profiles.extend(own);
        profiles
    }

    /// The run of a loaded configuration under a selection, as of a day, its external rules checked by the batch
    /// engines handed in, its bases resolved also through the environment handed in; the reserved rules always run.
    ///
    /// # Errors
    /// Every fault found: a rule its engine refuses, a scope that does not compile, an exception naming a symbol, an
    /// external rule no batch engine checks.
    pub fn new(
        loaded: &Loaded,
        selection: &Selection,
        today: Date,
        batch: Vec<Box<dyn BatchEngine>>,
        environment: &Environment,
    ) -> Result<Self, Vec<Fault>> {
        let declared = Self::declared(loaded);
        let rules = || loaded.catalogues.iter().flat_map(|catalogue| &catalogue.rules);
        let mut plan = rules()
            .filter(|rule| selection.admits(rule))
            .fold(Plan::default(), |plan, rule| plan.take(rule, &declared));
        let claimed: Vec<RuleId> = batch.iter().flat_map(|engine| engine.rules()).cloned().collect();
        plan.faults.extend(plan.unclaimed(&claimed));
        let config = &loaded.project.config;
        let file = Self::ledgered(loaded);
        let ledger = ExceptionLedger::new(&file, &loaded.exceptions, today)
            .map_err(|faults| plan.faults.extend(faults))
            .ok();
        let stamps: Vec<Stamp> = loaded
            .catalogues
            .iter()
            .filter_map(|catalogue| Self::stamp(catalogue).map_err(|fault| plan.faults.push(fault)).ok())
            .collect();
        let [pragma, expired, unused, invalid, dead, sealed] = Self::signers(&mut plan);
        plan.faults.extend(Bank::fault());
        let reserved = [&pragma, &expired, &unused, &invalid, &dead, &sealed];
        let signed = || {
            reserved
                .into_iter()
                .flatten()
                .map(|rule| (rule.id().clone(), rule.tags().clone()))
        };
        let known: BTreeMap<RuleId, Tags> = rules()
            .map(|rule| (rule.id.clone(), rule.tags.clone()))
            .chain(signed())
            .collect();
        let former: BTreeMap<Former, RuleId> = rules()
            .flat_map(|rule| rule.formerly.iter().map(|old| (old.clone(), rule.id.clone())))
            .collect();
        let native: BTreeSet<RuleId> = rules()
            .filter(|rule| !matches!(rule.check, Check::Ruff(_) | Check::Ty(_) | Check::Tach(_)))
            .map(|rule| rule.id.clone())
            .collect();
        let roster = Roster { known, former, native };
        let messages: BTreeMap<RuleId, String> = rules()
            .map(|rule| (rule.id.clone(), rule.message.as_str().to_owned()))
            .chain(
                reserved
                    .into_iter()
                    .flatten()
                    .map(|rule| (rule.id().clone(), rule.message().to_owned())),
            )
            .collect();
        let admitted: Vec<(RuleId, Tags)> = rules()
            .filter(|rule| selection.admits(rule))
            .map(|rule| (rule.id.clone(), rule.tags.clone()))
            .chain(signed())
            .collect();
        match (ledger, pragma, expired, unused, invalid, dead, sealed) {
            (Some(ledger), Some(pragma), Some(expired), Some(unused), Some(invalid), Some(dead), Some(sealed))
                if plan.faults.is_empty() =>
            {
                let external = std::mem::take(&mut plan.external);
                let (dotenv, entity, crates) = Self::whole(&mut plan, loaded);
                let (profiled, metered) = (!plan.profile.is_empty(), !plan.metric.is_empty());
                let ancestry = Arc::new(Ancestry::new(&loaded.project.root, &config.roots, environment));
                let (relocator, absolute) = (plan.relocator(), plan.absolute());
                let (mut files, tree, graph) = plan.engines(Arc::clone(&ancestry), &loaded.project.root);
                files.push(Box::new(PragmaEngine::new(&loaded.catalogues)));
                Ok(Self {
                    root: loaded.project.root.clone(),
                    roots: config.roots.clone(),
                    selection: selection.clone(),
                    stamps,
                    files,
                    tree,
                    graph,
                    dotenv,
                    entity,
                    crates,
                    relocator,
                    absolute,
                    batch,
                    external,
                    ledger,
                    sealer: Sealer::new(loaded, file),
                    roster,
                    messages,
                    admitted,
                    pragma,
                    expired,
                    unused,
                    invalid,
                    dead,
                    sealed,
                    scopes: Self::scopes(loaded),
                    ancestry,
                    profiled,
                    metered,
                    adoption: config.adopt.clone(),
                    today,
                    ignores: config.ignores.clone(),
                })
            }
            _ => Err(plan.faults),
        }
    }

    /// A finding at the level the project set for its rule, then softened by the adoption while it holds.
    fn leveled(&self, finding: &mut law_model::Finding) {
        // ### The seal is the owner's alone: no level, adoption or per-file ignore of the configuration softens it.
        if finding.rule == *self.sealed.id() {
            return;
        }
        if let Some(severity) = self
            .selection
            .levels
            .of(&finding.rule, &finding.tags)
            .and_then(law_model::Level::severity)
        {
            finding.severity = severity;
        }
        if let Some(adoption) = &self.adoption {
            adoption.soften(self.today, self.pragma.id(), finding);
        }
    }

    /// The report of a run: its findings at the levels the project set, those its `per-file-ignores` silence left
    /// out, with the message of every rule that fired.
    fn reported(&self, run: law_model::Run, findings: impl Iterator<Item = law_model::Finding>) -> Report {
        let kept = findings
            .map(|mut finding| {
                self.leveled(&mut finding);
                finding
            })
            .filter(|finding| finding.rule == *self.sealed.id() || !self.ignores.silences(finding))
            .collect();
        let mut report = Report::new(run, kept);
        report.rules = report
            .findings
            .iter()
            .filter_map(|finding| {
                self.messages
                    .get(&finding.rule)
                    .map(|message| (finding.rule.clone(), message.clone()))
            })
            .collect();
        report
    }

    /// What the run was: the tool, the moment, the catalogues, the selection, the paths, the tools, the adoption.
    fn stamped(&self, at: Timestamp, paths: Vec<PathBuf>) -> law_model::Run {
        law_model::Run {
            tool: env!("CARGO_PKG_VERSION").to_owned(),
            commit: None,
            date: at,
            catalogues: self.stamps.clone(),
            select: self.selection.select.clone(),
            ignore: self.selection.ignore.clone(),
            paths,
            tools: self
                .batch
                .iter()
                .map(|engine| Version {
                    name: engine.name().to_owned(),
                    version: engine.version().to_owned(),
                })
                .collect(),
            adoption: self.adoption.clone(),
            severity: self.selection.levels.listed(),
        }
    }

    /// Whether a selector chooses the pragma rule: an ignore never hides it, only a selection that leaves it out
    /// narrows its findings to the pragmas that name a selected rule.
    fn pragma_selected(&self) -> bool {
        self.selection
            .select
            .iter()
            .any(|selector| selector.chooses(self.pragma.id(), self.pragma.tags()))
    }

    /// The reserved rules, each ready to sign; a fault of one is the plan's.
    fn signers(plan: &mut Plan) -> [Option<ReservedRule>; 6] {
        [
            Reserved::Pragma,
            Reserved::Expired,
            Reserved::Unused,
            Reserved::Invalid,
            Reserved::Dead,
            Reserved::Sealed,
        ]
        .map(|reserved| {
            reserved
                .rule()
                .map_err(|invalid| plan.faults.push(Fault::Reserved(invalid)))
                .ok()
        })
    }

    /// The scope of every rule of the catalogues, a rule whose scope does not compile left out: the faults are the plan's.
    fn scopes(loaded: &Loaded) -> BTreeMap<RuleId, ScopeMatcher> {
        let homes = ScopeMatcher::profiles(&loaded.catalogues);
        loaded
            .catalogues
            .iter()
            .flat_map(|catalogue| &catalogue.rules)
            .filter_map(|rule| {
                ScopeMatcher::new(rule, &homes)
                    .ok()
                    .map(|scope| (rule.id.clone(), scope))
            })
            .collect()
    }

    /// The findings of the reserved rules: the pragmas no exception licenses, the exceptions that are no licence, past
    /// their date, written for nothing, and the pragmas that silence nothing. `flagged` is every place a rule flagged
    /// before any exception or pragma silenced it; `used` marks the exceptions that held.
    fn reserved(
        &self,
        pragmas: &[Pragma],
        flagged: &BTreeSet<(PathBuf, u32, RuleId)>,
        used: &mut [bool],
        explicit: bool,
        sealing: Option<&Result<(), String>>,
    ) -> Sink {
        let mut reserved = Sink::default();
        self.ledger.license(
            pragmas,
            &self.roster,
            (&self.pragma, self.pragma_selected(), &self.admitted),
            used,
            &mut reserved,
        );
        // ### The finding of the pragma rule is never silenced, but its fix is a fix like any: not applied unless chosen.
        if !self.selection.chooses(self.pragma.id(), self.pragma.tags()) {
            reserved.findings.iter_mut().for_each(|finding| finding.fix = None);
        }
        self.ledger.expired(&self.expired, &mut reserved);
        self.ledger.invalid(&self.invalid, &mut reserved);
        if !explicit {
            self.ledger.dead(
                &self.dead,
                (pragmas, &self.roster.native, &self.admitted),
                flagged,
                &mut reserved,
            );
            self.ledger
                .stale(&self.unused, &self.roster.known, &self.scopes, &mut reserved);
            self.ledger
                .unused(&self.unused, used, &self.roster.known, &self.admitted, &mut reserved);
            if let Some(Err(detail)) = sealing {
                reserved.report(&self.sealed, self.sealer.file(), Sink::origin(), Some(detail), None);
            }
        }
        reserved
    }

    /// The entities the project holds as it stands, which a registry would list: the classes and the folders every
    /// selected `entity` rule finds, whatever the registry says.
    #[must_use]
    pub fn entities(&self) -> (Entities, Vec<Fault>) {
        let mut faults = Vec::new();
        let root = fs::canonicalize(&self.root)
            .map_err(|error| faults.push(Fault::io(&self.root, &error)))
            .unwrap_or_else(|()| self.root.clone());
        let starts = Self::starts(&root, &self.roots, &mut faults);
        let walk = Walk::new(&root, &starts);
        let mut sink = Sink::default();
        let found = self.entity.found(&root, &walk.files, &mut sink);
        faults.extend(walk.faults);
        faults.extend(sink.faults);
        (found, faults)
    }

    /// The report of the paths given, from the project root, or of the configured roots when none is; stamped `at`.
    #[must_use]
    pub fn check(&self, paths: &[PathBuf], at: Timestamp) -> Outcome {
        let mut faults = Vec::new();
        let root = fs::canonicalize(&self.root)
            .map_err(|error| faults.push(Fault::io(&self.root, &error)))
            .unwrap_or_else(|()| self.root.clone());
        let mut timings = Vec::new();
        let started = Instant::now();
        let asked = Self::starts(&root, paths, &mut faults);
        // ### The project root named as a path is the project itself: the configured roots apply.
        let explicit = !paths.is_empty() && !asked.iter().any(|start| start.as_os_str() == HERE);
        let starts = if explicit {
            asked
        } else {
            Self::starts(&root, &self.roots, &mut faults)
        };
        let walk = Walk::new(&root, &starts);
        timings.push(Timing::new(WALK, started.elapsed()));
        faults.extend(walk.faults);
        let (mut sink, outlines, batch) = thread::scope(|scope| {
            let running = self.spawn(scope, &root, &starts);
            let started = Instant::now();
            let (files, outlines) = walk
                .files
                .par_iter()
                .chain(walk.others.par_iter())
                .map(|path| self.file(&root, path))
                .reduce(
                    || (Sink::default(), Vec::new()),
                    |(mut all, mut outlines), (one, more)| {
                        all.absorb(one);
                        outlines.extend(more);
                        (all, outlines)
                    },
                );
            timings.push(Timing::new(PARSE, started.elapsed()));
            (files, outlines, self.joined(running, &mut timings))
        });
        sink.absorb(batch);
        let read = |path: &Path| fs::read_to_string(root.join(path)).ok();
        self.absolute.attach(&self.ancestry, &read, &mut sink.findings);
        let started = Instant::now();
        walk.dirs
            .iter()
            .for_each(|dir| self.tree.check(&root, dir, &self.ancestry, &mut sink));
        timings.push(Timing::new(TREE, started.elapsed()));
        // ### The dotenv files and the registry of entities are the project's, not the paths' asked: only a whole run judges them.
        if !explicit {
            self.dotenv.check(&root, &walk.files, &mut sink);
            self.entity.check(&root, &walk.files, &mut sink);
            self.crates.crates(&root, &walk.dirs, &walk.others, &mut sink);
        }
        let started = Instant::now();
        let mut declined = Vec::new();
        let graph = (self.drawn() || self.relocator.wants(&sink.findings))
            .then(|| self.graphed(&root, &walk.files, explicit, outlines, &mut sink, &mut declined));
        if graph.is_some() {
            timings.push(Timing::new(GRAPH, started.elapsed()));
        }
        let mut used = self.ledger.unmarked();
        let flagged: BTreeSet<(PathBuf, u32, RuleId)> = sink
            .findings
            .iter()
            .map(|finding| (finding.path.clone(), finding.span.start.line, finding.rule.clone()))
            .collect();
        let findings = self.ledger.apply(sink.findings, &mut used, &read);
        let findings = self.ledger.silence(
            &sink.pragmas,
            &self.roster.native,
            findings,
            self.adoption
                .as_ref()
                .is_some_and(|adoption| adoption.holds(self.today)),
        );
        let canonical = self.sealer.canonical(&sink.pragmas);
        let sealing = self.sealer.verify(&canonical);
        let reserved = self.reserved(&sink.pragmas, &flagged, &mut used, explicit, sealing.as_ref());
        faults.extend(sink.faults);
        let mut census = sink.census;
        (census.project, census.foreign) = self.ancestry.read();
        census.profile = self.profiled.then(|| census.profile.unwrap_or_default());
        census.metric = self.metered.then(|| census.metric.unwrap_or_default());
        let report = self.reported(self.stamped(at, starts), findings.into_iter().chain(reserved.findings));
        Outcome {
            report,
            faults,
            census,
            graph,
            declined,
            timings,
            nested: walk.nested,
            canonical,
            sealing,
        }
    }
}
