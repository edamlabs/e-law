mod common;

use common::{Outcome, Project};

const RULE: &str = "- id: t.r
  message: m
  tags: {set: SET}
  check: {engine: pattern, rule: {kind: lambda}}
  fix: {safety: none, reason: x}
";

fn registered(registry: &str, set: &str) -> Result<Project, Box<dyn std::error::Error>> {
    let project = Project::with_rules("[\"src\"]", &RULE.replace("SET", set))?;
    project.file(
        "cat/catalogue.toml",
        &format!("name = \"t\"\nversion = \"1\"\ndescription = \"d\"\n{registry}"),
    )?;
    project.file("src/a.py", "f = lambda: 1\n")?;
    Ok(project)
}

#[test]
fn sets_a_tag_outside_the_registry_is_refused_at_load() -> Outcome {
    let out = registered("sets = [\"OST\"]\n", "NOPE")?.run(&["check"])?;
    assert_eq!(out.code, 2, "{}", out.stdout);
    assert!(out.stderr.contains("rule `t.r` is tagged set `NOPE`"), "{}", out.stderr);
    Ok(())
}

#[test]
fn sets_a_registered_tag_and_a_catalogue_with_no_registry_load() -> Outcome {
    assert_eq!(registered("sets = [\"OST\"]\n", "OST")?.run(&["check"])?.code, 1);
    assert_eq!(registered("", "ANY")?.run(&["check"])?.code, 1);
    Ok(())
}

#[test]
fn sets_genos_and_katoptron_sections_fold_into_the_profiles() -> Outcome {
    let project = Project::new()?;
    project.config(
        "roots = [\"src\"]\ncatalogues = [\"eager\"]\n\n[genos.drivers]\ncap = 15\ncategories = [\"insurer\"]\n\n[katoptron.lifespan]\nextra = [\"base\", \"root\"]\n",
    )?;
    let driver = project.run(&["profile", "driver"])?;
    assert!(
        driver.stdout.contains("peer (default) · insurer (project)"),
        "{}",
        driver.stdout
    );
    assert!(driver.stdout.contains("cap 15 (project)"), "{}", driver.stdout);
    let lifespan = project.run(&["profile", "lifespan"])?;
    assert!(
        lifespan.stdout.contains("· base, root (project)"),
        "{}",
        lifespan.stdout
    );
    Ok(())
}

#[test]
fn sets_one_field_in_two_sections_is_refused() -> Outcome {
    let project = Project::new()?;
    project.config(
        "roots = [\"src\"]\ncatalogues = [\"eager\"]\n\n[profiles.driver]\ncategories = [\"insurer\"]\n\n[genos.drivers]\ncategories = [\"bank\"]\n",
    )?;
    let out = project.run(&["profile", "driver"])?;
    assert_eq!(out.code, 2);
    assert!(
        out.stderr
            .contains("`categories` of kind `driver` is declared under both [profiles.driver] and [genos.drivers]"),
        "{}",
        out.stderr
    );
    Ok(())
}

fn capped(cap: &str) -> Result<common::Out, Box<dyn std::error::Error>> {
    let project = Project::new()?;
    project.config(&format!(
        "roots = [\"src\"]\ncatalogues = [\"eager\"]\nselect = [\"natures.driver-category\"]\n{cap}"
    ))?;
    project.file("src/pkg/providers/drivers/store/redis.py", "class RedisDriver: ...\n")?;
    project.run(&["check"])
}

#[test]
fn sets_a_genos_tree_over_its_cap_is_a_finding_at_the_tree() -> Outcome {
    let over = capped("\n[genos.drivers]\ncap = 10\n")?;
    assert!(
        over.stdout
            .contains("src/pkg/providers/drivers:1:1: natures.driver-category")
            && over.stdout.contains("14 categories declared, over the cap of 10"),
        "{}",
        over.stdout
    );
    assert_eq!(capped("")?.code, 0);
    Ok(())
}

#[test]
fn sets_the_trees_own_base_and_state_are_not_counted_against_the_cap() -> Outcome {
    let project = Project::new()?;
    project.config(
        "roots = [\"src\"]\ncatalogues = [\"eager\"]\nselect = [\"natures.ports-category\"]\n\n[genos.adapters]\ncategories = [\"bus\", \"outbox\", \"sink\", \"source\", \"topology\", \"server\"]\n",
    )?;
    project.file("src/pkg/ports/providers/base.py", "x = 1\n")?;
    project.file("src/pkg/ports/providers/sink.py", "x = 1\n")?;
    let out = project.run(&["check"])?;
    assert!(!out.stdout.contains("over the cap"), "{}{}", out.stdout, out.stderr);
    Ok(())
}
