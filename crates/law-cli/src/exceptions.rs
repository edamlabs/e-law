use std::collections::BTreeSet;
use std::fs;
use std::io::{self, Write};
use std::path::{Path, PathBuf};

use jiff::ZonedDateTime;
use law_engine::{Environment, Run};
use law_model::Finding;

use crate::cli::ExceptionsInitArgs;
use crate::exit::Exit;

const PRAGMA: &str = "law.pragma";
const UNLICENSED: &str = " has no registered exception";
const BARE: &str = "names no rule";
const RENAMED: &str = " is now ";
const REASON: &str = "###";
const TODO: &str = "TODO";
const LOOKBACK: usize = 3;
const PYPROJECT: &str = "pyproject.toml";
const TOOL: &str = "[[tool.law.exception]]";
const TABLE: &str = "[[exception]]";

/// One unlicensed pragma: the rule it names, or none, where it sits, and the reason written above it.
struct Unlicensed {
    rule: Option<String>,
    path: PathBuf,
    line: usize,
    reason: Option<String>,
    lines: Vec<usize>,
}

impl Unlicensed {
    /// The pragma a `law.pragma` finding reports, when it names a rule no exception licenses, a former id (licensed
    /// under the rule's id now: `--fix` respells the pragma), or none; the old form's own finding is not one.
    fn of(finding: &Finding, root: &Path) -> Option<Self> {
        let detail = finding.message.rsplit(": ").next()?;
        let rule = match detail {
            BARE => None,
            _ => Some(
                detail
                    .strip_suffix(UNLICENSED)
                    .or_else(|| detail.split_once(RENAMED).map(|(_, new)| new))?
                    .to_owned(),
            ),
        };
        let line = usize::try_from(finding.span.start.line).ok()?;
        Some(Self {
            rule,
            reason: Self::reason(&root.join(&finding.path), line),
            path: finding.path.clone(),
            line,
            lines: vec![line],
        })
    }

    /// The nearest `### …` line among the few above the pragma's line, its text.
    fn reason(path: &Path, line: usize) -> Option<String> {
        let text = fs::read_to_string(path).ok()?;
        let rows: Vec<&str> = text.lines().collect();
        let at = line.checked_sub(1)?;
        (at.saturating_sub(LOOKBACK)..at)
            .rev()
            .filter_map(|row| rows.get(row))
            .map(|row| row.trim())
            .find_map(|row| row.strip_prefix(REASON))
            .map(|reason| reason.trim().to_owned())
            .filter(|reason| !reason.is_empty())
    }

    /// The pragmas of one file, one rule and one reason folded into one exception, which licenses them all; a bare
    /// pragma stays alone, at its line.
    fn folded(found: Vec<Self>) -> Vec<Self> {
        found.into_iter().fold(Vec::new(), |mut kept: Vec<Self>, pragma| {
            let twin = kept.iter_mut().find(|held| {
                pragma.rule.is_some()
                    && held.rule == pragma.rule
                    && held.path == pragma.path
                    && held.reason == pragma.reason
            });
            match twin {
                Some(held) => held.lines.push(pragma.line),
                None => kept.push(pragma),
            }
            kept
        })
    }

    /// A TOML basic string: JSON's escapes are TOML's.
    fn quoted(text: &str) -> String {
        serde_json::to_string(text).unwrap_or_default()
    }

    fn write(&self, header: &str, out: &mut dyn Write) -> io::Result<()> {
        let path = Self::quoted(&self.path.display().to_string());
        match &self.rule {
            Some(rule) => {
                if self.lines.len() > 1 {
                    let lines: Vec<String> = self.lines.iter().map(ToString::to_string).collect();
                    writeln!(out, "### {} pragmas: lines {}", self.lines.len(), lines.join(", "))?;
                }
                writeln!(out, "{header}")?;
                writeln!(out, "rule = {}", Self::quoted(rule))?;
                writeln!(out, "path = {path}")?;
                writeln!(out, "reach = \"pragma\"")?;
                writeln!(out, "reason = {}", Self::quoted(self.reason.as_deref().unwrap_or(TODO)))?;
                writeln!(out, "approved = \"\"")?;
                writeln!(out)
            }
            None => writeln!(
                out,
                "### {}:{}: a bare pragma names no rule — give it the rule it silences; it is never licensed.\n",
                self.path.display(),
                self.line
            ),
        }
    }
}

impl ExceptionsInitArgs {
    fn scaffolded(&self) -> Result<Exit, Exit> {
        let opened = self.project.open(&[])?;
        let batch = opened.batch()?;
        let now = ZonedDateTime::now();
        let environment = Environment::discover(&opened.loaded.project.root);
        let run = Run::new(&opened.loaded, &opened.selection, now.date(), batch, &environment)
            .map_err(|faults| opened.faults(faults))?;
        let outcome = run.check(&[], now.timestamp());
        let root = opened.root();
        let mut seen = BTreeSet::new();
        let found: Vec<Unlicensed> = outcome
            .report
            .findings
            .iter()
            .filter(|finding| finding.rule.as_str() == PRAGMA)
            .filter_map(|finding| Unlicensed::of(finding, root))
            .filter(|pragma| seen.insert((pragma.rule.clone(), pragma.path.clone(), pragma.line)))
            .collect();
        let pragmas = Unlicensed::folded(found);
        let project = &opened.loaded.project;
        let header = if project.path.file_name().is_some_and(|name| name == PYPROJECT) {
            TOOL
        } else {
            TABLE
        };
        let inline = project.config.exception.len();
        let former: Vec<String> = opened.loaded.exceptions[inline.min(opened.loaded.exceptions.len())..]
            .iter()
            .filter_map(|exception| toml::to_string(exception).ok())
            .collect();
        Exit::emit(|out| {
            if !former.is_empty() {
                writeln!(
                    out,
                    "### The separate exceptions file is the former form: these move into the configuration, then the file and `exceptions = …` go.\n"
                )?;
                former.iter().try_for_each(|body| writeln!(out, "{header}\n{body}"))?;
            }
            writeln!(
                out,
                "### One exception per file, rule and reason of the unlicensed pragmas: sign `approved` for each before it loads, or delete it.\n"
            )?;
            pragmas.iter().try_for_each(|pragma| pragma.write(header, out))
        })?;
        Ok(Exit::Clean)
    }

    /// One `[[exception]]` per file, rule and reason of the project's unlicensed pragmas, to stdout: its reason taken
    /// from the `### …` line above each, `approved` left for the owner to sign.
    #[must_use]
    pub fn run(&self) -> Exit {
        self.scaffolded().unwrap_or_else(|exit| exit)
    }
}
