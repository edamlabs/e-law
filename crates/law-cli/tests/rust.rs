mod common;

use common::{Outcome, Project};

#[test]
fn rust_a_rule_on_an_engine_that_reads_python_only_is_refused_at_load() -> Outcome {
    let project = Project::new()?;
    project.config("roots = [\"src\"]\ncatalog = [\"cat/\"]\n")?;
    project.file(
        "cat/catalog.toml",
        "name = \"t\"\nversion = \"1\"\ndescription = \"d\"\nlanguage = \"rust\"\n",
    )?;
    project.file(
        "cat/rules/r.yml",
        "- id: t.shape\n  message: m\n  check: {engine: shape, functions: {max: 1}}\n  fix: {safety: none, reason: x}\n",
    )?;
    let out = project.run(&["check"])?;
    assert_eq!(out.code, 2);
    assert!(
        out.stderr
            .contains("rule `t.shape` runs on shape, which reads Python only"),
        "{}",
        out.stderr
    );
    Ok(())
}

#[test]
fn rust_a_mixed_project_reports_each_language_by_its_own_catalog() -> Outcome {
    let project = Project::new()?;
    project.config(
        "roots = [\"src\"]\ncatalog = [\"eager\", \"rust/eager\"]\nselect = [\"lexis.no-elif\", \"symbolon.no-unwrap\"]\n",
    )?;
    project.file(
        "src/pkg/a.py",
        "def run(a):\n    if a:\n        pass\n    elif a:\n        pass\n",
    )?;
    project.file("src/lib.rs", "fn run(x: Option<u8>) -> u8 { x.unwrap() }\n")?;
    let out = project.run(&["check"])?;
    assert_eq!(out.code, 1, "{}{}", out.stdout, out.stderr);
    assert!(out.stdout.contains("src/pkg/a.py:4:5: lexis.no-elif"), "{}", out.stdout);
    assert!(
        out.stdout.contains("src/lib.rs:1:31: symbolon.no-unwrap"),
        "{}",
        out.stdout
    );
    Ok(())
}

#[test]
fn rust_python_and_rust_catalogs_never_judge_each_others_files() -> Outcome {
    let project = Project::new()?;
    project.config("roots = [\"src\"]\ncatalog = [\"rust/eager\"]\n")?;
    project.file("src/pkg/a.py", "x = 1  # a comment\nprint(1)\n")?;
    let out = project.run(&["check"])?;
    assert_eq!(out.code, 0, "{}", out.stdout);
    Ok(())
}

#[test]
fn rust_the_built_in_catalog_proves_its_cases() -> Outcome {
    let out = Project::new()?.run(&["test", "--catalog", "rust/eager"])?;
    assert_eq!(out.code, 0, "{}", out.stdout);
    assert!(out.stdout.contains("0 failed, 0 untested"), "{}", out.stdout);
    Ok(())
}

#[test]
fn rust_a_build_script_named_by_its_manifest_may_print_as_build_rs_does() -> Outcome {
    let project = Project::new()?;
    project
        .config("roots = [\"src\", \"tools\"]\ncatalog = [\"rust/eager\"]\nselect = [\"banks.no-print-macro\"]\n")?;
    project.file(
        "Cargo.toml",
        "[package]\nname = \"a\"\nversion = \"0.1.0\"\nbuild = \"tools/link.rs\"\n",
    )?;
    project.file(
        "tools/link.rs",
        "fn main() { println!(\"cargo:rerun-if-changed=x\"); }\n",
    )?;
    project.file("src/lib.rs", "pub fn run() { println!(\"x\"); }\n")?;
    let out = project.run(&["check"])?;
    assert_eq!(out.code, 1, "{}{}", out.stdout, out.stderr);
    assert!(out.stdout.contains("src/lib.rs"), "{}", out.stdout);
    assert!(!out.stdout.contains("tools/link.rs"), "{}", out.stdout);
    Ok(())
}
