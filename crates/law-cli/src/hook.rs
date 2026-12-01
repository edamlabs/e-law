use std::env;
use std::io::{self, Read, Write};
use std::path::{Path, PathBuf};

use jiff::ZonedDateTime;
use law_config::discover;
use law_engine::{Environment, Run};
use law_model::{Finding, Severity};
use serde_json::Value;

use crate::cli::{HookArgs, HookCommand, ProjectArgs};
use crate::exit::Exit;

/// The most findings a stop hook names; the rest are counted.
const SHOWN: usize = 20;
const FILE_PATH: &str = "file_path";
const NOTEBOOK_PATH: &str = "notebook_path";

/// What the harness sent: where it runs, the file a tool touched, whether a stop hook already reopened the turn.
struct Payload {
    cwd: PathBuf,
    file: Option<PathBuf>,
    reopened: bool,
}

impl Payload {
    fn read() -> Self {
        let mut text = String::new();
        let _ = io::stdin().read_to_string(&mut text);
        let value: Value = serde_json::from_str(&text).unwrap_or(Value::Null);
        let cwd = value["cwd"]
            .as_str()
            .map(PathBuf::from)
            .or_else(|| env::current_dir().ok())
            .unwrap_or_default();
        let input = &value["tool_input"];
        let file = [FILE_PATH, NOTEBOOK_PATH]
            .iter()
            .find_map(|key| input[*key].as_str())
            .map(|path| cwd.join(path));
        Self {
            cwd,
            file,
            reopened: value["stop_hook_active"].as_bool().unwrap_or(false),
        }
    }
}

impl HookArgs {
    /// The errors of a check from the harness's working directory, over the paths given (none, the roots): fast for
    /// an edit, whole at a stop. None when the directory has no configuration: the hook stays silent.
    fn errors(cwd: &Path, paths: &[PathBuf], fast: bool) -> Result<Option<Vec<Finding>>, Exit> {
        if !matches!(discover(cwd), Ok(Some(_))) {
            return Ok(None);
        }
        let project = ProjectArgs::default();
        let mut opened = project.open_in(cwd.to_owned(), None, &[])?;
        opened.selection.fast = fast;
        let batch = opened.batch()?;
        let now = ZonedDateTime::now();
        let environment = Environment::discover(&opened.loaded.project.root);
        let run = Run::new(&opened.loaded, &opened.selection, now.date(), batch, &environment)
            .map_err(|faults| opened.faults(faults))?;
        let outcome = run.check(paths, now.timestamp());
        Ok(Some(
            outcome
                .report
                .findings
                .into_iter()
                .filter(|finding| finding.severity == Severity::Error)
                .collect(),
        ))
    }

    fn counted(count: usize) -> String {
        if count == 1 {
            "1 error".to_owned()
        } else {
            format!("{count} errors")
        }
    }

    /// The findings on stderr under a head, at most `SHOWN`, and exit 2: what a harness feeds back to the model.
    fn told(head: &str, findings: &[Finding]) -> Exit {
        let mut err = io::stderr().lock();
        let _ = writeln!(err, "{head}");
        findings.iter().take(SHOWN).for_each(|finding| {
            let _ = writeln!(
                err,
                "{}:{}:{}: {} {}",
                finding.path.display(),
                finding.span.start.line,
                finding.span.start.column,
                finding.rule,
                finding.message
            );
        });
        if findings.len() > SHOWN {
            let _ = writeln!(
                err,
                "… and {} more: `law check` lists them all.",
                findings.len() - SHOWN
            );
        }
        Exit::Fault
    }

    fn edit(payload: &Payload) -> Result<Exit, Exit> {
        let Some(file) = &payload.file else {
            return Ok(Exit::Clean);
        };
        let found = Self::errors(&payload.cwd, std::slice::from_ref(file), true)?;
        Ok(match found {
            Some(errors) if !errors.is_empty() => Self::told(
                &format!(
                    "e-law: {} breaks its law ({}) — fix it before going on:",
                    file.display(),
                    Self::counted(errors.len())
                ),
                &errors,
            ),
            _ => Exit::Clean,
        })
    }

    fn stop(payload: &Payload) -> Result<Exit, Exit> {
        if payload.reopened {
            return Ok(Exit::Clean);
        }
        let found = Self::errors(&payload.cwd, &[], false)?;
        Ok(match found {
            Some(errors) if !errors.is_empty() => Self::told(
                &format!(
                    "e-law: the project breaks its law ({}) — fix them, or license each in the exceptions registry:",
                    Self::counted(errors.len())
                ),
                &errors,
            ),
            _ => Exit::Clean,
        })
    }

    /// The hook a harness runs: after an edit, the fast check of the file; at a stop, the whole check. An error
    /// exits 2 with the findings on stderr, which the harness feeds back to the model; anything else exits 0.
    #[must_use]
    pub fn run(&self) -> Exit {
        let payload = Payload::read();
        let done = match self.command {
            HookCommand::Edit => Self::edit(&payload),
            HookCommand::Stop => Self::stop(&payload),
        };
        done.unwrap_or_else(|exit| exit)
    }
}
