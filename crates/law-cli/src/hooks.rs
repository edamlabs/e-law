use std::env;
use std::fs;
use std::path::{Path, PathBuf};

use serde_json::{Map, Value, json};

use crate::cli::{Harness, HooksArgs, HooksCommand, Scope};
use crate::exit::Exit;

const PLUGIN: &str = include_str!("opencode.js");
const LAW: &str = "__LAW__";
const EDIT: &str = "hook edit";
const STOP: &str = "hook stop";
const HOOKS: &str = "hooks";
const POST: &str = "PostToolUse";
const STOPPED: &str = "Stop";
const MATCHER: &str = "Edit|Write|MultiEdit|NotebookEdit";
const PLUGIN_FILE: &str = "e-law.js";

/// Where a harness's hooks are written, by scope.
struct Target {
    path: PathBuf,
}

impl Target {
    fn home() -> Result<PathBuf, Exit> {
        env::var_os("HOME")
            .map(PathBuf::from)
            .ok_or_else(|| Exit::faults(["HOME is not set"]))
    }

    fn of(harness: Harness, scope: Scope) -> Result<Self, Exit> {
        let cwd = env::current_dir().map_err(|error| Exit::faults([error]))?;
        let path = match (harness, scope) {
            (Harness::Claude, Scope::User) => Self::home()?.join(".claude/settings.json"),
            (Harness::Claude, Scope::Project) => cwd.join(".claude/settings.json"),
            (Harness::Opencode, Scope::User) => Self::home()?.join(".config/opencode/plugins").join(PLUGIN_FILE),
            (Harness::Opencode, Scope::Project) => cwd.join(".opencode/plugins").join(PLUGIN_FILE),
        };
        Ok(Self { path })
    }
}

impl HooksArgs {
    fn command(&self, hook: &str) -> String {
        format!("{} {hook}", self.law)
    }

    /// Whether a hook group of Claude's settings runs one of e-law's commands.
    fn ours(&self, group: &Value) -> bool {
        group[HOOKS].as_array().is_some_and(|hooks| {
            hooks.iter().any(|hook| {
                hook["command"]
                    .as_str()
                    .is_some_and(|command| command == self.command(EDIT) || command == self.command(STOP))
            })
        })
    }

    fn read(path: &Path) -> Result<(Value, bool), Exit> {
        match fs::read_to_string(path) {
            Ok(text) => serde_json::from_str(&text)
                .map(|value| (value, text.ends_with('\n')))
                .map_err(|error| Exit::faults([format!("{}: {error}", path.display())])),
            Err(_) => Ok((Value::Object(Map::new()), true)),
        }
    }

    fn write(path: &Path, value: &Value, newline: bool) -> Result<(), Exit> {
        let fault = |error: std::io::Error| Exit::faults([format!("{}: {error}", path.display())]);
        if let Some(dir) = path.parent() {
            fs::create_dir_all(dir).map_err(fault)?;
        }
        let mut text = serde_json::to_string_pretty(value).map_err(|error| Exit::faults([error]))?;
        if newline {
            text.push('\n');
        }
        fs::write(path, text).map_err(fault)
    }

    /// e-law's two groups put in Claude's settings, the rest untouched; a group already there is not doubled.
    fn claude_install(&self, path: &Path) -> Result<(), Exit> {
        let (mut settings, newline) = Self::read(path)?;
        let root = settings
            .as_object_mut()
            .ok_or_else(|| Exit::faults([format!("{}: not a JSON object", path.display())]))?;
        let hooks = root.entry(HOOKS).or_insert_with(|| json!({}));
        let wanted = [
            (
                POST,
                json!({"matcher": MATCHER, "hooks": [{"type": "command", "command": self.command(EDIT)}]}),
            ),
            (
                STOPPED,
                json!({"hooks": [{"type": "command", "command": self.command(STOP)}]}),
            ),
        ];
        for (event, group) in wanted {
            let groups = hooks
                .as_object_mut()
                .ok_or_else(|| Exit::faults([format!("{}: `hooks` is not an object", path.display())]))?
                .entry(event)
                .or_insert_with(|| json!([]));
            if let Some(list) = groups.as_array_mut()
                && !list.iter().any(|existing| existing == &group)
            {
                list.push(group);
            }
        }
        Self::write(path, &settings, newline)
    }

    /// e-law's groups taken out of Claude's settings; an event left empty, and `hooks` left empty, go with them.
    fn claude_uninstall(&self, path: &Path) -> Result<(), Exit> {
        if !path.is_file() {
            return Ok(());
        }
        let (mut settings, newline) = Self::read(path)?;
        if let Some(hooks) = settings.get_mut(HOOKS).and_then(Value::as_object_mut) {
            for event in [POST, STOPPED] {
                if let Some(list) = hooks.get_mut(event).and_then(Value::as_array_mut) {
                    list.retain(|group| !self.ours(group));
                    if list.is_empty() {
                        hooks.remove(event);
                    }
                }
            }
            if hooks.is_empty()
                && let Some(root) = settings.as_object_mut()
            {
                root.remove(HOOKS);
            }
        }
        Self::write(path, &settings, newline)
    }

    fn claude_installed(&self, path: &Path) -> bool {
        Self::read(path).is_ok_and(|(settings, _)| {
            [POST, STOPPED].iter().all(|event| {
                settings[HOOKS][*event]
                    .as_array()
                    .is_some_and(|list| list.iter().any(|group| self.ours(group)))
            })
        })
    }

    fn act(&self, harness: Harness, scope: Scope) -> Result<String, Exit> {
        let target = Target::of(harness, scope)?;
        let path = &target.path;
        let shown = path.display();
        match (&self.command, harness) {
            (HooksCommand::Install, Harness::Claude) => {
                self.claude_install(path)?;
                Ok(format!("installed: claude, {scope:?} — {shown}"))
            }
            (HooksCommand::Install, Harness::Opencode) => {
                Self::write_plugin(path, &PLUGIN.replace(LAW, &self.law))?;
                Ok(format!("installed: opencode, {scope:?} — {shown}"))
            }
            (HooksCommand::Uninstall, Harness::Claude) => {
                self.claude_uninstall(path)?;
                Ok(format!("uninstalled: claude, {scope:?} — {shown}"))
            }
            (HooksCommand::Uninstall, Harness::Opencode) => {
                if path.is_file() {
                    fs::remove_file(path).map_err(|error| Exit::faults([format!("{shown}: {error}")]))?;
                }
                Ok(format!("uninstalled: opencode, {scope:?} — {shown}"))
            }
            (HooksCommand::Status, Harness::Claude) => {
                let state = if self.claude_installed(path) {
                    "installed"
                } else {
                    "absent"
                };
                Ok(format!("claude, {scope:?}: {state} — {shown}"))
            }
            (HooksCommand::Status, Harness::Opencode) => {
                let state = if path.is_file() { "installed" } else { "absent" };
                Ok(format!("opencode, {scope:?}: {state} — {shown}"))
            }
        }
    }

    fn write_plugin(path: &Path, text: &str) -> Result<(), Exit> {
        let fault = |error: std::io::Error| Exit::faults([format!("{}: {error}", path.display())]);
        if let Some(dir) = path.parent() {
            fs::create_dir_all(dir).map_err(fault)?;
        }
        fs::write(path, text).map_err(fault)
    }

    /// e-law's hooks installed in, removed from, or looked for in each harness asked, at the scope asked.
    #[must_use]
    pub fn run(&self) -> Exit {
        let harnesses: Vec<Harness> = if self.harness.is_empty() {
            vec![Harness::Claude, Harness::Opencode]
        } else {
            self.harness.clone()
        };
        let done: Result<Vec<String>, Exit> = harnesses.iter().map(|harness| self.act(*harness, self.scope)).collect();
        match done {
            Ok(lines) => Exit::emit(|out| lines.iter().try_for_each(|line| writeln!(out, "{line}")))
                .map_or_else(|exit| exit, |()| Exit::Clean),
            Err(exit) => exit,
        }
    }
}
