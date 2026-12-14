use jiff::ZonedDateTime;
use law_engine::{Environment, Outcome, Run};

use crate::cli::SealArgs;
use crate::exit::Exit;

const UNSET: &str = "no seal: the configuration has no `[seal]` (`[tool.law.seal]` in pyproject.toml)";
const SEALED: &str = "sealed\n";

impl SealArgs {
    /// The whole tree read for its pragmas, no rule selected: the seal is of the exceptions and the pragmas, never of
    /// what a rule finds, and no external tool need run.
    fn outcome(&self) -> Result<Outcome, Exit> {
        let mut opened = self.project.open(&[])?;
        opened.selection.select.clear();
        let batch = opened.batch()?;
        let now = ZonedDateTime::now();
        let environment = Environment::discover(&opened.loaded.project.root);
        let run = Run::new(&opened.loaded, &opened.selection, now.date(), batch, &environment)
            .map_err(|faults| opened.faults(faults))?;
        Ok(run.check(&[], now.timestamp()))
    }

    fn canonicalized(&self) -> Result<Exit, Exit> {
        let outcome = self.outcome()?;
        Exit::emit(|out| out.write_all(outcome.canonical.as_bytes()))?;
        Ok(Exit::Clean)
    }

    fn verified(&self) -> Result<Exit, Exit> {
        let outcome = self.outcome()?;
        match outcome.sealing.ok_or_else(|| Exit::faults([UNSET]))? {
            Ok(()) => Exit::emit(|out| out.write_all(SEALED.as_bytes())).map(|()| Exit::Clean),
            Err(detail) => {
                Exit::faults([detail]);
                Ok(Exit::Findings)
            }
        }
    }

    /// The canonical text to stdout, for the owner to sign.
    #[must_use]
    pub fn canonical(&self) -> Exit {
        self.canonicalized().unwrap_or_else(|exit| exit)
    }

    /// Whether the signature holds: `sealed`, or the refusal on stderr and exit 1.
    #[must_use]
    pub fn verify(&self) -> Exit {
        self.verified().unwrap_or_else(|exit| exit)
    }
}
