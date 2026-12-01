mod common;

use common::{Out, Outcome, Project};

const ELIF: &str = "def run(a):\n    if a:\n        pass\n    elif a:\n        pass\n";

fn checked(config: &str, args: &[&str]) -> Result<Out, Box<dyn std::error::Error>> {
    let project = Project::new()?;
    project.config(&format!(
        "roots = [\"src\"]\ncatalog = [\"eager\"]\nselect = [\"lexis.no-elif\", \"natures.door-decorator\"]\n{config}"
    ))?;
    project.file("src/pkg/a.py", ELIF)?;
    project.file("src/pkg/cli/b.py", "@app.command\ndef serve() -> None: ...\n")?;
    let mut all = vec!["check"];
    all.extend_from_slice(args);
    project.run(&all)
}

#[test]
fn severity_rules_set_warn_turns_an_error_rule_to_warnings() -> Outcome {
    let out = checked("\n[rules]\n\"lexis.*\" = \"warn\"\n", &[])?;
    assert_eq!(out.code, 0, "{}", out.stdout);
    assert!(
        out.stdout.contains("Severity changed: lexis.* → warn."),
        "{}",
        out.stdout
    );
    assert!(out.stdout.contains("(0 errors, 2 warnings)"), "{}", out.stdout);
    Ok(())
}

#[test]
fn severity_rules_set_error_fails_on_a_warning_rule() -> Outcome {
    let out = checked("\n[rules]\n\"natures.door-decorator\" = \"error\"\n", &[])?;
    assert_eq!(out.code, 1);
    assert!(out.stdout.contains("(2 errors, 0 warnings)"), "{}", out.stdout);
    Ok(())
}

#[test]
fn severity_rules_ignore_keeps_the_rule_from_running_and_the_most_specific_wins() -> Outcome {
    let out = checked(
        "\n[rules]\nALL = \"ignore\"\n\"natures.door-decorator\" = \"warn\"\n",
        &[],
    )?;
    assert_eq!(out.code, 0, "{}", out.stdout);
    assert!(!out.stdout.contains("lexis.no-elif"), "{}", out.stdout);
    assert!(out.stdout.contains("natures.door-decorator"), "{}", out.stdout);
    Ok(())
}

#[test]
fn severity_the_command_line_wins_over_the_configuration() -> Outcome {
    let out = checked("\n[rules]\n\"lexis.*\" = \"error\"\n", &["--warn", "lexis.no-elif"])?;
    assert_eq!(out.code, 0, "{}", out.stdout);
    let out = checked("", &["--error", "natures.door-decorator"])?;
    assert!(out.stdout.contains("(2 errors, 0 warnings)"), "{}", out.stdout);
    Ok(())
}

#[test]
fn severity_exit_zero_and_error_on_warning_read_the_findings_as_ty_does() -> Outcome {
    assert_eq!(checked("", &["--exit-zero"])?.code, 0);
    let warned = checked("\n[rules]\nALL = \"warn\"\n", &["--error-on-warning"])?;
    assert_eq!(warned.code, 1, "{}", warned.stdout);
    let both = checked("", &["--exit-zero", "--error-on-warning"])?;
    assert_eq!(both.code, 2);
    Ok(())
}

#[test]
fn severity_a_bad_level_or_selector_is_refused_at_load() -> Outcome {
    assert_eq!(checked("\n[rules]\n\"lexis.*\" = \"loud\"\n", &[])?.code, 2);
    assert_eq!(checked("\n[rules]\n\"Bad Selector\" = \"warn\"\n", &[])?.code, 2);
    Ok(())
}

#[test]
fn severity_is_in_the_json_report() -> Outcome {
    let out = checked("\n[rules]\n\"lexis.*\" = \"warn\"\n", &["--output-format", "json"])?;
    let report: serde_json::Value = serde_json::from_str(&out.stdout)?;
    assert_eq!(report["run"]["severity"]["lexis.*"], "warn");
    Ok(())
}
