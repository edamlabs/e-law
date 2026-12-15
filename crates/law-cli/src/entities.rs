use jiff::ZonedDateTime;
use law_engine::{Environment, Run};
use law_model::{Check, Selector};

use crate::cli::EntitiesInitArgs;
use crate::exit::Exit;

const PYPROJECT: &str = "pyproject.toml";
const TOOL: &str = "[tool.law.entities]";
const TABLE: &str = "[entities]";

impl EntitiesInitArgs {
    fn scaffolded(&self) -> Result<Exit, Exit> {
        let mut opened = self.project.open(&[])?;
        // ### The registry is read off the entity rules, whatever the project selects.
        opened.selection.select = opened
            .loaded
            .catalogues
            .iter()
            .flat_map(|catalogue| &catalogue.rules)
            .filter(|rule| matches!(rule.check, Check::Entity(_)))
            .map(|rule| Selector::Id(rule.id.clone()))
            .collect();
        opened.selection.ignore.clear();
        let batch = opened.batch()?;
        let now = ZonedDateTime::now();
        let environment = Environment::discover(&opened.loaded.project.root);
        let run = Run::new(&opened.loaded, &opened.selection, now.date(), batch, &environment)
            .map_err(|faults| opened.faults(faults))?;
        let (entities, faults) = run.entities();
        if !faults.is_empty() {
            return Err(opened.faults(faults));
        }
        let project = &opened.loaded.project;
        let header = if project.path.file_name().is_some_and(|name| name == PYPROJECT) {
            TOOL
        } else {
            TABLE
        };
        let body = toml::to_string_pretty(&entities).map_err(|error| Exit::faults([error]))?;
        Exit::emit(|out| {
            writeln!(
                out,
                "### The entities the project holds today: review each, then sign the registry with the exceptions.\n"
            )?;
            writeln!(out, "{header}\n{body}")
        })?;
        Ok(Exit::Clean)
    }

    /// The registry of the entities the project holds as it stands, as the configuration writes it, to stdout: every
    /// class that bears a nature's surname and every folder of a layer, for the owner to review and sign.
    #[must_use]
    pub fn run(&self) -> Exit {
        self.scaffolded().unwrap_or_else(|exit| exit)
    }
}
