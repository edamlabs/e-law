mod common;

use std::fs;

use common::{Outcome, Project, passed};

type Fault = Box<dyn std::error::Error>;

const BOTH: [&str; 2] = ["--fix", "--unsafe-fixes"];
const SIBLING: &str = "- id: t.sibling
  message: whose is it
  check: {engine: tree, dirs: [\"src/*/providers/drivers/*\", \"src/*/providers/drivers/*/*\"], brand: Driver, deny: [\"models.py\", \"enums.py\", \"ports.py\"], remedy: adopt}
  fix: {safety: unsafe}
";
const MODULE: &str = "- id: t.module
  message: name it by its kind
  check: {engine: tree, dirs: [\"src/*/providers/drivers/*/*\"], entity: Driver, brand: Driver, remedy: rename}
  fix: {safety: unsafe}
";
const CATEGORY: &str = "- id: t.category
  message: declare it
  check: {engine: tree, dirs: [\"src/*/providers/drivers\"], only: [\"*/\"], categories: [driver]}
  fix: {safety: none, reason: x}
";
const PROFILES: &str = "- kind: driver
  home: [\"src/*/providers/drivers/*/*.py\"]
  suffix: Driver
";
const GROUND: &str = "class GroundCommandDriver: ...\n";
const DIR: &str = "src/pkg/providers/drivers/service/command";

fn world(rules: &str, files: &[(&str, &str)]) -> Result<Project, Fault> {
    let project = Project::with_rules("[\"src\"]", rules)?;
    project.file("cat/profiles/p.yml", PROFILES)?;
    for (path, body) in files {
        project.file(path, body)?;
    }
    Ok(project)
}

fn text(project: &Project, relative: &str) -> Result<String, Fault> {
    Ok(fs::read_to_string(project.path().join(relative))?)
}

#[test]
fn sibling_a_models_module_beside_a_brand_file_is_found_at_the_models() -> Outcome {
    let project = world(
        SIBLING,
        &[
            (&format!("{DIR}/ground.py"), GROUND),
            (&format!("{DIR}/models.py"), "class FeedbackWire: ...\n"),
        ],
    )?;
    let out = project.check(&[])?;
    assert_eq!(out.code, 1, "{out:?}");
    assert!(
        out.stdout
            .contains("providers/drivers/service/command/models.py:1:1: t.sibling whose is it: models.py is banned"),
        "{out:?}"
    );
    Ok(())
}

#[test]
fn sibling_a_brand_alone_and_a_brand_package_pass() -> Outcome {
    let alone = world(SIBLING, &[(&format!("{DIR}/ground.py"), GROUND)])?;
    assert!(passed(&alone.check(&[])?));
    let package = world(
        SIBLING,
        &[
            (&format!("{DIR}/ground/driver.py"), GROUND),
            (&format!("{DIR}/ground/models.py"), "class FeedbackWire: ...\n"),
        ],
    )?;
    assert!(passed(&package.check(&[])?));
    let package_at_two = world(
        SIBLING,
        &[
            (
                "src/pkg/providers/drivers/database/psqlpy/driver.py",
                "class PsqlpyDriver: ...\n",
            ),
            (
                "src/pkg/providers/drivers/database/psqlpy/models.py",
                "class Row: ...\n",
            ),
        ],
    )?;
    assert!(passed(&package_at_two.check(&[])?));
    Ok(())
}

#[test]
fn sibling_a_free_module_is_no_brand_and_a_models_beside_it_is_not_judged() -> Outcome {
    let project = world(
        SIBLING,
        &[
            (&format!("{DIR}/client.py"), "class HTTPDriver: ...\n"),
            (&format!("{DIR}/models.py"), "class FeedbackWire: ...\n"),
        ],
    )?;
    assert!(passed(&project.check(&[])?));
    Ok(())
}

#[test]
fn sibling_the_unsafe_fix_makes_the_brand_a_package_and_rewrites_every_importer() -> Outcome {
    let project = world(
        SIBLING,
        &[
            (
                &format!("{DIR}/ground.py"),
                "from pkg.providers.drivers.service.command.models import FeedbackWire\n\n\nclass GroundCommandDriver: ...\n",
            ),
            (&format!("{DIR}/models.py"), "class FeedbackWire: ...\n"),
            (
                "src/pkg/app.py",
                "from pkg.providers.drivers.service.command.ground import GroundCommandDriver\nfrom pkg.providers.drivers.service.command.models import FeedbackWire\n",
            ),
        ],
    )?;
    let out = project.check(&BOTH)?;
    assert_eq!(out.code, 0, "{out:?}");
    assert_eq!(
        text(&project, &format!("{DIR}/ground/driver.py"))?,
        "from pkg.providers.drivers.service.command.ground.models import FeedbackWire\n\n\nclass GroundCommandDriver: ...\n"
    );
    assert_eq!(
        text(&project, &format!("{DIR}/ground/models.py"))?,
        "class FeedbackWire: ...\n"
    );
    assert!(!project.path().join(format!("{DIR}/ground.py")).exists());
    assert!(!project.path().join(format!("{DIR}/models.py")).exists());
    assert_eq!(
        text(&project, "src/pkg/app.py")?,
        "from pkg.providers.drivers.service.command.ground.driver import GroundCommandDriver\nfrom pkg.providers.drivers.service.command.ground.models import FeedbackWire\n"
    );
    Ok(())
}

#[test]
fn sibling_models_read_by_several_brands_have_no_fix() -> Outcome {
    let reads = |name: &str| {
        format!("from pkg.providers.drivers.service.web.models import Query\n\n\nclass {name}WebDriver: ...\n")
    };
    let project = world(
        SIBLING,
        &[
            ("src/pkg/providers/drivers/service/web/searxng.py", &reads("Searxng")),
            ("src/pkg/providers/drivers/service/web/serper.py", &reads("Serper")),
            ("src/pkg/providers/drivers/service/web/models.py", "class Query: ...\n"),
        ],
    )?;
    let out = project.check(&BOTH)?;
    assert_eq!(out.code, 1, "{out:?}");
    assert!(
        project
            .path()
            .join("src/pkg/providers/drivers/service/web/models.py")
            .exists()
    );
    Ok(())
}

#[test]
fn sibling_models_read_by_no_brand_have_no_fix() -> Outcome {
    let project = world(
        SIBLING,
        &[
            (&format!("{DIR}/ground.py"), GROUND),
            (&format!("{DIR}/models.py"), "class FeedbackWire: ...\n"),
        ],
    )?;
    let out = project.check(&BOTH)?;
    assert_eq!(out.code, 1, "{out:?}");
    assert!(project.path().join(format!("{DIR}/models.py")).exists());
    Ok(())
}

#[test]
fn module_a_brand_file_of_a_capability_folder_is_not_asked_to_be_driver() -> Outcome {
    let project = world(
        MODULE,
        &[
            (&format!("{DIR}/ground.py"), GROUND),
            (&format!("{DIR}/models.py"), "class FeedbackWire: ...\n"),
        ],
    )?;
    assert!(passed(&project.check(&[])?));
    Ok(())
}

#[test]
fn module_a_free_word_and_a_module_named_for_its_folder_are_still_asked() -> Outcome {
    let free = world(
        MODULE,
        &[
            (
                "src/pkg/providers/drivers/database/psqlpy/graph.py",
                "class PsqlpyDriver: ...\n",
            ),
            (
                "src/pkg/providers/drivers/database/psqlpy/models.py",
                "class Row: ...\n",
            ),
        ],
    )?;
    assert_eq!(free.check(&[])?.code, 1);
    let own = world(
        MODULE,
        &[(
            "src/pkg/providers/drivers/database/psqlpy/psqlpy.py",
            "class PsqlpyDriver: ...\n",
        )],
    )?;
    assert_eq!(own.check(&[])?.code, 1);
    Ok(())
}

#[test]
fn category_an_undeclared_folder_is_found_when_the_project_declares_its_categories() -> Outcome {
    let project = world(
        CATEGORY,
        &[
            ("src/pkg/providers/drivers/store/redis.py", "class RedisDriver: ...\n"),
            ("src/pkg/providers/drivers/queue/kafka.py", "class KafkaDriver: ...\n"),
        ],
    )?;
    project.config(
        "roots = [\"src\"]\ncatalogues = [\"cat/\"]\n[profiles.driver]\ncategories = [\"store\", \"model\"]\n",
    )?;
    let out = project.check(&[])?;
    assert_eq!(out.code, 1, "{out:?}");
    assert!(
        out.stdout
            .contains("providers/drivers/queue:1:1: t.category declare it: queue/ is not a declared category"),
        "{out:?}"
    );
    assert!(!out.stdout.contains("drivers/store"), "{out:?}");
    Ok(())
}

#[test]
fn category_no_declaration_no_judgment() -> Outcome {
    let project = world(
        CATEGORY,
        &[("src/pkg/providers/drivers/queue/kafka.py", "class KafkaDriver: ...\n")],
    )?;
    assert!(passed(&project.check(&[])?));
    Ok(())
}

#[test]
fn category_the_declaration_reads_from_pyproject_too() -> Outcome {
    let project = Project::new()?;
    project.rules(CATEGORY)?;
    project.file("cat/profiles/p.yml", PROFILES)?;
    project.file(
        "pyproject.toml",
        "[tool.law]\nroots = [\"src\"]\ncatalogues = [\"cat/\"]\n[tool.law.profiles.driver]\ncategories = [\"store\"]\n",
    )?;
    project.file("src/pkg/providers/drivers/queue/kafka.py", "class KafkaDriver: ...\n")?;
    let out = project.check(&[])?;
    assert_eq!(out.code, 1, "{out:?}");
    Ok(())
}
