mod common;

use std::fs;
use std::process::Command;

use common::{Out, Outcome, Project};

const SETTINGS: &str = "{\n  \"theme\": \"dark\",\n  \"hooks\": {\n    \"Stop\": [\n      {\n        \"hooks\": [\n          {\n            \"type\": \"command\",\n            \"command\": \"node other.mjs\"\n          }\n        ]\n      }\n    ]\n  },\n  \"model\": \"opus\"\n}\n";

fn homed(project: &Project, args: &[&str]) -> Result<Out, Box<dyn std::error::Error>> {
    let out = Command::new(env!("CARGO_BIN_EXE_law"))
        .current_dir(project.path().join("proj"))
        .env("HOME", project.path().join("home"))
        .args(args)
        .output()?;
    Ok(Out {
        stdout: String::from_utf8(out.stdout)?,
        stderr: String::from_utf8(out.stderr)?,
        code: out.status.code().ok_or("killed by a signal")?,
    })
}

fn project() -> Result<Project, Box<dyn std::error::Error>> {
    let project = Project::new()?;
    project.file("home/.claude/settings.json", SETTINGS)?;
    project.dir("proj")?;
    Ok(project)
}

#[test]
fn hooks_install_twice_writes_each_hook_once_and_keeps_the_rest_in_order() -> Outcome {
    let project = project()?;
    assert_eq!(homed(&project, &["hooks", "install", "--scope", "user"])?.code, 0);
    assert_eq!(homed(&project, &["hooks", "install", "--scope", "user"])?.code, 0);
    let settings = fs::read_to_string(project.path().join("home/.claude/settings.json"))?;
    assert_eq!(settings.matches("law hook edit").count(), 1, "{settings}");
    assert_eq!(settings.matches("law hook stop").count(), 1, "{settings}");
    assert!(settings.contains("node other.mjs"), "{settings}");
    let order: Vec<usize> = ["\"theme\"", "\"hooks\"", "\"model\""]
        .iter()
        .filter_map(|key| settings.find(key))
        .collect();
    assert!(order.windows(2).all(|pair| pair[0] < pair[1]), "{settings}");
    assert!(
        settings.contains("\"matcher\": \"Edit|Write|MultiEdit|NotebookEdit\""),
        "{settings}"
    );
    Ok(())
}

#[test]
fn hooks_uninstall_leaves_the_settings_byte_identical() -> Outcome {
    let project = project()?;
    homed(&project, &["hooks", "install", "--scope", "user"])?;
    homed(&project, &["hooks", "uninstall", "--scope", "user"])?;
    assert_eq!(
        fs::read_to_string(project.path().join("home/.claude/settings.json"))?,
        SETTINGS
    );
    assert!(!project.path().join("home/.config/opencode/plugins/e-law.js").exists());
    Ok(())
}

#[test]
fn hooks_opencode_plugin_calls_the_command_given() -> Outcome {
    let project = project()?;
    homed(
        &project,
        &["hooks", "install", "--harness", "opencode", "--law", "uv run law"],
    )?;
    let plugin = fs::read_to_string(project.path().join("proj/.opencode/plugins/e-law.js"))?;
    assert!(plugin.contains("const LAW = \"uv run law\";"), "{plugin}");
    assert!(plugin.contains("ctx.tool") && plugin.contains("session.execution.succeeded"));
    Ok(())
}

#[test]
fn hooks_status_says_what_is_installed_where() -> Outcome {
    let project = project()?;
    let before = homed(&project, &["hooks", "status", "--scope", "user"])?;
    assert!(before.stdout.contains("claude, User: absent"), "{}", before.stdout);
    homed(
        &project,
        &["hooks", "install", "--scope", "user", "--harness", "claude"],
    )?;
    let after = homed(&project, &["hooks", "status", "--scope", "user"])?;
    assert!(after.stdout.contains("claude, User: installed"), "{}", after.stdout);
    assert!(after.stdout.contains("opencode, User: absent"), "{}", after.stdout);
    Ok(())
}
