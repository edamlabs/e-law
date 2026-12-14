mod common;

use common::{Outcome, Project};

const FACADE: &str = "\"\"\"findrlib: the library's public surface.\"\"\"\n\nfrom typing import TYPE_CHECKING\n\nif TYPE_CHECKING:\n    from lib.models.infra import State\n";

fn library(config: &str) -> Result<Project, Box<dyn std::error::Error>> {
    let project = Project::new()?;
    project.file(
        "pyproject.toml",
        &format!("[project]\nname = \"lib\"\n\n[tool.law]\nroots = [\"src\"]\ncatalog = [\"eager\"]\nselect = [\"ost.no-init\", \"natures.state-pure\"]\n{config}"),
    )?;
    project.file("src/lib/__init__.py", FACADE)?;
    project.file("src/lib/models/infra.py", "class State: ...\n")?;
    Ok(project)
}

#[test]
fn library_root_init_is_silenced_by_per_file_ignores_as_ruff_does() -> Outcome {
    let bare = library("")?.run(&["check"])?;
    assert!(bare.stdout.contains("ost.no-init"), "{}", bare.stdout);
    let ignored =
        library("\n[tool.law.per-file-ignores]\n\"src/lib/__init__.py\" = [\"ost.no-init\"]\n")?.run(&["check"])?;
    assert_eq!(ignored.code, 0, "{}{}", ignored.stdout, ignored.stderr);
    Ok(())
}

#[test]
fn library_facade_is_no_entity_reading_a_layer_state() -> Outcome {
    let out = library("")?.run(&["check", "--select", "natures.state-pure"])?;
    assert!(!out.stdout.contains("natures.state-pure"), "{}", out.stdout);
    Ok(())
}

#[test]
fn library_a_bad_glob_or_selector_in_per_file_ignores_is_refused() -> Outcome {
    let out = library("\n[tool.law.per-file-ignores]\n\"src/lib/__init__.py\" = [\"Bad Rule\"]\n")?.run(&["check"])?;
    assert_eq!(out.code, 2);
    Ok(())
}
