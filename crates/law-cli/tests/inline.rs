mod common;

use common::{Outcome, Project};

const ELIF: &str = "def run(a):\n    if a:\n        pass\n    elif a:  # law: ignore[lexis.no-elif]\n        pass\n";
const LICENCE: &str = "rule = \"lexis.no-elif\"\npath = \"src/pkg/a.py\"\nreach = \"pragma\"\nreason = \"two stores differ\"\napproved = \"Damien\"\n";

fn project(config: (&str, &str)) -> Result<Project, Box<dyn std::error::Error>> {
    let project = Project::new()?;
    project.file(config.0, config.1)?;
    project.file("src/pkg/a.py", ELIF)?;
    Ok(project)
}

#[test]
fn inline_exceptions_in_law_toml_license_the_pragma() -> Outcome {
    let project = project((
        "law.toml",
        &format!("roots = [\"src\"]\ncatalog = [\"eager\"]\nselect = [\"lexis.no-elif\"]\n\n[[exception]]\n{LICENCE}"),
    ))?;
    let out = project.run(&["check"])?;
    assert_eq!(out.code, 0, "{}{}", out.stdout, out.stderr);
    assert!(out.stderr.is_empty(), "{}", out.stderr);
    Ok(())
}

#[test]
fn inline_exceptions_in_pyproject_take_the_same_syntax() -> Outcome {
    let project = project((
        "pyproject.toml",
        &format!(
            "[project]\nname = \"p\"\n\n[tool.law]\nroots = [\"src\"]\ncatalog = [\"eager\"]\nselect = [\"lexis.no-elif\"]\n\n[[tool.law.exception]]\n{LICENCE}"
        ),
    ))?;
    assert_eq!(project.run(&["check"])?.code, 0);
    Ok(())
}

#[test]
fn inline_the_former_file_still_licenses_and_init_moves_it_into_the_configuration() -> Outcome {
    let project = project((
        "law.toml",
        "roots = [\"src\"]\ncatalog = [\"eager\"]\nselect = [\"lexis.no-elif\"]\nexceptions = \"ex.toml\"\n",
    ))?;
    project.file("ex.toml", &format!("[[exception]]\n{LICENCE}"))?;
    let out = project.run(&["check"])?;
    assert_eq!(out.code, 0, "{}", out.stdout);
    let init = project.run(&["exceptions", "init"])?;
    assert!(
        init.stdout
            .contains("[[exception]]\nrule = \"lexis.no-elif\"\npath = \"src/pkg/a.py\""),
        "{}",
        init.stdout
    );
    Ok(())
}

#[test]
fn inline_init_writes_the_pyproject_form_in_a_pyproject() -> Outcome {
    let project = project((
        "pyproject.toml",
        "[project]\nname = \"p\"\n\n[tool.law]\nroots = [\"src\"]\ncatalog = [\"eager\"]\n",
    ))?;
    let out = project.run(&["exceptions", "init"])?;
    assert!(
        out.stdout.contains("[[tool.law.exception]]\nrule = \"lexis.no-elif\""),
        "{}",
        out.stdout
    );
    Ok(())
}
