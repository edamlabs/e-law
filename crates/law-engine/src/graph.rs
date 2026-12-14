use std::collections::{BTreeMap, BTreeSet, HashSet, VecDeque};
use std::fs;
use std::path::{Path, PathBuf};

use ast_grep_language::{LanguageExt, SupportLang};
use law_model::{Edit, Fix, Glob, GraphAspect, GraphSpec, Rule, Safety, Span};

use crate::contents::Contents;
use crate::digraph::Graph;
use crate::engine::{ProjectEngine, Sink};
use crate::outline::Outline;
use crate::scope::ScopeMatcher;

const MODELS: &str = "models";
const DUNDER: &str = "__";
const ARROW: &str = " \u{2192} ";
const ORPHAN: &str = "nothing imports it";
const QUOTES: &str = "\"\"\"";
const SERVES: &str = "Serves ";

/// A `graph` rule with its scope: the modules that may carry its findings, never those in the graph.
pub struct GraphRule {
    rule: Rule,
    scope: ScopeMatcher,
    spec: GraphSpec,
}

/// The `graph` engine: every module under the project's source roots and the imports between them, judged whole.
pub struct GraphEngine {
    rules: Vec<GraphRule>,
    root: PathBuf,
}

/// A module's docstring as written: where its text sits between the quotes, and that text.
struct Docstring {
    inner: std::ops::Range<usize>,
    text: String,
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
        let counts = |at: usize| {
            self.spec.importers.is_empty() || self.spec.importers.iter().any(|glob| glob.matches(&nodes[at].path))
        };
        graph
            .orphans(&counts)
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

    /// The entity of a module: the folders, or the module without its extension, right under `src/<package>`, `depth`
    /// of them; the package's own `__init__.py` (a library's facade) and `__main__.py` are none.
    fn entity(&self, path: &Path) -> Option<String> {
        let first = path
            .components()
            .nth(2)
            .map(|part| part.as_os_str().to_string_lossy().into_owned());
        let deeper = first.is_some_and(|first| self.spec.deeper.contains(&first));
        let depth = usize::try_from(self.spec.depth.unwrap_or(1)).unwrap_or(1) + usize::from(deeper);
        let parts: Vec<String> = path
            .components()
            .skip(2)
            .take(depth)
            .map(|part| {
                Path::new(part.as_os_str())
                    .with_extension("")
                    .to_string_lossy()
                    .into_owned()
            })
            .collect();
        let root = parts.first().is_some_and(|first| first.starts_with(DUNDER));
        (!parts.is_empty() && !root).then(|| parts.join("/"))
    }

    /// The layer a model belongs to: the folder or module right under its tree (`src/<package>/models/<layer>`).
    fn own(path: &Path) -> Option<String> {
        path.components().nth(3).map(|part| {
            Path::new(part.as_os_str())
                .with_extension("")
                .to_string_lossy()
                .into_owned()
        })
    }

    /// The entity a target belongs to: a model's layer under `models/`, any other module's own entity.
    fn home(&self, path: &Path) -> Option<String> {
        match path.components().nth(2) {
            Some(part) if part.as_os_str() == MODELS => Self::own(path),
            _ => self.entity(path),
        }
    }

    /// The unit a module is judged in: the nearest folder above it that `units` names, else the module itself.
    fn unit(&self, path: &Path) -> PathBuf {
        path.ancestors()
            .skip(1)
            .find(|dir| self.spec.units.iter().any(|glob| glob.matches(dir)))
            .map_or_else(|| path.to_owned(), Path::to_owned)
    }

    /// The targets that contain each module, by its index: a target importing it that names it, or a name inside it, in
    /// what its types hold (`Contents`); none when the rule does not ask for `contained`.
    fn holders(&self, graph: &Graph, read: &dyn Fn(&Path) -> Option<String>) -> Vec<Vec<usize>> {
        let nodes = graph.nodes();
        let mut holders = vec![Vec::new(); nodes.len()];
        if !self.spec.contained {
            return holders;
        }
        let target = |at: usize| self.spec.targets.iter().any(|glob| glob.matches(&nodes[at].path));
        graph
            .edges()
            .chunk_by(|a, b| a.from == b.from)
            .filter(|edges| edges.first().is_some_and(|edge| target(edge.from)))
            .for_each(|edges| {
                let from = edges[0].from;
                let Some(text) = read(&nodes[from].path) else {
                    return;
                };
                let contents = Contents::read(&nodes[from].path, &text, nodes[from].within());
                edges
                    .iter()
                    .filter(|edge| edge.to != from && target(edge.to) && contents.holds(&nodes[edge.to].name))
                    .for_each(|edge| holders[edge.to].push(from));
            });
        holders
    }

    /// A module and every target that contains it, through any chain of containers: a breadth-first walk that visits
    /// each module once, so a cycle of containers ends and the walk is bounded by the graph.
    fn contained(at: usize, holders: &[Vec<usize>]) -> Vec<usize> {
        let mut seen = vec![false; holders.len()];
        seen[at] = true;
        let mut reached = vec![at];
        let mut frontier = VecDeque::from([at]);
        while let Some(next) = frontier.pop_front() {
            holders[next].iter().for_each(|&holder| {
                if !std::mem::replace(&mut seen[holder], true) {
                    reached.push(holder);
                    frontier.push_back(holder);
                }
            });
        }
        reached
    }

    /// Every target in scope by its unit, with the entities that read the unit: importers inside the unit left out;
    /// with `contained`, the importers of every target that contains it counted as its own.
    fn served(
        &self,
        graph: &Graph,
        read: &dyn Fn(&Path) -> Option<String>,
    ) -> BTreeMap<PathBuf, (Vec<PathBuf>, BTreeSet<String>)> {
        let nodes = graph.nodes();
        let inside = |globs: &[Glob], path: &Path| globs.iter().any(|glob| glob.matches(path));
        let holders = self.holders(graph, read);
        let mut units: BTreeMap<PathBuf, (Vec<PathBuf>, BTreeSet<String>)> = BTreeMap::new();
        nodes
            .iter()
            .enumerate()
            .filter(|(_, node)| inside(&self.spec.targets, &node.path) && self.scope.admits(&node.path))
            .for_each(|(at, node)| {
                let unit = self.unit(&node.path);
                let own = self.spec.foreign.then(|| self.home(&node.path)).flatten();
                let entities: BTreeSet<String> = Self::contained(at, &holders)
                    .into_iter()
                    .flat_map(|reached| graph.importers(reached))
                    .map(|importer| &nodes[importer].path)
                    .filter(|path| !path.starts_with(&unit))
                    .filter(|path| self.spec.importers.is_empty() || inside(&self.spec.importers, path))
                    .filter_map(|path| self.entity(path))
                    .filter(|entity| own.as_ref() != Some(entity))
                    .collect();
                let entry = units.entry(unit).or_default();
                entry.0.push(node.path.clone());
                entry.1.extend(entities);
            });
        units
    }

    fn spread(&self, graph: &Graph, read: &dyn Fn(&Path) -> Option<String>, sink: &mut Sink) {
        let floor = self.spec.spread.or(self.spec.most.map(|_| 0)).unwrap_or(2);
        let asked = usize::try_from(floor).unwrap_or(2);
        let most = self.spec.most.and_then(|most| usize::try_from(most).ok());
        self.served(graph, read)
            .into_iter()
            .filter(|(_, (_, entities))| entities.len() < asked || most.is_some_and(|most| entities.len() > most))
            .for_each(|(unit, (modules, entities))| {
                let plural = if entities.len() == 1 { "entity" } else { "entities" };
                let what = if modules.len() > 1 || modules.first() != Some(&unit) {
                    format!("{} as a whole ", unit.display())
                } else {
                    String::new()
                };
                let bound = match most {
                    Some(most) if entities.len() > most => format!("at most {most} allowed"),
                    _ => format!(
                        "{} are asked",
                        ["zero", "one", "two", "three", "four"]
                            .get(asked)
                            .copied()
                            .unwrap_or("more")
                    ),
                };
                let detail = format!(
                    "{what}read by {} {plural} ({}), {bound}",
                    entities.len(),
                    entities.iter().cloned().collect::<Vec<_>>().join(", "),
                );
                modules
                    .first()
                    .iter()
                    .for_each(|path| sink.report(&self.rule, path, Sink::origin(), Some(&detail), None));
            });
    }

    /// The line a unit's modules end their docstring with.
    fn line(entities: &BTreeSet<String>) -> String {
        let plural = if entities.len() == 1 { "entity" } else { "entities" };
        let names: Vec<&str> = entities.iter().map(String::as_str).collect();
        format!("{SERVES}{} {plural}: {}.", entities.len(), names.join(", "))
    }

    /// The module's docstring: the first statement, when it is a triple-quoted string.
    fn docstring(text: &str) -> Option<Docstring> {
        let start = text
            .lines()
            .scan(0, |offset, line| {
                let at = *offset;
                *offset += line.len() + 1;
                Some((at, line))
            })
            .find(|(_, line)| {
                let line = line.trim();
                !line.is_empty() && !line.starts_with('#')
            })
            .filter(|(_, line)| line.trim_start().starts_with(QUOTES))
            .map(|(at, line)| at + line.len() - line.trim_start().len() + QUOTES.len())?;
        let end = start + text[start..].find(QUOTES)?;
        Some(Docstring {
            inner: start..end,
            text: text[start..end].to_owned(),
        })
    }

    /// The edit that makes a module's docstring end with the line, or none when it already does.
    fn serving(path: &Path, text: &str, line: &str) -> Option<Edit> {
        let Some(docstring) = Self::docstring(text) else {
            return Some(Edit::Replace {
                path: path.to_owned(),
                bytes: 0..0,
                text: format!("{QUOTES}{line}{QUOTES}\n"),
            });
        };
        let body = docstring.text.trim_end();
        let start = body.rfind("\n\n").map_or(0, |at| at + 2);
        let last = body[start..].trim();
        if last == line {
            return None;
        }
        let kept = if last.starts_with(SERVES) {
            body[..start].trim_end()
        } else {
            body
        };
        let text = if kept.is_empty() {
            line.to_owned()
        } else {
            format!("{kept}\n\n{line}\n")
        };
        Some(Edit::Replace {
            path: path.to_owned(),
            bytes: docstring.inner,
            text,
        })
    }

    fn serves(&self, graph: &Graph, read: &dyn Fn(&Path) -> Option<String>, sink: &mut Sink) {
        self.served(graph, read)
            .into_iter()
            .for_each(|(_, (modules, entities))| {
                let line = Self::line(&entities);
                for path in &modules {
                    let Some(text) = read(path) else {
                        continue;
                    };
                    if let Some(edit) = Self::serving(path, &text, &line) {
                        let fix = Fix {
                            safety: Safety::Safe,
                            edits: vec![edit],
                        };
                        sink.report(
                            &self.rule,
                            path,
                            Sink::origin(),
                            Some(&format!("write `{line}`")),
                            Some(fix),
                        );
                    }
                }
            });
    }

    /// The top-level class names written by two modules of one entity, a finding at each definition.
    fn twice(&self, graph: &Graph, read: &dyn Fn(&Path) -> Option<String>, sink: &mut Sink) {
        let inside =
            |path: &Path| self.spec.targets.is_empty() || self.spec.targets.iter().any(|glob| glob.matches(path));
        let mut seen: BTreeMap<(String, String), Vec<(PathBuf, Span)>> = BTreeMap::new();
        graph
            .nodes()
            .iter()
            .filter(|node| inside(&node.path) && self.scope.admits(&node.path))
            .for_each(|node| {
                let (Some(entity), Some(text)) = (self.entity(&node.path), read(&node.path)) else {
                    return;
                };
                Outline::new(&node.path, &SupportLang::Python.ast_grep(text).root())
                    .classes
                    .values()
                    .for_each(|class| {
                        seen.entry((entity.clone(), class.name.clone()))
                            .or_default()
                            .push((node.path.clone(), class.span.clone()));
                    });
            });
        seen.into_iter()
            .filter(|(_, defined)| defined.len() > 1)
            .for_each(|((_, name), defined)| {
                for (path, span) in &defined {
                    let others: Vec<String> = defined
                        .iter()
                        .filter(|(other, _)| other != path)
                        .map(|(other, _)| other.display().to_string())
                        .collect();
                    let detail = format!("{name} is written again in {}", others.join(", "));
                    sink.report(&self.rule, path, span.clone(), Some(&detail), None);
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
    pub fn new(rules: Vec<GraphRule>, root: PathBuf) -> Self {
        Self { rules, root }
    }

    /// Whether it has a rule to judge: with none, no graph is built.
    #[must_use]
    pub fn judges(&self) -> bool {
        !self.rules.is_empty()
    }
}

impl GraphEngine {
    /// The findings of every rule over the graph, a module's text read by `read` where a rule writes into it.
    pub(crate) fn judge(
        &self,
        graph: &Graph,
        asked: Option<&HashSet<&Path>>,
        read: &dyn Fn(&Path) -> Option<String>,
        sink: &mut Sink,
    ) {
        self.rules.iter().for_each(|rule| match rule.spec.aspect {
            GraphAspect::Cycle => rule.cycles(graph, asked, sink),
            GraphAspect::Orphan => rule.orphans(graph, sink),
            GraphAspect::Edge => rule.edges(graph, asked, sink),
            GraphAspect::Spread => rule.spread(graph, read, sink),
            GraphAspect::Serves => rule.serves(graph, read, sink),
            GraphAspect::Twice => rule.twice(graph, read, sink),
        });
    }
}

impl ProjectEngine for GraphEngine {
    fn check(&self, graph: &Graph, asked: Option<&HashSet<&Path>>, sink: &mut Sink) {
        let read = |path: &Path| fs::read_to_string(self.root.join(path)).ok();
        self.judge(graph, asked, &read, sink);
    }
}
