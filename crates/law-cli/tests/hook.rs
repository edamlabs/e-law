mod common;

use std::io::Write;
use std::process::{Command, Stdio};

use common::{Out, Outcome, Project};

const ELIF: &str = "def run(a):\n    if a:\n        pass\n    elif a:\n        pass\n";

fn fed(project: &Project, args: &[&str], stdin: &str) -> Result<Out, Box<dyn std::error::Error>> {
    let mut child = Command::new(env!("CARGO_BIN_EXE_law"))
        .current_dir(project.path())
        .args(args)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()?;
    child.stdin.take().ok_or("no stdin")?.write_all(stdin.as_bytes())?;
    let out = child.wait_with_output()?;
    Ok(Out {
        stdout: String::from_utf8(out.stdout)?,
        stderr: String::from_utf8(out.stderr)?,
        code: out.status.code().ok_or("killed by a signal")?,
    })
}

fn project(config: &str) -> Result<Project, Box<dyn std::error::Error>> {
    let project = Project::new()?;
    project.config(&format!(
        "roots = [\"src\"]\ncatalog = [\"eager\"]\nselect = [\"lexis.no-elif\"]\n{config}"
    ))?;
    project.file("src/pkg/a.py", ELIF)?;
    project.file("src/pkg/b.py", "x = 1\n")?;
    Ok(project)
}

fn edited(project: &Project, file: &str) -> String {
    format!(
        "{{\"cwd\": {:?}, \"tool_name\": \"Edit\", \"tool_input\": {{\"file_path\": {file:?}}}}}",
        project.path().display().to_string()
    )
}

#[test]
fn hook_edit_of_a_file_that_errs_exits_2_with_its_findings() -> Outcome {
    let project = project("")?;
    let out = fed(&project, &["hook", "edit"], &edited(&project, "src/pkg/a.py"))?;
    assert_eq!(out.code, 2, "{}", out.stderr);
    assert!(out.stderr.contains("breaks its law (1 error)"), "{}", out.stderr);
    assert!(out.stderr.contains("src/pkg/a.py:4:5: lexis.no-elif"), "{}", out.stderr);
    Ok(())
}

#[test]
fn hook_edit_of_a_clean_file_or_with_no_configuration_exits_0() -> Outcome {
    let project = project("")?;
    assert_eq!(
        fed(&project, &["hook", "edit"], &edited(&project, "src/pkg/b.py"))?.code,
        0
    );
    let bare = Project::new()?;
    assert_eq!(fed(&bare, &["hook", "edit"], &edited(&bare, "x.py"))?.code, 0);
    Ok(())
}

#[test]
fn hook_a_warning_never_blocks() -> Outcome {
    let project = project("\n[rules]\n\"lexis.*\" = \"warn\"\n")?;
    assert_eq!(
        fed(&project, &["hook", "edit"], &edited(&project, "src/pkg/a.py"))?.code,
        0
    );
    Ok(())
}

#[test]
fn hook_stop_checks_the_whole_project_once_per_turn() -> Outcome {
    let project = project("")?;
    let cwd = project.path().display().to_string();
    let first = fed(
        &project,
        &["hook", "stop"],
        &format!("{{\"cwd\": {cwd:?}, \"stop_hook_active\": false}}"),
    )?;
    assert_eq!(first.code, 2, "{}", first.stderr);
    assert!(
        first.stderr.contains("the project breaks its law (1 error)"),
        "{}",
        first.stderr
    );
    let again = fed(
        &project,
        &["hook", "stop"],
        &format!("{{\"cwd\": {cwd:?}, \"stop_hook_active\": true}}"),
    )?;
    assert_eq!(again.code, 0);
    Ok(())
}
