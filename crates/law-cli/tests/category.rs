mod common;

use common::{Outcome, Project};

const ERRORS: &str = "class AppError(Exception): ...\n\n\nclass GhostError(AppError): ...\n";

fn package(category: Option<&str>) -> Result<Project, Box<dyn std::error::Error>> {
    let project = Project::new()?;
    let declared = category.map_or_else(String::new, |category| format!("category = \"{category}\"\n"));
    project.config(&format!(
        "{declared}roots = [\"src\"]\ncatalog = [\"eager\"]\nselect = [\"natures.dead-error\"]\n"
    ))?;
    project.file("src/pkg/main.py", "def main() -> None: ...\n")?;
    project.file("src/pkg/infra/errors.py", ERRORS)?;
    Ok(project)
}

#[test]
fn category_an_application_is_judged_by_an_application_rule() -> Outcome {
    let out = package(None)?.run(&["check"])?;
    assert!(
        out.stdout.contains("natures.dead-error"),
        "{}{}",
        out.stdout,
        out.stderr
    );
    Ok(())
}

#[test]
fn category_a_library_with_a_cli_is_not_judged_by_an_application_rule() -> Outcome {
    let out = package(Some("library"))?.run(&["check"])?;
    assert!(
        !out.stdout.contains("natures.dead-error"),
        "{}{}",
        out.stdout,
        out.stderr
    );
    assert_eq!(out.code, 0, "{}{}", out.stdout, out.stderr);
    Ok(())
}

#[test]
fn category_an_unknown_one_is_a_fault() -> Outcome {
    let out = package(Some("plugin"))?.run(&["check"])?;
    assert_eq!(out.code, 2, "{}{}", out.stdout, out.stderr);
    Ok(())
}
