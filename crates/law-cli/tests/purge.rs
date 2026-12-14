mod common;

use common::{Outcome, Project};

type Fault = Box<dyn std::error::Error>;

fn tests(config: &str) -> Result<Project, Fault> {
    let project = Project::new()?;
    project.file(
        "pyproject.toml",
        &format!(
            "[project]\nname = \"pkg\"\n\n[tool.law]\nroots = [\"src\", \"tests\"]\ncatalog = [\"eager\"]\nselect = [\"ost.tests-mirror-src\", \"elenchos.test-module-only\"]\n{config}"
        ),
    )?;
    project.file("src/pkg/a/b.py", "x = 1\n")?;
    project.file("tests/unit/pkg/a/test_b.py", "async def test_b() -> None: ...\n")?;
    project.file(
        "tests/unit/pkg/a/test_b_extra.py",
        "async def test_b_extra() -> None: ...\n",
    )?;
    Ok(project)
}

#[test]
fn test_stem_that_names_no_module_is_a_finding() -> Outcome {
    let out = tests("")?.run(&["check"])?;
    assert!(
        out.stdout.contains("test_b_extra.py mirrors no module"),
        "{}{}",
        out.stdout,
        out.stderr
    );
    assert!(!out.stdout.contains("test_b.py mirrors"), "{}", out.stdout);
    Ok(())
}

#[test]
fn test_stem_the_project_allows_is_exempt() -> Outcome {
    let out = tests("\n[tool.law.profiles.test]\nexempt = [\"test_b_extra.py\"]\n")?.run(&["check"])?;
    assert_eq!(out.code, 0, "{}{}", out.stdout, out.stderr);
    Ok(())
}

#[test]
fn test_module_holding_a_helper_is_a_finding() -> Outcome {
    let project = tests("")?;
    project.file(
        "tests/unit/pkg/a/test_b.py",
        "def helper() -> int:\n    return 1\n\n\nasync def test_b() -> None:\n    assert helper() == 1\n",
    )?;
    let out = project.run(&["check"])?;
    assert!(out.stdout.contains("elenchos.test-module-only"), "{}", out.stdout);
    Ok(())
}
