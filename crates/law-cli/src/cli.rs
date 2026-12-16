use std::path::PathBuf;

use clap::{Args, Parser, Subcommand, ValueEnum};
use law_config::Source;
use law_model::{Kind, Selector};
use law_report::{Format, Output, Table};

use crate::asked::Asked;
use crate::mirror::Destination;

/// The command line.
#[derive(Debug, Parser)]
#[command(
    name = "law",
    version,
    about = "Checks a project against its law",
    arg_required_else_help = true
)]
pub struct Cli {
    /// The command.
    #[command(subcommand)]
    pub command: Command,
    /// Say on stderr what the run counted: the classes the `members` engine judged and skipped.
    #[arg(short, long, global = true)]
    pub verbose: bool,
}

/// What `law` is asked to do.
#[derive(Debug, Subcommand)]
pub enum Command {
    /// Check the project and report what breaks its law.
    Check(CheckArgs),
    /// Prove every selected rule against its own cases.
    Test(TestArgs),
    /// Show a rule, or list the selected rules.
    Rule(RuleArgs),
    /// Print the JSON Schema of a file the tool reads or writes.
    Schema(SchemaArgs),
    /// Write a saved JSON report in another format.
    Report(ReportArgs),
    /// Count the rules by the values of a tag, and list what stays prose.
    Coverage(CoverageArgs),
    /// Install, remove or look for e-law's hooks in a harness (Claude Code, `OpenCode`), for the user or the project.
    Hooks(HooksArgs),
    /// The hook a harness runs: `edit` after a tool touched a file, `stop` when the turn ends.
    Hook(HookArgs),
    /// The catalogs: those the project tracks, one's contents, the configuration's verified.
    Catalog(CatalogArgs),
    /// Scaffold the exceptions a project owes.
    #[command(subcommand)]
    Exceptions(ExceptionsCommand),
    /// Scaffold the registry of entities a project owes.
    #[command(subcommand)]
    Entities(EntitiesCommand),
    /// The seal of the exceptions: the text the owner signs, and whether the signature holds.
    #[command(subcommand)]
    Seal(SealCommand),
    /// Print the profiles a project runs: the catalogue's defaults with the project's own, each entry with its origin.
    Profile(ProfileArgs),
}

/// The project a command works on, and the rules it selects.
#[derive(Debug, Default, Args)]
pub struct ProjectArgs {
    /// The rules selected, replacing the configuration's; a comma list or a repeated flag.
    #[arg(long, value_delimiter = ',')]
    pub select: Vec<Selector>,
    /// The rules ignored, replacing the configuration's; a comma list or a repeated flag.
    #[arg(long, value_delimiter = ',')]
    pub ignore: Vec<Selector>,
    /// The rules whose findings are errors, over the configuration's `[rules]`; a comma list or a repeated flag.
    #[arg(long, value_delimiter = ',')]
    pub error: Vec<Selector>,
    /// The rules whose findings are warnings, over the configuration's `[rules]`; a comma list or a repeated flag.
    #[arg(long, value_delimiter = ',')]
    pub warn: Vec<Selector>,
    /// The configuration file, instead of the one discovered from the working directory.
    #[arg(long)]
    pub config: Option<PathBuf>,
}

/// How `law check` turns its findings into an exit code, as ty does.
#[derive(Debug, Args)]
pub struct Exits {
    /// Exit 0 whatever is found; a fault still exits 2.
    #[arg(long, conflicts_with = "error_on_warning")]
    pub exit_zero: bool,
    /// Exit 1 on any finding, a warning included.
    #[arg(long)]
    pub error_on_warning: bool,
}

/// The arguments of `law check`.
#[derive(Debug, Args)]
#[group(id = "fixing", multiple = true)]
pub struct CheckArgs {
    /// The paths checked; none, the configured roots.
    pub paths: Vec<PathBuf>,
    /// How the exit code reads the findings.
    #[command(flatten)]
    pub exits: Exits,
    /// Only the per-file engines and the tree: no graph, ty or tach rule — what an edit hook runs.
    #[arg(long)]
    pub fast: bool,
    /// The project and the selection.
    #[command(flatten)]
    pub project: ProjectArgs,
    /// How the report is written: text, json, sarif or md.
    #[arg(long, default_value_t = Output::Text)]
    pub output_format: Output,
    /// Apply the safe fixes, then check again, until none applies.
    #[arg(long, group = "fixing")]
    pub fix: bool,
    /// Apply the unsafe fixes too.
    #[arg(long, requires = "fixing")]
    pub unsafe_fixes: bool,
    /// Fix a copy of the project, never the project: the copy lands in DIR, `<root>_fixed` beside the root when none
    /// is given, and the check runs again on it. Give DIR as `--fix-into=DIR`, or after the paths.
    #[arg(long, value_name = "DIR", num_args = 0..=1, default_missing_value = "", group = "fixing")]
    pub fix_into: Option<Destination>,
}

/// The arguments of `law test`.
#[derive(Debug, Args)]
pub struct TestArgs {
    /// The project and the selection.
    #[command(flatten)]
    pub project: ProjectArgs,
    /// The catalogues tested, tracked names (`.law/catalog/<name>/`) or directories, replacing the configuration's; no configuration needed.
    #[arg(long = "catalog", alias = "catalogue")]
    pub catalogues: Vec<Source>,
    /// How the trials are written: text or json.
    #[arg(long, default_value_t = Format::Text)]
    pub output_format: Format,
}

/// The arguments of `law rule`.
#[derive(Debug, Args)]
pub struct RuleArgs {
    /// The rule shown; none, every selected rule listed.
    pub id: Option<Asked>,
    /// The project and the selection.
    #[command(flatten)]
    pub project: ProjectArgs,
    /// The catalogues read, tracked names (`.law/catalog/<name>/`) or directories, replacing the configuration's; no configuration needed.
    #[arg(long = "catalog", alias = "catalogue")]
    pub catalogues: Vec<Source>,
    /// How the rule is written: text or json.
    #[arg(long, default_value_t = Format::Text)]
    pub output_format: Format,
}

/// The arguments of `law hooks`.
#[derive(Debug, Args)]
pub struct HooksArgs {
    /// What it does.
    #[command(subcommand)]
    pub command: HooksCommand,
    /// The harnesses; none, both.
    #[arg(long, global = true, value_delimiter = ',')]
    pub harness: Vec<Harness>,
    /// Where: the user's own configuration, or the project's.
    #[arg(long, global = true, value_enum, default_value_t = Scope::Project)]
    pub scope: Scope,
    /// The command the hooks call `law` by: on PATH by default, `uv run law` for a project's pinned one.
    #[arg(long, global = true, default_value = "law")]
    pub law: String,
}

/// What `law hooks` does.
#[derive(Debug, Clone, Copy, Subcommand)]
pub enum HooksCommand {
    /// Write e-law's hooks: Claude Code's settings, or `OpenCode`'s plugin.
    Install,
    /// Remove e-law's hooks, and only them.
    Uninstall,
    /// Say where e-law's hooks are installed.
    Status,
}

/// A harness e-law installs its hooks in.
#[derive(Debug, Clone, Copy, PartialEq, Eq, ValueEnum)]
pub enum Harness {
    /// Claude Code: `PostToolUse` and `Stop` in `settings.json`.
    Claude,
    /// `OpenCode`: a server plugin, `e-law.js`.
    Opencode,
}

/// Where hooks are installed.
#[derive(Debug, Clone, Copy, PartialEq, Eq, ValueEnum)]
pub enum Scope {
    /// The user's: `~/.claude/settings.json`, `~/.config/opencode/plugins/`.
    User,
    /// The project's: `.claude/settings.json`, `.opencode/plugins/`.
    Project,
}

/// The arguments of `law hook`.
#[derive(Debug, Args)]
pub struct HookArgs {
    /// Which hook.
    #[command(subcommand)]
    pub command: HookCommand,
}

/// Which hook a harness runs; each reads the harness's JSON on stdin.
#[derive(Debug, Clone, Copy, Subcommand)]
pub enum HookCommand {
    /// After an edit: the fast check of the file it touched.
    Edit,
    /// At the end of a turn: the whole check.
    Stop,
}

/// The arguments of `law catalog`.
#[derive(Debug, Args)]
pub struct CatalogArgs {
    /// What it does.
    #[command(subcommand)]
    pub command: CatalogCommand,
    /// The project and the selection.
    #[command(flatten)]
    pub project: ProjectArgs,
    /// How it is written: text or json.
    #[arg(long, global = true, default_value_t = Format::Text)]
    pub output_format: Format,
}

/// What `law catalog` does.
#[derive(Debug, Subcommand)]
pub enum CatalogCommand {
    /// Every catalog the project tracks, in `.law/catalog/`.
    List,
    /// One catalog's contents: its version, rules by set, profiles.
    Show {
        /// The catalog's name (`.law/catalog/<name>/`), or a directory.
        name: String,
    },
    /// The configuration's catalogs, loaded, each with its digest.
    Verify,
}

/// What `law exceptions` does.
#[derive(Debug, Subcommand)]
pub enum ExceptionsCommand {
    /// Print one `[[exception]]` per file, rule and reason of the unlicensed pragmas, its reason from the `###` line
    /// above them, `approved` empty.
    Init(ExceptionsInitArgs),
}

/// What `law entities` does.
#[derive(Debug, Subcommand)]
pub enum EntitiesCommand {
    /// Print the registry of the entities the project holds today — every class bearing a nature's surname, every folder
    /// of a layer — as `[entities]` (`[tool.law.entities]` in pyproject.toml), for the owner to review and sign.
    Init(EntitiesInitArgs),
}

/// What `law seal` does.
#[derive(Debug, Subcommand)]
pub enum SealCommand {
    /// Print the canonical text of the exceptions and the pragma counts, what `ssh-keygen -Y sign` signs on stdin.
    Canonical(SealArgs),
    /// Verify the signature against the canonical text and the allowed signers; the exit code says whether it holds.
    Verify(SealArgs),
}

/// The arguments of `law seal`.
#[derive(Debug, Args)]
pub struct SealArgs {
    /// The project.
    #[command(flatten)]
    pub project: ProjectArgs,
}

/// The arguments of `law entities init`.
#[derive(Debug, Args)]
pub struct EntitiesInitArgs {
    /// The project and the selection.
    #[command(flatten)]
    pub project: ProjectArgs,
}

/// The arguments of `law exceptions init`.
#[derive(Debug, Args)]
pub struct ExceptionsInitArgs {
    /// The project and the selection.
    #[command(flatten)]
    pub project: ProjectArgs,
}

/// The arguments of `law profile`.
#[derive(Debug, Args)]
pub struct ProfileArgs {
    /// The kinds shown; none, every kind a catalogue declares.
    pub kinds: Vec<Kind>,
    /// The project and the selection.
    #[command(flatten)]
    pub project: ProjectArgs,
    /// The catalogues read, tracked names (`.law/catalog/<name>/`) or directories, replacing the configuration's; no configuration needed.
    #[arg(long = "catalog", alias = "catalogue")]
    pub catalogues: Vec<Source>,
    /// How the profiles are written: text or json.
    #[arg(long, default_value_t = Format::Text)]
    pub output_format: Format,
}

/// The arguments of `law report`.
#[derive(Debug, Args)]
pub struct ReportArgs {
    /// The report, as `law check --output-format json` wrote it.
    pub path: PathBuf,
    /// How it is written: text, json, sarif or md.
    #[arg(long, default_value_t = Output::Text)]
    pub format: Output,
}

/// The arguments of `law coverage`.
#[derive(Debug, Args)]
pub struct CoverageArgs {
    /// The tag key the rules are counted by.
    #[arg(long, default_value = "law")]
    pub by: String,
    /// The project and the selection.
    #[command(flatten)]
    pub project: ProjectArgs,
    /// The catalogues counted, tracked names (`.law/catalog/<name>/`) or directories, replacing the configuration's; no configuration needed.
    #[arg(long = "catalog", alias = "catalogue")]
    pub catalogues: Vec<Source>,
    /// How the table is written: text, md or json.
    #[arg(long, default_value_t = Table::Text)]
    pub output_format: Table,
}

/// The arguments of `law schema`.
#[derive(Debug, Args)]
pub struct SchemaArgs {
    /// The schema printed; none, all five keyed by name.
    pub name: Option<SchemaName>,
}

/// The files `law schema` describes.
#[derive(Debug, Clone, Copy, PartialEq, Eq, ValueEnum)]
pub enum SchemaName {
    /// `law.toml`, or `[tool.law]`.
    Config,
    /// A catalogue's rule file.
    Rules,
    /// A catalogue's profile file.
    Profiles,
    /// An exceptions file.
    Exceptions,
    /// A run's report.
    Report,
}
