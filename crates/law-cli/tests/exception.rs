mod common;

use common::{ELIF, Outcome, Project, WITH_ELIF, passed};

const FILE: &str = "law.exceptions.toml";

fn exception(rule: &str, target: &str, expires: Option<&str>) -> String {
    let expiry = expires.map_or_else(String::new, |day| format!("expires = \"{day}\"\n"));
    format!("[[exception]]\nrule = \"{rule}\"\n{target}\nreason = \"legacy\"\napproved = \"damien\"\n{expiry}\n")
}

fn project(exceptions: &str) -> Result<Project, Box<dyn std::error::Error>> {
    let project = Project::with_rules("[\"src\"]", ELIF)?;
    project.config(&format!(
        "roots = [\"src\"]\ncatalogues = [\"cat/\"]\nexceptions = \"{FILE}\"\n"
    ))?;
    project.file(FILE, exceptions)?;
    project.file("src/pkg/a.py", WITH_ELIF)?;
    project.file("src/pkg/b.py", WITH_ELIF)?;
    Ok(project)
}

#[test]
fn exception_silences_by_path() -> Outcome {
    let project = project(&exception("t.elif", "path = \"src/pkg/a.py\"", None))?;
    let out = project.check(&[])?;
    assert_eq!(
        out.stdout,
        "src/pkg/b.py:3:1: t.elif no elif\n\nFound 1 finding (1 error, 0 warnings).\n"
    );
    assert_eq!(out.stderr, "");
    assert_eq!(out.code, 1);
    Ok(())
}

#[test]
fn exception_path_glob_and_every_selector_form_silence() -> Outcome {
    for selector in ["t.elif", "t.*", "law=5", "ALL"] {
        let project = project(&exception(selector, "path = \"src/pkg/*.py\"", None))?;
        assert!(passed(&project.check(&[])?), "selector {selector}");
    }
    Ok(())
}

#[test]
fn exception_of_another_rule_silences_nothing_and_is_unused() -> Outcome {
    let project = project(&exception("t.other", "path = \"src/pkg/*.py\"", None))?;
    let out = project.check(&[])?;
    assert_eq!(
        out.stdout,
        "law.exceptions.toml:1:1: law.exception-unused the exception silences nothing: remove it: `t.other` at src/pkg/*.py\nsrc/pkg/a.py:3:1: t.elif no elif\nsrc/pkg/b.py:3:1: t.elif no elif\n\nFound 3 findings (3 errors, 0 warnings).\n"
    );
    assert_eq!(out.code, 1);
    Ok(())
}

#[test]
fn exception_expired_does_not_silence_and_is_reported() -> Outcome {
    let project = project(&exception("t.elif", "path = \"src/pkg/a.py\"", Some("2000-01-01")))?;
    let out = project.check(&[])?;
    assert_eq!(
        out.stdout,
        "law.exceptions.toml:1:1: law.exception-expired the exception has expired: renew it or remove it: `t.elif` at src/pkg/a.py\nsrc/pkg/a.py:3:1: t.elif no elif\nsrc/pkg/b.py:3:1: t.elif no elif\n\nFound 3 findings (3 errors, 0 warnings).\n"
    );
    assert_eq!(out.code, 1);
    Ok(())
}

#[test]
fn exception_expiring_in_the_future_silences() -> Outcome {
    let project = project(&exception("t.elif", "path = \"src/pkg/*.py\"", Some("2999-12-31")))?;
    assert!(passed(&project.check(&[])?));
    Ok(())
}

#[test]
fn exception_unused_is_reported_in_a_whole_tree_run() -> Outcome {
    let project = project(&format!(
        "{}{}",
        exception("t.elif", "path = \"src/pkg/*.py\"", None),
        exception("t.elif", "path = \"src/gone/*.py\"", None)
    ))?;
    let out = project.check(&[])?;
    assert_eq!(
        out.stdout,
        "law.exceptions.toml:1:1: law.exception-unused the exception silences nothing: remove it: `t.elif` at src/gone/*.py\n\nFound 1 finding (1 error, 0 warnings).\n"
    );
    assert_eq!(out.code, 1);
    Ok(())
}

#[test]
fn exception_unused_is_not_reported_when_paths_are_given() -> Outcome {
    let project = project(&exception("t.elif", "path = \"src/gone/*.py\"", None))?;
    let out = project.check(&["src/pkg/a.py"])?;
    assert_eq!(
        out.stdout,
        "src/pkg/a.py:3:1: t.elif no elif\n\nFound 1 finding (1 error, 0 warnings).\n"
    );
    Ok(())
}

#[test]
fn exception_reserved_rules_cannot_be_deselected() -> Outcome {
    let project = project(&exception("t.other", "path = \"src/*\"", Some("2000-01-01")))?;
    let out = project.check(&[
        "--ignore",
        "law.exception-expired",
        "--ignore",
        "law.exception-unused",
        "--select",
        "t.elif",
    ])?;
    assert_eq!(
        out.stdout,
        "law.exceptions.toml:1:1: law.exception-expired the exception has expired: renew it or remove it: `t.other` at src/*\nsrc/pkg/a.py:3:1: t.elif no elif\nsrc/pkg/b.py:3:1: t.elif no elif\n\nFound 3 findings (3 errors, 0 warnings).\n"
    );
    assert_eq!(out.code, 1);
    Ok(())
}

#[test]
fn exception_reserved_rules_cannot_be_silenced_by_an_exception() -> Outcome {
    let both = format!(
        "{}{}",
        exception("law.exception-expired", "path = \"law.exceptions.toml\"", None),
        exception("t.other", "path = \"src/*\"", Some("2000-01-01"))
    );
    let out = project(&both)?.check(&[])?;
    assert!(
        out.stdout.contains("law.exception-expired the exception has expired"),
        "{}",
        out.stdout
    );
    assert_eq!(out.code, 1);
    Ok(())
}

const SYMBOLS: &str = "def run():\n    if a:\n        pass\n    elif b:\n        pass\n\n\nclass Box:\n    def open(self):\n        if a:\n            pass\n        elif b:\n            pass\n\n    def shut(self):\n        if a:\n            pass\n        elif b:\n            pass\n\n\n@wrap\ndef late():\n    if a:\n        pass\n    elif b:\n        pass\n";

fn symbols(symbol: &str) -> Result<Project, Box<dyn std::error::Error>> {
    let project = project(&exception(
        "t.elif",
        &format!("path = \"src/pkg/a.py\"\nsymbol = \"{symbol}\""),
        None,
    ))?;
    project.file("src/pkg/a.py", SYMBOLS)?;
    Ok(project)
}

#[test]
fn exception_symbol_drops_only_the_findings_inside_a_function() -> Outcome {
    let out = symbols("run")?.check(&["src/pkg/a.py"])?;
    assert!(!out.stdout.contains("a.py:4:"), "{}", out.stdout);
    assert!(out.stdout.contains("a.py:12:"), "{}", out.stdout);
    assert!(out.stdout.contains("a.py:18:"), "{}", out.stdout);
    assert!(out.stdout.contains("a.py:26:"), "{}", out.stdout);
    Ok(())
}

#[test]
fn exception_symbol_drops_the_findings_inside_a_class() -> Outcome {
    let out = symbols("Box")?.check(&["src/pkg/a.py"])?;
    assert!(out.stdout.contains("a.py:4:"), "{}", out.stdout);
    assert!(!out.stdout.contains("a.py:12:"), "{}", out.stdout);
    assert!(!out.stdout.contains("a.py:18:"), "{}", out.stdout);
    assert!(out.stdout.contains("a.py:26:"), "{}", out.stdout);
    Ok(())
}

#[test]
fn exception_symbol_drops_the_findings_inside_a_method() -> Outcome {
    let out = symbols("Box.open")?.check(&["src/pkg/a.py"])?;
    assert!(out.stdout.contains("a.py:4:"), "{}", out.stdout);
    assert!(!out.stdout.contains("a.py:12:"), "{}", out.stdout);
    assert!(out.stdout.contains("a.py:18:"), "{}", out.stdout);
    Ok(())
}

#[test]
fn exception_symbol_covers_a_decorated_definition() -> Outcome {
    let out = symbols("late")?.check(&["src/pkg/a.py"])?;
    assert!(!out.stdout.contains("a.py:26:"), "{}", out.stdout);
    assert!(out.stdout.contains("a.py:4:"), "{}", out.stdout);
    Ok(())
}

#[test]
fn exception_symbol_naming_nothing_silences_nothing_and_is_unused() -> Outcome {
    let out = symbols("ghost")?.check(&[])?;
    assert!(
        out.stdout
            .contains("law.exception-unused the exception silences nothing"),
        "{}",
        out.stdout
    );
    assert!(out.stdout.contains("a.py:4:"), "{}", out.stdout);
    Ok(())
}

#[test]
fn exception_symbol_that_held_something_is_not_unused() -> Outcome {
    let out = symbols("run")?.check(&[])?;
    assert!(!out.stdout.contains("exception-unused"), "{}", out.stdout);
    Ok(())
}

#[test]
fn exception_with_symbol_but_no_path_is_a_fault() -> Outcome {
    let project = project(&exception("t.elif", "symbol = \"pkg.a.run\"", None))?;
    let out = project.check(&[])?;
    assert_eq!(out.code, 2);
    assert_eq!(out.stdout, "");
    assert_eq!(out.stderr, "exception to `t.elif`: `symbol` needs a `path`\n");
    Ok(())
}

#[test]
fn exception_without_path_or_symbol_is_a_fault() -> Outcome {
    let project = project(&exception("t.elif", "", None))?;
    let out = project.check(&[])?;
    assert_eq!(out.code, 2);
    assert_eq!(out.stdout, "");
    assert!(out.stderr.contains(FILE), "{}", out.stderr);
    Ok(())
}

#[test]
fn exception_standing_silences_what_grows_and_is_never_unused() -> Outcome {
    let project = project(&format!(
        "{}{}",
        exception("t.elif", "path = \"src/pkg/*.py\"\nreach = \"standing\"", None),
        exception("t.elif", "path = \"src/later/*.py\"\nreach = \"standing\"", None)
    ))?;
    let out = project.check(&[])?;
    assert_eq!(out.stdout, "All checks passed.\n");
    assert!(passed(&out));
    Ok(())
}

const OVERLOADS: &str = "@overload\ndef run(a: int) -> int:\n    if a:\n        pass\n    elif b:\n        pass\n\n\n@overload\ndef run(a: str) -> str:\n    if a:\n        pass\n    elif b:\n        pass\n\n\ndef other():\n    if a:\n        pass\n    elif b:\n        pass\n";

#[test]
fn exception_symbol_covers_every_definition_of_an_overload_family() -> Outcome {
    let project = symbols("run")?;
    project.file("src/pkg/a.py", OVERLOADS)?;
    let out = project.check(&["src/pkg/a.py"])?;
    assert!(!out.stdout.contains("a.py:5:"), "{}", out.stdout);
    assert!(!out.stdout.contains("a.py:13:"), "{}", out.stdout);
    assert!(out.stdout.contains("a.py:20:"), "{}", out.stdout);
    Ok(())
}

const LAMBDA: &str = "- id: t.lambda
  message: no lambda
  tags: {law: \"7\"}
  scope: {include: [\"src/**/*.py\"]}
  check: {engine: pattern, rule: {kind: lambda}}
  fix: {safety: none, reason: x}
";

fn assigned(symbol: &str) -> Result<Project, Box<dyn std::error::Error>> {
    let project = Project::with_rules("[\"src\"]", LAMBDA)?;
    project.config(&format!(
        "roots = [\"src\"]\ncatalogues = [\"cat/\"]\nexceptions = \"{FILE}\"\n"
    ))?;
    project.file(
        FILE,
        &exception(
            "t.lambda",
            &format!("path = \"src/pkg/a.py\"\nsymbol = \"{symbol}\""),
            None,
        ),
    )?;
    project.file(
        "src/pkg/a.py",
        "HANDLERS: Final = {\"a\": lambda: 1}\nPLAIN = lambda: 2\ntype Thunk = Callable[[], int]\n\n\nclass Box:\n    KEY = lambda: 3\n\n\ndef run():\n    return lambda: 4\n",
    )?;
    Ok(project)
}

#[test]
fn exception_symbol_covers_an_annotated_module_assignment() -> Outcome {
    let out = assigned("HANDLERS")?.check(&["src/pkg/a.py"])?;
    assert!(!out.stdout.contains("a.py:1:"), "{}", out.stdout);
    assert!(out.stdout.contains("a.py:2:"), "{}", out.stdout);
    assert!(out.stdout.contains("a.py:11:"), "{}", out.stdout);
    Ok(())
}

#[test]
fn exception_symbol_covers_a_plain_module_assignment() -> Outcome {
    let out = assigned("PLAIN")?.check(&["src/pkg/a.py"])?;
    assert!(out.stdout.contains("a.py:1:"), "{}", out.stdout);
    assert!(!out.stdout.contains("a.py:2:"), "{}", out.stdout);
    Ok(())
}

#[test]
fn exception_symbol_covers_a_class_attribute() -> Outcome {
    let out = assigned("Box.KEY")?.check(&["src/pkg/a.py"])?;
    assert!(!out.stdout.contains("a.py:7:"), "{}", out.stdout);
    assert!(out.stdout.contains("a.py:1:"), "{}", out.stdout);
    Ok(())
}

fn reasoned(reason: &str, count: usize) -> String {
    let one = format!(
        "[[exception]]\nrule = \"t.elif\"\npath = \"src/pkg/a.py\"\nreason = \"{reason}\"\napproved = \"damien\"\n\n"
    );
    one.repeat(count)
}

#[test]
fn exception_with_a_placeholder_reason_is_invalid() -> Outcome {
    for reason in ["TODO", "todo: explain", "## PRIVATE #####", "  ", "TBD"] {
        let out = project(&reasoned(reason, 1))?.check(&[])?;
        assert!(out.stdout.contains("law.exception-invalid"), "{reason}: {}", out.stdout);
        assert!(
            out.stdout.contains("its reason is a placeholder"),
            "{reason}: {}",
            out.stdout
        );
    }
    Ok(())
}

#[test]
fn exception_with_a_real_reason_is_not_invalid() -> Outcome {
    let out = project(&reasoned("legacy wire, replaced by the v2 door", 1))?.check(&[])?;
    assert!(!out.stdout.contains("law.exception-invalid"), "{}", out.stdout);
    Ok(())
}

#[test]
fn exception_written_twice_is_invalid_once() -> Outcome {
    let out = project(&reasoned("legacy wire", 3))?.check(&[])?;
    assert_eq!(
        out.stdout.matches("written twice with the same reason").count(),
        2,
        "{}",
        out.stdout
    );
    Ok(())
}

#[test]
fn exception_whose_rule_scope_excludes_its_path_is_stale() -> Outcome {
    let project = project(&exception("t.elif", "path = \"docs/a.py\"", None))?;
    project.file("docs/a.py", WITH_ELIF)?;
    let out = project.check(&[])?;
    assert!(
        out.stdout.contains("the rule's scope excludes the path"),
        "{}",
        out.stdout
    );
    Ok(())
}
