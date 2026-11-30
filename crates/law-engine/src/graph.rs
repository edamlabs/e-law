use std::collections::{BTreeSet, HashSet};
use std::path::Path;

use law_model::{Glob, GraphAspect, GraphSpec, Rule};

use crate::digraph::Graph;
use crate::engine::{ProjectEngine, Sink};
use crate::scope::ScopeMatcher;

const ARROW: &str = " \u{2192} ";
const ORPHAN: &str = "nothing imports it";

/// A `graph` rule with its scope: the modules that may carry its findings, never those in the graph.
pub struct GraphRule {
    rule: Rule,
    scope: ScopeMatcher,
    spec: GraphSpec,
}

/// The `graph` engine: every module under the project's source roots and the imports between them, judged whole.
pub struct GraphEngine {
    rules: Vec<GraphRule>,
}

impl GraphRule {
    fn cycles(&self, graph: &Graph, asked: Option<&HashSet<&Path>>, sink: &mut Sink) {
        let nodes = graph.nodes();
        graph
            .components(self.spec.typing)
            .iter()
            .filter_map(|component| {
                let start = component.iter().copied().find(|&at| {
                    let path = &nodes[at].path;
                    self.scope.admits(path) && asked.is_none_or(|asked| asked.contains(path.as_path()))
                })?;
                graph.cycle(start, component, self.spec.typing)
            })
            .for_each(|cycle| {
                let names: Vec<&str> = cycle
                    .modules
                    .iter()
                    .chain(cycle.modules.first())
                    .map(|&at| nodes[at].name.as_str())
                    .collect();
                let edge = &graph.edges()[cycle.edge];
                let path = &nodes[edge.from].path;
                sink.report(&self.rule, path, edge.span.clone(), Some(&names.join(ARROW)), None);
            });
    }

    fn orphans(&self, graph: &Graph, sink: &mut Sink) {
        let nodes = graph.nodes();
        graph
            .orphans()
            .into_iter()
            .map(|at| &nodes[at].path)
            .filter(|path| self.scope.admits(path) && !self.spec.entries.iter().any(|entry| entry.matches(path)))
            .for_each(|path| sink.report(&self.rule, path, Sink::origin(), Some(ORPHAN), None));
    }

    fn edges(&self, graph: &Graph, asked: Option<&HashSet<&Path>>, sink: &mut Sink) {
        let nodes = graph.nodes();
        let inside = |globs: &[Glob], path: &Path| globs.iter().any(|glob| glob.matches(path));
        graph
            .edges()
            .iter()
            .filter(|edge| !edge.typing)
            .filter(|edge| {
                let (from, to) = (&nodes[edge.from].path, &nodes[edge.to].path);
                inside(&self.spec.targets, to)
                    && !inside(&self.spec.targets, from)
                    && !inside(&self.spec.entries, from)
                    && (self.spec.importers.is_empty() || inside(&self.spec.importers, from))
                    && self.scope.admits(from)
                    && asked.is_none_or(|asked| asked.contains(from.as_path()))
            })
            .for_each(|edge| {
                let detail = format!("{}{ARROW}{}", nodes[edge.from].name, nodes[edge.to].name);
                sink.report(
                    &self.rule,
                    &nodes[edge.from].path,
                    edge.span.clone(),
                    Some(&detail),
                    None,
                );
            });
    }

    /// The layer of a module: the folder, or the module without its extension, right under `src/<package>`.
    fn layer(path: &Path) -> Option<String> {
        path.components().nth(2).map(|part| {
            Path::new(part.as_os_str())
                .with_extension("")
                .to_string_lossy()
                .into_owned()
        })
    }

    fn spread(&self, graph: &Graph, sink: &mut Sink) {
        let nodes = graph.nodes();
        let inside = |globs: &[Glob], path: &Path| globs.iter().any(|glob| glob.matches(path));
        let asked = usize::try_from(self.spec.spread.unwrap_or(2)).unwrap_or(2);
        nodes
            .iter()
            .enumerate()
            .filter(|(_, node)| inside(&self.spec.targets, &node.path) && self.scope.admits(&node.path))
            .for_each(|(at, node)| {
                let layers: BTreeSet<String> = graph
                    .importers(at)
                    .into_iter()
                    .map(|importer| &nodes[importer].path)
                    .filter(|path| self.spec.importers.is_empty() || inside(&self.spec.importers, path))
                    .filter_map(|path| Self::layer(path))
                    .collect();
                if layers.len() < asked {
                    let plural = if layers.len() == 1 { "layer" } else { "layers" };
                    let detail = format!(
                        "read by {} {plural} ({}), {} are asked",
                        layers.len(),
                        layers.iter().cloned().collect::<Vec<_>>().join(", "),
                        ["zero", "one", "two", "three", "four"]
                            .get(asked)
                            .copied()
                            .unwrap_or("more"),
                    );
                    sink.report(&self.rule, &node.path, Sink::origin(), Some(&detail), None);
                }
            });
    }

    /// A rule over the import graph.
    #[must_use]
    pub fn new(rule: &Rule, spec: &GraphSpec, scope: ScopeMatcher) -> Self {
        Self {
            rule: rule.clone(),
            scope,
            spec: spec.clone(),
        }
    }
}

impl GraphEngine {
    /// The engine over its rules.
    #[must_use]
    pub fn new(rules: Vec<GraphRule>) -> Self {
        Self { rules }
    }

    /// Whether it has a rule to judge: with none, no graph is built.
    #[must_use]
    pub fn judges(&self) -> bool {
        !self.rules.is_empty()
    }
}

impl ProjectEngine for GraphEngine {
    fn check(&self, graph: &Graph, asked: Option<&HashSet<&Path>>, sink: &mut Sink) {
        self.rules.iter().for_each(|rule| match rule.spec.aspect {
            GraphAspect::Cycle => rule.cycles(graph, asked, sink),
            GraphAspect::Orphan => rule.orphans(graph, sink),
            GraphAspect::Edge => rule.edges(graph, asked, sink),
            GraphAspect::Spread => rule.spread(graph, sink),
        });
    }
}
