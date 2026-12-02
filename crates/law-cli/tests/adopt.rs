mod common;

use common::{Out, Outcome, Project};

const CODE: &str = "def run(a):\n    if a:\n        pass\n    elif a:  # law: ignore[lexis.no-elif]\n        pass\n";

fn checked(adopt: &str, format: &str) -> Result<Out, Box<dyn std::error::Error>> {
    let project = Project::new()?;
    project.config(&format!(
        "roots = [\"src\"]\ncatalogues = [\"eager\"]\nselect = [\"lexis.no-elif\"]\n{adopt}\n"
    ))?;
    project.file("src/pkg/a.py", CODE)?;
    project.run(&["check", "--output-format", format])
}

#[test]
fn adopt_absent_an_unlicensed_pragma_fails_and_silences_nothing() -> Outcome {
    let out = checked("", "text")?;
    assert_eq!(out.code, 1);
    assert!(out.stdout.contains("lexis.no-elif if/elif"), "{}", out.stdout);
    assert!(
        out.stdout.contains("Found 2 findings (2 errors, 0 warnings)."),
        "{}",
        out.stdout
    );
    Ok(())
}

#[test]
fn adopt_held_the_pragma_silences_its_line_and_warns() -> Outcome {
    let out = checked("adopt = { until = 2099-12-31 }", "text")?;
    assert_eq!(out.code, 0, "{}", out.stdout);
    assert!(!out.stdout.contains("lexis.no-elif if/elif"), "{}", out.stdout);
    assert!(
        out.stdout.contains(
            "Adoption until 2099-12-31: law.pragma report as warnings.\nFound 1 finding (0 errors, 1 warning)."
        ),
        "{}",
        out.stdout
    );
    Ok(())
}

#[test]
fn adopt_ended_the_findings_are_errors_again() -> Outcome {
    let out = checked("adopt = { until = \"2020-01-01\", rules = [\"lexis.*\"] }", "text")?;
    assert_eq!(out.code, 1);
    assert!(
        out.stdout
            .contains("Adoption ended on 2020-01-01: law.pragma, lexis.* are errors again."),
        "{}",
        out.stdout
    );
    Ok(())
}

#[test]
fn adopt_named_rules_are_warnings_while_it_holds() -> Outcome {
    let project = Project::new()?;
    project.config(
        "roots = [\"src\"]\ncatalogues = [\"eager\"]\nselect = [\"lexis.no-elif\"]\nadopt = { until = 2099-12-31, rules = [\"lexis.*\"] }\n",
    )?;
    project.file(
        "src/pkg/a.py",
        "def run(a):\n    if a:\n        pass\n    elif a:\n        pass\n",
    )?;
    let out = project.run(&["check"])?;
    assert_eq!(out.code, 0, "{}", out.stdout);
    assert!(out.stdout.contains("(0 errors, 1 warning)"), "{}", out.stdout);
    Ok(())
}

#[test]
fn adopt_is_in_the_json_report() -> Outcome {
    let out = checked("adopt = { until = 2099-12-31 }", "json")?;
    let report: serde_json::Value = serde_json::from_str(&out.stdout)?;
    assert_eq!(report["run"]["adoption"]["until"], "2099-12-31");
    Ok(())
}

#[test]
fn adopt_exceptions_init_scaffolds_one_exception_per_unlicensed_pragma() -> Outcome {
    let project = Project::new()?;
    project.config("roots = [\"src\"]\ncatalogues = [\"eager\"]\n")?;
    project.file(
        "src/pkg/a.py",
        "def run(a):\n    if a:\n        pass\n    ### the cache and the store differ.\n    elif a:  # law: ignore[lexis.no-elif]\n        pass\n\n\nx = 1  # noqa\n",
    )?;
    let out = project.run(&["exceptions", "init"])?;
    assert_eq!(out.code, 0, "{}", out.stderr);
    assert!(
        out.stdout.contains(
            "[[exception]]\nrule = \"lexis.no-elif\"\npath = \"src/pkg/a.py\"\nreach = \"pragma\"\nreason = \"the cache and the store differ.\"\napproved = \"\"\n"
        ),
        "{}",
        out.stdout
    );
    assert!(
        out.stdout.contains("### src/pkg/a.py:9: a bare pragma names no rule"),
        "{}",
        out.stdout
    );
    Ok(())
}

#[test]
fn adopt_exceptions_init_folds_the_pragmas_of_one_file_rule_and_reason_into_one_exception() -> Outcome {
    let project = Project::new()?;
    project.config("roots = [\"src\"]\ncatalogues = [\"eager\"]\n")?;
    project.file(
        "src/pkg/a.py",
        "def run(a, b, c):\n    if a:\n        pass\n    ### a decision table nobody wrote down yet.\n    elif b:  # law: ignore[lexis.no-elif]\n        pass\n    ### a decision table nobody wrote down yet.\n    elif c:  # law: ignore[lexis.no-elif]\n        pass\n    ### a decision table nobody wrote down yet.\n    elif a:  # law: ignore[lexis.no-elif]\n        pass\n",
    )?;
    let out = project.run(&["exceptions", "init"])?;
    assert_eq!(out.code, 0, "{}", out.stderr);
    assert_eq!(
        out.stdout.matches("rule = \"lexis.no-elif\"").count(),
        1,
        "{}",
        out.stdout
    );
    assert!(out.stdout.contains("### 3 pragmas: lines 5, 8, 11\n"), "{}", out.stdout);
    Ok(())
}
