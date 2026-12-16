mod common;

use common::{Outcome, Project};

const MANIFEST: &str = "name = \"demo\"\nversion = \"1.2.0\"\ndescription = \"d\"\n";
const RULE: &str = "- id: demo.lambda\n  message: no lambda\n  tags: {set: DEMO}\n  check: {engine: pattern, rule: {kind: lambda}}\n  fix: {safety: none, reason: x}\n";
const FOUND: &str = "src/a.py:1:5: demo.lambda no lambda";

fn tracked(project: &Project, dir: &str) -> Outcome {
    project.file(&format!("{dir}/catalog.toml"), MANIFEST)?;
    project.file(&format!("{dir}/rules/r.yml"), RULE)?;
    Ok(())
}

fn project(catalog: &str, dir: &str) -> Result<Project, Box<dyn std::error::Error>> {
    let project = Project::new()?;
    project.config(&format!("roots = [\"src\"]\ncatalog = [{catalog}]\n"))?;
    project.file("src/a.py", "f = lambda: 1\n")?;
    tracked(&project, dir)?;
    Ok(project)
}

#[test]
fn catalog_a_bare_name_is_the_projects_tracked_directory() -> Outcome {
    let out = project("\"demo\"", ".law/catalog/demo")?.run(&["check"])?;
    assert_eq!(out.code, 1, "{}{}", out.stdout, out.stderr);
    assert!(out.stdout.contains(FOUND), "{}", out.stdout);
    Ok(())
}

#[test]
fn catalog_a_language_name_is_the_tracked_directory_below_its_language() -> Outcome {
    let out = project("\"python/demo\"", ".law/catalog/python/demo")?.run(&["check"])?;
    assert_eq!(out.code, 1, "{}{}", out.stdout, out.stderr);
    assert!(out.stdout.contains(FOUND), "{}", out.stdout);
    Ok(())
}

#[test]
fn catalog_a_path_is_a_directory_wherever_it_sits() -> Outcome {
    for (given, dir) in [("./own", "own"), ("own/", "own"), ("vendor/own", "vendor/own")] {
        let out = project(&format!("\"{given}\""), dir)?.run(&["check"])?;
        assert_eq!(out.code, 1, "{given}: {}{}", out.stdout, out.stderr);
        assert!(out.stdout.contains(FOUND), "{given}: {}", out.stdout);
    }
    Ok(())
}

#[test]
fn catalog_an_absolute_path_is_a_directory() -> Outcome {
    let elsewhere = Project::new()?;
    tracked(&elsewhere, "own")?;
    let given = elsewhere.path().join("own");
    let project = Project::new()?;
    project.config(&format!("roots = [\"src\"]\ncatalog = [\"{}\"]\n", given.display()))?;
    project.file("src/a.py", "f = lambda: 1\n")?;
    let out = project.run(&["check"])?;
    assert_eq!(out.code, 1, "{}{}", out.stdout, out.stderr);
    assert!(out.stdout.contains(FOUND), "{}", out.stdout);
    Ok(())
}

#[test]
fn catalog_a_name_with_no_tracked_directory_is_a_fault_naming_where_it_is_expected() -> Outcome {
    let project = Project::new()?;
    project.config("roots = [\"src\"]\ncatalog = [\"demo\"]\n")?;
    let out = project.run(&["check"])?;
    assert_eq!((out.stdout.as_str(), out.code), ("", 2));
    assert!(
        out.stderr
            .contains("no catalog `demo`: the project must track it at .law/catalog/demo/"),
        "{}",
        out.stderr
    );
    assert!(out.stderr.contains("taxis law sync"), "{}", out.stderr);
    Ok(())
}

#[test]
fn catalog_the_tool_carries_none() -> Outcome {
    for name in ["eager", "rust/eager"] {
        let project = Project::new()?;
        project.bytes(
            "law.toml",
            format!("roots = [\"src\"]\ncatalog = [\"{name}\"]\n").as_bytes(),
        )?;
        let out = project.run(&["check"])?;
        assert_eq!((out.stdout.as_str(), out.code), ("", 2), "{name}");
        assert!(
            out.stderr.contains(&format!(".law/catalog/{name}/")),
            "{name}: {}",
            out.stderr
        );
    }
    Ok(())
}

#[test]
fn catalog_list_shows_what_the_project_tracks() -> Outcome {
    let project = project("\"demo\"", ".law/catalog/demo")?;
    tracked(&project, ".law/catalog/rust/demo")?;
    let out = project.run(&["catalog", "list"])?;
    assert_eq!(out.code, 0, "{}", out.stderr);
    let lines: Vec<&str> = out.stdout.lines().collect();
    assert_eq!(lines.len(), 2, "{}", out.stdout);
    assert!(
        lines[0].starts_with("demo ") && lines[0].contains("1.2.0") && lines[0].contains(".law/catalog/demo"),
        "{}",
        out.stdout
    );
    assert!(lines[1].starts_with("rust/demo "), "{}", out.stdout);
    assert!(!out.stdout.contains("built-in"), "{}", out.stdout);
    Ok(())
}

#[test]
fn catalog_list_of_a_project_tracking_none_is_empty() -> Outcome {
    let project = Project::new()?;
    project.config("roots = [\"src\"]\n")?;
    let out = project.run(&["catalog", "list"])?;
    assert_eq!((out.stdout.as_str(), out.code), ("", 0), "{}", out.stderr);
    Ok(())
}

#[test]
fn catalog_show_and_verify_read_the_configured_catalog() -> Outcome {
    let project = project("\"demo\"", ".law/catalog/demo")?;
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
