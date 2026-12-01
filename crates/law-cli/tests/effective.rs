mod common;

use common::{Outcome, Project};
use serde_json::Value;

const DECLARED: &str = "roots = [\"src\"]\ncatalogues = [\"eager\"]\n\n[profiles.driver]\ncategories = [\"insurer\", \"store\"]\nline = [\"pkg.ports.Driver\"]\nthresholds = {lines = 400}\n";

fn project() -> Result<Project, Box<dyn std::error::Error>> {
    let project = Project::new()?;
    project.config(DECLARED)?;
    Ok(project)
}

#[test]
fn profile_text_marks_the_project_additions_after_the_defaults() -> Outcome {
    let out = project()?.run(&["profile", "driver"])?;
    assert_eq!(out.code, 0, "{}", out.stderr);
    assert!(
        out.stdout.contains("peer (default) · insurer (project)"),
        "{}",
        out.stdout
    );
    assert!(
        out.stdout.contains("line        pkg.ports.Driver (project)"),
        "{}",
        out.stdout
    );
    assert!(
        out.stdout.contains("companions 3 (default), lines 400 (project)"),
        "{}",
        out.stdout
    );
    Ok(())
}

#[test]
fn profile_json_lists_every_entry_with_its_origin_once() -> Outcome {
    let out = project()?.run(&["profile", "driver", "--output-format", "json"])?;
    let all: Vec<Value> = serde_json::from_str(&out.stdout)?;
    let categories = all[0]["categories"].as_array().ok_or("no categories")?;
    let store: Vec<&Value> = categories.iter().filter(|entry| entry["name"] == "store").collect();
    assert_eq!(store.len(), 1);
    assert_eq!(store[0]["from"], "default");
    assert!(
        categories
            .iter()
            .any(|entry| entry["name"] == "insurer" && entry["from"] == "project")
    );
    assert_eq!(all[0]["thresholds"]["lines"]["value"], 400);
    assert_eq!(all[0]["line"]["from"], "project");
    Ok(())
}

#[test]
fn profile_with_no_kind_shows_every_kind_of_the_catalogue() -> Outcome {
    let out = project()?.run(&["profile", "--output-format", "json"])?;
    let all: Vec<Value> = serde_json::from_str(&out.stdout)?;
    let kinds: Vec<&str> = all.iter().filter_map(|one| one["kind"].as_str()).collect();
    assert!(
        ["driver", "op", "layer", "model", "port"]
            .iter()
            .all(|kind| kinds.contains(kind)),
        "{kinds:?}"
    );
    Ok(())
}

#[test]
fn profile_of_an_unknown_kind_is_a_fault() -> Outcome {
    let out = project()?.run(&["profile", "nope"])?;
    assert_eq!(out.code, 2);
    assert!(out.stderr.contains("no profile declares kind `nope`"), "{}", out.stderr);
    Ok(())
}
