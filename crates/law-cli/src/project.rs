use std::env;
use std::fmt::Display;
use std::fs;
use std::path::{Path, PathBuf};

use law_config::{Config, Loaded, Project, Selection, Source, discover, load};
use law_engine::{BatchEngine, CaseEngine};
use law_external::{RuffEngine, TachEngine, TyEngine};
use law_model::{Level, Rooted};

use crate::builtin::{Builtin, NAMES};
use crate::cli::ProjectArgs;
use crate::exit::Exit;
use crate::installed::Installed;

/// A project opened for a command: the working directory, what was loaded, and the rules selected.
pub struct Opened {
    /// The working directory.
    pub cwd: PathBuf,
    /// The configuration and its catalogues and exceptions.
    pub loaded: Loaded,
    /// The rules selected.
    pub selection: Selection,
    roots: Vec<PathBuf>,
}

impl Opened {
    fn roots(root: &Path) -> Vec<PathBuf> {
        let canonical = fs::canonicalize(root).ok();
        [Some(root.to_owned()), canonical].into_iter().flatten().collect()
    }

    fn rooted<F: Rooted>(roots: &[PathBuf], fault: F) -> F {
        roots.iter().fold(fault, |fault, root| fault.rooted(root))
    }

    /// Every fault on stderr, its paths relative to the project root where inside it; the exit of a fault.
    pub fn faults<F: Rooted + Display>(&self, faults: impl IntoIterator<Item = F>) -> Exit {
        Exit::faults(faults.into_iter().map(|fault| Self::rooted(&self.roots, fault)))
    }

    fn boxed<E: BatchEngine + 'static>(engine: Option<E>) -> Option<Box<dyn BatchEngine>> {
        engine.map(|engine| Box::new(engine) as Box<dyn BatchEngine>)
    }

    /// The external engines the selected rules need, ruff's, ty's then tach's; the exit of a fault when a tool is
    /// missing.
    ///
    /// # Errors
    /// The exit of a fault, its faults already on stderr.
    pub fn batch(&self) -> Result<Vec<Box<dyn BatchEngine>>, Exit> {
        let engines = [
            RuffEngine::new(&self.loaded, &self.selection).map(Self::boxed),
            TyEngine::new(&self.loaded, &self.selection).map(Self::boxed),
            TachEngine::new(&self.loaded, &self.selection).map(Self::boxed),
        ];
        let (found, faults): (Vec<_>, Vec<_>) = engines.into_iter().partition(Result::is_ok);
        if faults.is_empty() {
            Ok(found.into_iter().flatten().flatten().collect())
        } else {
            Err(self.faults(faults.into_iter().filter_map(Result::err)))
        }
    }

    /// The engines that prove external rules on snippets: ruff's; the exit of a fault when it is missing.
    ///
    /// # Errors
    /// The exit of a fault, its faults already on stderr.
    pub fn cases(&self) -> Result<Vec<Box<dyn CaseEngine>>, Exit> {
        RuffEngine::new(&self.loaded, &self.selection)
            .map(|linter| {
                linter
                    .map(|engine| Box::new(engine) as Box<dyn CaseEngine>)
                    .into_iter()
                    .collect()
            })
            .map_err(|fault| self.faults([fault]))
    }

    /// The engines that prove external rules on the files of a case, a project of its own: ty's and tach's; the exit
    /// of a fault when a tool is missing.
    ///
    /// # Errors
    /// The exit of a fault, its faults already on stderr.
    pub fn projects(&self) -> Result<Vec<Box<dyn BatchEngine>>, Exit> {
        let engines = [
            TyEngine::new(&self.loaded, &self.selection).map(Self::boxed),
            TachEngine::new(&self.loaded, &self.selection).map(Self::boxed),
        ];
        let (found, faults): (Vec<_>, Vec<_>) = engines.into_iter().partition(Result::is_ok);
        if faults.is_empty() {
            Ok(found.into_iter().flatten().flatten().collect())
        } else {
            Err(self.faults(faults.into_iter().filter_map(Result::err)))
        }
    }

    /// The project root.
    pub fn root(&self) -> &Path {
        &self.loaded.project.root
    }
}

impl ProjectArgs {
    fn project(cwd: &Path, config: Option<&Path>, catalogues: &[Source]) -> Result<Project, Exit> {
        let found = config.map_or_else(
            || discover(cwd),
            |path| Project::read(&cwd.join(path)).map_err(|fault| vec![fault]),
        );
        let given = (!catalogues.is_empty()).then(|| {
            catalogues
                .iter()
                .map(|source| match source {
                    Source::Dir(dir) => Source::Dir(cwd.join(dir)),
                    Source::Builtin(_) => source.clone(),
                })
                .collect::<Vec<_>>()
        });
        match (found, given) {
            (Ok(Some(mut project)), Some(given)) => {
                project.config.catalog = given;
                Ok(project)
            }
            (Ok(Some(project)), None) => Ok(project),
            (Ok(None), Some(given)) => Ok(Project {
                root: cwd.to_owned(),
                path: cwd.to_owned(),
                config: Config {
                    catalog: given,
                    ..Config::default()
                },
            }),
            (Ok(None), None) => Err(Exit::faults([format!(
                "{}: no law.toml, nor a pyproject.toml with [tool.law], here or above",
                cwd.display()
            )])),
            (Err(faults), _) => Err(Exit::faults(faults)),
        }
    }

    /// The project discovered or named, loaded, and its selection, the command line's replacing the configuration's;
    /// catalogues given replace the configuration's, and stand for it when there is none.
    ///
    /// # Errors
    /// The exit of a fault, its faults already on stderr.
    pub fn open(&self, catalogues: &[Source]) -> Result<Opened, Exit> {
        let cwd = env::current_dir().map_err(|error| Exit::faults([error]))?;
        self.open_in(cwd, self.config.as_deref(), catalogues)
    }

    /// The project opened as from another working directory, and from the configuration file named: the copy of a
    /// project is opened as the project was.
    ///
    /// # Errors
    /// The exit of a fault, its faults already on stderr.
    pub fn open_in(&self, cwd: PathBuf, config: Option<&Path>, catalogues: &[Source]) -> Result<Opened, Exit> {
        let project = Self::project(&cwd, config, catalogues)?;
        let roots = Opened::roots(&project.root);
        let installed = Installed::discover(&project.root);
        let twice = installed.twice(&NAMES);
        if !twice.is_empty() {
            return Err(Exit::faults(twice));
        }
        let resolve = |name: &str| Builtin::resolve(name).or_else(|| installed.resolve(name));
        let loaded = load(&project, &resolve)
            .map_err(|faults| Exit::faults(faults.into_iter().map(|fault| Opened::rooted(&roots, fault))))?;
        let given = |selectors: &Vec<_>| (!selectors.is_empty()).then(|| selectors.clone());
        let mut selection = Selection::new(&project.config, given(&self.select), given(&self.ignore));
        selection.levels.given = self
            .warn
            .iter()
            .map(|selector| (selector.clone(), Level::Warn))
            .chain(self.error.iter().map(|selector| (selector.clone(), Level::Error)))
            .collect();
        Ok(Opened {
            cwd,
            loaded,
            selection,
            roots,
        })
    }
}
