mod common;

use std::fs;

use common::{Outcome, Project, passed};

type Fault = Box<dyn std::error::Error>;

const BOTH: [&str; 2] = ["--fix", "--unsafe-fixes"];
const RULE: &str = "- id: t.entity
  message: name it by its kind
  check: {engine: tree, dirs: [\"src/*/processors/*\"], entity: Processor, remedy: rename}
  fix: {safety: unsafe}
";
const SCAN: &str = "class ScanProcessor: ...\n";
const PLAIN: &str = "- id: t.plain
  message: name it by its kind
  check: {engine: tree, dirs: [\"src/*/processors/*\"], entity: Processor}
  fix: {safety: none, reason: x}
";

fn world(rules: &str, files: &[(&str, &str)]) -> Result<Project, Fault> {
    let project = Project::with_rules("[\"src\"]", rules)?;
    for (path, body) in files {
        project.file(path, body)?;
    }
    Ok(project)
}

fn text(project: &Project, relative: &str) -> Result<String, Fault> {
    Ok(fs::read_to_string(project.path().join(relative))?)
}

#[test]
fn entity_a_module_of_a_free_word_holding_the_only_entity_is_found_at_the_module() -> Outcome {
    let project = world(
        RULE,
        &[
            ("src/pkg/processors/scan/graph.py", SCAN),
            ("src/pkg/processors/scan/models.py", "class ScanResult: ...\n"),
        ],
    )?;
    let out = project.check(&[])?;
    assert_eq!(out.code, 1, "{out:?}");
    assert!(
        out.stdout.contains(
            "src/pkg/processors/scan/graph.py:1:1: t.entity name it by its kind: graph.py holds ScanProcessor, name the module processor.py"
        ),
        "{out:?}"
    );
    Ok(())
}

#[test]
fn entity_a_module_named_after_its_package_is_found() -> Outcome {
    let project = world(RULE, &[("src/pkg/processors/scan/scan.py", SCAN)])?;
    let out = project.check(&[])?;
    assert!(
        out.stdout.contains("src/pkg/processors/scan/scan.py:1:1: t.entity"),
        "{out:?}"
    );
    Ok(())
}

#[test]
fn entity_a_module_named_by_its_kind_passes_with_its_companions() -> Outcome {
    let project = world(
        RULE,
        &[
            ("src/pkg/processors/scan/processor.py", SCAN),
            ("src/pkg/processors/scan/models.py", "class ScanResult: ...\n"),
            ("src/pkg/processors/scan/ports.py", "class ScanReader: ...\n"),
        ],
    )?;
    assert!(passed(&project.check(&[])?));
    Ok(())
}

#[test]
fn entity_a_family_of_several_entities_is_not_judged() -> Outcome {
    let in_modules = world(
        RULE,
        &[
            ("src/pkg/processors/scan/call.py", "class CallProcessor: ...\n"),
            ("src/pkg/processors/scan/search.py", "class SearchProcessor: ...\n"),
        ],
    )?;
    assert!(passed(&in_modules.check(&[])?));
    let in_one = world(
        RULE,
        &[(
            "src/pkg/processors/scan/call.py",
            "class CallProcessor: ...\n\n\nclass SearchProcessor: ...\n",
        )],
    )?;
    assert!(passed(&in_one.check(&[])?));
    Ok(())
}

#[test]
fn entity_a_family_across_a_folder_below_is_not_judged() -> Outcome {
    let project = world(
        RULE,
        &[
            ("src/pkg/processors/scan/graph.py", SCAN),
            (
                "src/pkg/processors/scan/issue/processor.py",
                "class IssueProcessor: ...\n",
            ),
        ],
    )?;
    assert!(passed(&project.check(&[])?));
    Ok(())
}

#[test]
fn entity_a_lone_module_of_another_name_is_the_flat_layout_and_not_judged() -> Outcome {
    let project = world(RULE, &[("src/pkg/processors/scan/graph.py", SCAN)])?;
    assert!(passed(&project.check(&[])?));
    Ok(())
}

#[test]
fn entity_a_package_without_an_entity_and_a_flat_module_are_not_judged() -> Outcome {
    let project = world(
        RULE,
        &[
            ("src/pkg/processors/scan/graph.py", "class ScanState: ...\n"),
            ("src/pkg/processors/mask.py", "class MaskProcessor: ...\n"),
        ],
    )?;
    assert!(passed(&project.check(&[])?));
    Ok(())
}

#[test]
fn entity_a_nested_class_is_not_an_entity() -> Outcome {
    let project = world(
        RULE,
        &[(
            "src/pkg/processors/scan/graph.py",
            "class Scan:\n    class InnerProcessor: ...\n",
        )],
    )?;
    assert!(passed(&project.check(&[])?));
    Ok(())
}

#[test]
fn entity_the_unsafe_fix_renames_the_module_and_rewrites_every_importer() -> Outcome {
    let project = world(
        RULE,
        &[
            ("src/pkg/processors/scan/graph.py", SCAN),
            ("src/pkg/processors/scan/models.py", "class ScanResult: ...\n"),
            (
                "src/pkg/app.py",
                "from pkg.processors.scan.graph import ScanProcessor\nimport pkg.processors.scan.graph as g\n",
            ),
        ],
    )?;
    let out = project.check(&BOTH)?;
    assert_eq!(out.code, 0, "{out:?}");
    assert_eq!(text(&project, "src/pkg/processors/scan/processor.py")?, SCAN);
    assert!(!project.path().join("src/pkg/processors/scan/graph.py").exists());
    assert_eq!(
        text(&project, "src/pkg/app.py")?,
        "from pkg.processors.scan.processor import ScanProcessor\nimport pkg.processors.scan.processor as g\n"
    );
    Ok(())
}

#[test]
fn entity_the_fix_waits_for_the_unsafe_allowance() -> Outcome {
    let project = world(RULE, &[("src/pkg/processors/scan/scan.py", SCAN)])?;
    let out = project.check(&["--fix"])?;
    assert_eq!(out.code, 1, "{out:?}");
    assert_eq!(text(&project, "src/pkg/processors/scan/scan.py")?, SCAN);
    Ok(())
}

#[test]
fn entity_a_rename_that_would_hide_another_module_is_refused_and_leaves_the_tree() -> Outcome {
    let project = world(
        RULE,
        &[
            ("src/pkg/processors/scan/graph.py", SCAN),
            ("src/pkg/processors/scan/processor.py", "x = 1\n"),
        ],
    )?;
    let out = project.check(&BOTH)?;
    assert_eq!(out.code, 2, "{out:?}");
    assert_eq!(text(&project, "src/pkg/processors/scan/graph.py")?, SCAN);
    Ok(())
}

#[test]
fn entity_a_rule_with_no_fix_still_judges() -> Outcome {
    let project = world(PLAIN, &[("src/pkg/processors/scan/scan.py", SCAN)])?;
    let out = project.check(&[])?;
    assert_eq!(out.code, 1, "{out:?}");
    Ok(())
}

#[test]
fn entity_a_rename_remedy_without_an_entity_is_refused_at_load() -> Outcome {
    let rules = "- id: t.bad
  message: m
  check: {engine: tree, dirs: [\"src/*\"], remedy: rename}
  fix: {safety: unsafe}
";
    let project = world(rules, &[("src/pkg/a.py", "")])?;
    let out = project.check(&[])?;
    assert_eq!(out.code, 2, "{out:?}");
    Ok(())
}

const ADMITS: &str = "- id: t.package
  message: the package admits its own files
  check: {engine: tree, dirs: [\"src/*/processors/*\"], package: Processor, allow: [\"processor.py\", \"models.py\", \"ports.py\", \"nodes/\", \"models/\"]}
  fix: {safety: none, reason: x}
";

#[test]
fn package_an_entity_package_admits_its_entity_models_ports_nodes_and_models_folder() -> Outcome {
    let project = world(
        ADMITS,
        &[
            ("src/pkg/processors/scan/processor.py", SCAN),
            ("src/pkg/processors/scan/models.py", "class ScanResult: ...\n"),
            ("src/pkg/processors/scan/ports.py", "class ScanFile: ...\n"),
            ("src/pkg/processors/scan/nodes/read.py", "class ReadNode: ...\n"),
            ("src/pkg/processors/scan/models/a.py", "class A: ...\n"),
        ],
    )?;
    assert!(passed(&project.check(&[])?));
    Ok(())
}

#[test]
fn package_any_other_entry_of_an_entity_package_is_found_at_the_package() -> Outcome {
    let project = world(
        ADMITS,
        &[
            ("src/pkg/processors/scan/processor.py", SCAN),
            ("src/pkg/processors/scan/enums.py", "class Mode: ...\n"),
            ("src/pkg/processors/scan/graph.py", "x = 1\n"),
        ],
    )?;
    let out = project.check(&[])?;
    assert_eq!(out.code, 1, "{out:?}");
    assert!(
        out.stdout.contains(
            "src/pkg/processors/scan:1:1: t.package the package admits its own files: enums.py is not allowed"
        ),
        "{out:?}"
    );
    assert!(
        out.stdout
            .contains("t.package the package admits its own files: graph.py is not allowed"),
        "{out:?}"
    );
    Ok(())
}

#[test]
fn package_a_family_and_a_package_without_an_entity_are_not_judged() -> Outcome {
    let project = world(
        ADMITS,
        &[
            ("src/pkg/processors/scan/call.py", "class CallProcessor: ...\n"),
            ("src/pkg/processors/scan/search.py", "class SearchProcessor: ...\n"),
            ("src/pkg/processors/scan/enums.py", "class Mode: ...\n"),
            ("src/pkg/processors/plain/enums.py", "class Mode: ...\n"),
        ],
    )?;
    assert!(passed(&project.check(&[])?));
    Ok(())
}

#[test]
fn package_an_entity_below_a_folder_is_no_entity_of_its_own_module() -> Outcome {
    let project = world(
        ADMITS,
        &[
            ("src/pkg/processors/scan/nodes/read.py", "class ReadProcessor: ...\n"),
            ("src/pkg/processors/scan/enums.py", "class Mode: ...\n"),
        ],
    )?;
    assert!(passed(&project.check(&[])?));
    Ok(())
}

#[test]
fn package_the_module_holding_the_entity_is_not_read_by_allow_whatever_its_name() -> Outcome {
    let project = world(
        ADMITS,
        &[
            ("src/pkg/processors/scan/graph.py", SCAN),
            ("src/pkg/processors/scan/models.py", "class ScanResult: ...\n"),
        ],
    )?;
    assert!(passed(&project.check(&[])?));
    Ok(())
}
