mod common;

use common::{Outcome, Project};

const SITE: &str = ".venv/lib/python3.12/site-packages";
const MANIFEST: &str = "name = \"demo\"\nversion = \"1.2.0\"\ndescription = \"d\"\n";
const RULE: &str = "- id: demo.lambda\n  message: no lambda\n  tags: {set: DEMO}\n  check: {engine: pattern, rule: {kind: lambda}}\n  fix: {safety: none, reason: x}\n";

fn installed(project: &Project, dist: &str, name: &str, package: &str) -> Outcome {
    project.file(
        &format!("{SITE}/{dist}-1.2.0.dist-info/entry_points.txt"),
        &format!("[console_scripts]\nx = y:z\n\n[e_law.catalog]\n{name} = {package}.catalog.python.{name}\n"),
    )?;
    project.file(
        &format!("{SITE}/{package}/catalog/python/{name}/catalog.toml"),
        MANIFEST,
    )?;
    project.file(&format!("{SITE}/{package}/catalog/python/{name}/rules/r.yml"), RULE)?;
    Ok(())
}

fn project() -> Result<Project, Box<dyn std::error::Error>> {
    let project = Project::new()?;
    project.config("roots = [\"src\"]\ncatalog = [\"demo\"]\n")?;
    project.file("src/a.py", "f = lambda: 1\n")?;
    installed(&project, "demo_catalog", "demo", "democat")?;
    Ok(project)
}

#[test]
fn catalog_an_installed_catalog_loads_by_name() -> Outcome {
    let out = project()?.run(&["check"])?;
    assert_eq!(out.code, 1, "{}{}", out.stdout, out.stderr);
    assert!(
        out.stdout.contains("src/a.py:1:5: demo.lambda no lambda"),
        "{}",
        out.stdout
    );
    Ok(())
}

#[test]
fn catalog_list_shows_the_built_in_and_the_installed() -> Outcome {
    let out = project()?.run(&["catalog", "list"])?;
    assert_eq!(out.code, 0, "{}", out.stderr);
    assert!(
        out.stdout.contains("eager") && out.stdout.contains("built-in"),
        "{}",
        out.stdout
    );
    assert!(
        out.stdout.contains("demo") && out.stdout.contains("demo_catalog 1.2.0") && out.stdout.contains("project venv"),
        "{}",
        out.stdout
    );
    Ok(())
}

#[test]
fn catalog_show_and_verify_read_the_configured_catalog() -> Outcome {
    let project = project()?;
    let shown = project.run(&["catalog", "show", "demo"])?;
    assert!(
        shown.stdout.contains("demo 1.2.0\n  rules     1\n  by set    DEMO 1"),
        "{}",
        shown.stdout
    );
    let verified = project.run(&["catalog", "verify"])?;
    assert_eq!(verified.code, 0, "{}", verified.stderr);
    assert!(verified.stdout.starts_with("demo 1.2.0 sha256:"), "{}", verified.stdout);
    assert_eq!(project.run(&["catalog", "verify"])?.stdout, verified.stdout);
    Ok(())
}

#[test]
fn catalog_a_name_declared_twice_is_a_fault_naming_both() -> Outcome {
    let project = project()?;
    installed(&project, "other_catalog", "demo", "othercat")?;
    let out = project.run(&["check"])?;
    assert_eq!(out.code, 2);
    assert!(
        out.stderr.contains("catalog `demo` is declared 2 times: demo_catalog 1.2.0 (project venv), other_catalog 1.2.0 (project venv); keep one"),
        "{}",
        out.stderr
    );
    Ok(())
}

#[test]
fn catalog_an_installed_catalog_named_like_a_built_in_is_a_fault() -> Outcome {
    let project = Project::new()?;
    project.config("roots = [\"src\"]\ncatalog = [\"eager\"]\n")?;
    installed(&project, "rogue", "eager", "rogue")?;
    let out = project.run(&["check"])?;
    assert_eq!(out.code, 2);
    assert!(
        out.stderr
            .contains("catalog `eager` is declared 2 times: built-in, rogue 1.2.0"),
        "{}",
        out.stderr
    );
    Ok(())
}
