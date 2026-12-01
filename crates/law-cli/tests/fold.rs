mod common;

use std::fs;

use common::{Outcome, Project};

type Fault = Box<dyn std::error::Error>;

const BOTH: [&str; 2] = ["--fix", "--unsafe-fixes"];
const RULE: &str = "- id: t.enums
  message: fold it
  check: {engine: tree, dirs: [\"src/*/processors/*\"], deny: [\"enums.py\"], remedy: fold}
  fix: {safety: unsafe}
";
const ENUMS: &str = "from enum import StrEnum\n\n\nclass Mode(StrEnum):\n    A = \"a\"\n";
const DIR: &str = "src/pkg/processors/scan";

fn world(files: &[(&str, &str)]) -> Result<Project, Fault> {
    let project = Project::with_rules("[\"src\"]", RULE)?;
    for (path, body) in files {
        project.file(&format!("{DIR}/{path}"), body)?;
    }
    Ok(project)
}

fn text(project: &Project, path: &str) -> Result<String, Fault> {
    Ok(fs::read_to_string(project.path().join(DIR).join(path))?)
}

fn present(project: &Project, path: &str) -> bool {
    project.path().join(DIR).join(path).exists()
}

#[test]
fn fold_without_models_makes_it_under_the_enums_section() -> Outcome {
    let project = world(&[("enums.py", ENUMS), ("processor.py", "class ScanProcessor: ...\n")])?;
    project.run(&["check", BOTH[0], BOTH[1]])?;
    assert!(!present(&project, "enums.py"));
    assert_eq!(
        text(&project, "models.py")?,
        "from enum import StrEnum\n\n\n##### ENUMS #####\n\nclass Mode(StrEnum):\n    A = \"a\"\n"
    );
    Ok(())
}

#[test]
fn fold_into_models_that_imports_the_enums_drops_that_import_and_keeps_both_sections() -> Outcome {
    let models = "from dataclasses import dataclass\n\nfrom pkg.processors.scan.enums import Mode\n\n\n@dataclass\nclass Result:\n    mode: Mode\n";
    let project = world(&[("enums.py", ENUMS), ("models.py", models)])?;
    project.run(&["check", BOTH[0], BOTH[1]])?;
    assert!(!present(&project, "enums.py"));
    assert_eq!(
        text(&project, "models.py")?,
        "from dataclasses import dataclass\nfrom enum import StrEnum\n\n\n##### ENUMS #####\n\nclass Mode(StrEnum):\n    A = \"a\"\n\n\n##### MODELS #####\n\n@dataclass\nclass Result:\n    mode: Mode\n"
    );
    Ok(())
}

#[test]
fn fold_a_name_both_modules_bind_is_refused_and_leaves_the_tree() -> Outcome {
    let project = world(&[("enums.py", ENUMS), ("models.py", "class Mode: ...\n")])?;
    let out = project.run(&["check", BOTH[0], BOTH[1]])?;
    assert!(present(&project, "enums.py"), "{out:?}");
    assert_eq!(text(&project, "models.py")?, "class Mode: ...\n");
    assert!(out.stderr.contains("`Mode` is bound by both modules"), "{out:?}");
    Ok(())
}

#[test]
fn fold_an_import_cycle_the_merge_would_make_is_refused() -> Outcome {
    let enums = "from pkg.processors.scan.hub import Hub\n\n\nclass Mode: ...\n";
    let hub = "from pkg.processors.scan.models import Result\n\n\nclass Hub: ...\n";
    let project = world(&[
        ("enums.py", enums),
        ("hub.py", hub),
        ("models.py", "class Result: ...\n"),
    ])?;
    let out = project.run(&["check", BOTH[0], BOTH[1]])?;
    assert!(present(&project, "enums.py"), "{out:?}");
    assert!(out.stderr.contains("import cycle"), "{out:?}");
    Ok(())
}

#[test]
fn fold_an_importer_of_enums_that_models_imports_back_is_refused() -> Outcome {
    let models = "from pkg.processors.scan.user import User\n\n\nclass Result:\n    user: User\n";
    let user = "from pkg.processors.scan.enums import Mode\n\n\nclass User:\n    mode: Mode\n";
    let project = world(&[("enums.py", ENUMS), ("models.py", models), ("user.py", user)])?;
    let out = project.run(&["check", BOTH[0], BOTH[1]])?;
    assert!(present(&project, "enums.py"), "{out:?}");
    assert!(out.stderr.contains("import cycle"), "{out:?}");
    Ok(())
}
