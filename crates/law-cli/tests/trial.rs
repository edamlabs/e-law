mod common;

use common::{Outcome, Project};
use serde_json::{Value, json};

const GOOD: &str = "- id: t.elif
  message: no elif
  scope: {include: [\"src/**/*.py\"]}
  check: {engine: pattern, rule: {kind: elif_clause}}
  fix: {safety: none, reason: x}
  cases:
    valid: [\"x = a if b else c\\n\"]
    invalid: [\"if a:\\n    pass\\nelif b:\\n    pass\\n\"]
";

const SWAP: &str = "- id: t.swap
  message: use new
  scope: {include: [\"src/**/*.py\"]}
  check:
    engine: pattern
    rule: {pattern: \"old($A)\"}
    fix: \"new($A)\"
  fix: {safety: safe}
  cases:
    valid: [\"new(1)\\n\"]
    invalid: [\"old(1)\\n\"]
    fixed: [{code: \"old(1)\\n\", expect: \"new(1)\\n\"}]
";

fn project(rules: &str) -> Result<Project, Box<dyn std::error::Error>> {
    Project::with_rules("[\"src\"]", rules)
}

fn test(rules: &str, args: &[&str]) -> Result<common::Out, Box<dyn std::error::Error>> {
    let mut all = vec!["test"];
    all.extend_from_slice(args);
    project(rules)?.run(&all)
}

#[test]
fn trial_passing_rule_prints_only_the_summary_and_exits_0() -> Outcome {
    let out = test(GOOD, &[])?;
    assert_eq!(out.stdout, "Tested 1 rule, 2 cases: 0 failed, 0 untested.\n");
    assert_eq!(out.stderr, "");
    assert_eq!(out.code, 0);
    Ok(())
}

#[test]
fn trial_fixed_case_passes_when_the_fix_gives_the_expected_text() -> Outcome {
    let out = test(SWAP, &[])?;
    assert_eq!(out.stdout, "Tested 1 rule, 3 cases: 0 failed, 0 untested.\n");
    assert_eq!(out.code, 0);
    Ok(())
}

#[test]
fn trial_valid_case_that_is_caught_fails() -> Outcome {
    let rules = GOOD.replace(
        "valid: [\"x = a if b else c\\n\"]",
        "valid: [\"if a:\\n    pass\\nelif b:\\n    pass\\n\"]",
    );
    let out = test(&rules, &[])?;
    assert_eq!(
        out.stdout,
        "t.elif: valid case 1: expected no finding, found 1 (the first at 3:1)\n\nTested 1 rule, 2 cases: 1 failed, 0 untested.\n"
    );
    assert_eq!(out.code, 1);
    Ok(())
}

#[test]
fn trial_invalid_case_that_is_not_caught_fails() -> Outcome {
    let rules = GOOD.replace(
        "invalid: [\"if a:\\n    pass\\nelif b:\\n    pass\\n\"]",
        "invalid: [\"x = 1\\n\"]",
    );
    let out = test(&rules, &[])?;
    assert_eq!(
        out.stdout,
        "t.elif: invalid case 1: expected a finding, found none\n\nTested 1 rule, 2 cases: 1 failed, 0 untested.\n"
    );
    assert_eq!(out.code, 1);
    Ok(())
}

#[test]
fn trial_rule_without_an_invalid_case_fails() -> Outcome {
    let rules = GOOD.replace("    invalid: [\"if a:\\n    pass\\nelif b:\\n    pass\\n\"]\n", "");
    let out = test(&rules, &[])?;
    assert_eq!(out.code, 1, "{out:?}");
    assert!(
        out.stdout
            .contains("t.elif: invalid: no case: an unproven rule is not a rule"),
        "{}",
        out.stdout
    );
    assert!(out.stdout.contains("1 failed"), "{}", out.stdout);
    Ok(())
}

#[test]
fn trial_rule_with_no_cases_at_all_fails() -> Outcome {
    let rules = GOOD.split("  cases:").next().ok_or("no split")?;
    let out = test(rules, &[])?;
    assert_eq!(out.code, 1, "{out:?}");
    assert!(
        out.stdout.contains("no case: an unproven rule is not a rule"),
        "{}",
        out.stdout
    );
    Ok(())
}

#[test]
fn trial_fixable_rule_without_a_fixed_case_fails() -> Outcome {
    let rules = SWAP.replace("    fixed: [{code: \"old(1)\\n\", expect: \"new(1)\\n\"}]\n", "");
    let out = test(&rules, &[])?;
    assert_eq!(out.code, 1, "{out:?}");
    assert!(
        out.stdout
            .contains("t.swap: fixed: no case: an unproven rule is not a rule"),
        "{}",
        out.stdout
    );
    Ok(())
}

#[test]
fn trial_unsafe_fixable_rule_without_a_fixed_case_fails_too() -> Outcome {
    let rules = SWAP
        .replace("safety: safe", "safety: unsafe")
        .replace("    fixed: [{code: \"old(1)\\n\", expect: \"new(1)\\n\"}]\n", "");
    let out = test(&rules, &[])?;
    assert_eq!(out.code, 1, "{out:?}");
    assert!(out.stdout.contains("t.swap: fixed: no case"), "{}", out.stdout);
    Ok(())
}

#[test]
fn trial_unfixable_rule_needs_no_fixed_case() -> Outcome {
    assert_eq!(test(GOOD, &[])?.code, 0);
    Ok(())
}

#[test]
fn trial_fixed_case_with_the_wrong_expectation_fails() -> Outcome {
    let rules = SWAP.replace("expect: \"new(1)\\n\"", "expect: \"newer(1)\\n\"");
    let out = test(&rules, &[])?;
    assert_eq!(
        out.stdout,
        "t.swap: fixed case 1: the fix gives \"new(1)\\n\", expected \"newer(1)\\n\"\n\nTested 1 rule, 3 cases: 1 failed, 0 untested.\n"
    );
    assert_eq!(out.code, 1);
    Ok(())
}

#[test]
fn trial_fixed_case_still_caught_after_the_fix_fails() -> Outcome {
    let rules = SWAP
        .replace("fix: \"new($A)\"", "fix: \"old($A)\"")
        .replace("expect: \"new(1)\\n\"", "expect: \"old(1)\\n\"");
    let out = test(&rules, &[])?;
    assert_eq!(
        out.stdout,
        "t.swap: fixed case 1: found 1 (the first at 1:1) after the fix\n\nTested 1 rule, 3 cases: 1 failed, 0 untested.\n"
    );
    assert_eq!(out.code, 1);
    Ok(())
}

#[test]
fn trial_each_failure_kind_reports_its_own_line_in_order() -> Outcome {
    let rules = SWAP
        .replace("valid: [\"new(1)\\n\"]", "valid: [\"new(1)\\n\", \"old(2)\\n\"]")
        .replace("invalid: [\"old(1)\\n\"]", "invalid: [\"old(1)\\n\", \"z = 1\\n\"]")
        .replace("expect: \"new(1)\\n\"", "expect: \"nope\\n\"");
    let out = test(&rules, &[])?;
    assert_eq!(
        out.stdout,
        "t.swap: valid case 2: expected no finding, found 1 (the first at 1:1)\nt.swap: invalid case 2: expected a finding, found none\nt.swap: fixed case 1: the fix gives \"new(1)\\n\", expected \"nope\\n\"\n\nTested 1 rule, 5 cases: 3 failed, 0 untested.\n"
    );
    Ok(())
}

#[test]
fn trial_case_path_places_the_snippet_inside_or_outside_the_scope() -> Outcome {
    let rules = GOOD.replace(
        "valid: [\"x = a if b else c\\n\"]",
        "valid: [{path: \"docs/x.py\", code: \"if a:\\n    pass\\nelif b:\\n    pass\\n\"}]",
    );
    let out = test(&rules, &[])?;
    assert_eq!(out.stdout, "Tested 1 rule, 2 cases: 0 failed, 0 untested.\n", "{out:?}");
    let inside = GOOD.replace(
        "invalid: [\"if a:\\n    pass\\nelif b:\\n    pass\\n\"]",
        "invalid: [{path: \"docs/x.py\", code: \"if a:\\n    pass\\nelif b:\\n    pass\\n\"}]",
    );
    let out = test(&inside, &[])?;
    assert_eq!(
        out.stdout,
        "t.elif: invalid case 1: expected a finding, found none\n\nTested 1 rule, 2 cases: 1 failed, 0 untested.\n"
    );
    Ok(())
}

const TREE: &str = "- id: t.logic
  message: no helper
  check: {engine: tree, dirs: [\"src/*/logic\"], deny: [\"helper.py\"]}
  fix: {safety: none, reason: x}
  cases:
    valid:
      - files: {src/pkg/logic/models.py: \"x = 1\\n\"}
    invalid:
      - files: {src/pkg/logic/models.py: \"x = 1\\n\", src/pkg/logic/helper.py: \"x = 1\\n\"}
";

const TY: &str = "- id: t.ty
  message: types hold
  check: {engine: ty}
  fix: {safety: none, reason: x}
  cases:
    valid:
      - files: {src/pkg/a.py: \"x: int = 1\\n\"}
    invalid:
      - files: {src/pkg/a.py: \"x: int = 'a'\\n\"}
";

const TACH: &str = "- id: t.tach
  message: declared
  check: {engine: tach, code: UndeclaredDependency}
  fix: {safety: none, reason: x}
  cases:
    valid:
      - files:
          tach.toml: \"source_roots = [\\\"src\\\"]\\nlayers_explicit_depends_on = true\\n\\n[[modules]]\\npath = \\\"pkg.a\\\"\\ndepends_on = [\\\"pkg.b\\\"]\\n\\n[[modules]]\\npath = \\\"pkg.b\\\"\\ndepends_on = []\\n\"
          src/pkg/__init__.py: \"\"
          src/pkg/a.py: \"from pkg import b\\n\"
          src/pkg/b.py: \"y = 1\\n\"
    invalid:
      - files:
          tach.toml: \"source_roots = [\\\"src\\\"]\\nlayers_explicit_depends_on = true\\n\\n[[modules]]\\npath = \\\"pkg.a\\\"\\ndepends_on = []\\n\\n[[modules]]\\npath = \\\"pkg.b\\\"\\ndepends_on = []\\n\"
          src/pkg/__init__.py: \"\"
          src/pkg/a.py: \"from pkg import b\\n\"
          src/pkg/b.py: \"y = 1\\n\"
";

fn tooled(rules: &str, tools: &[&str]) -> Result<Option<common::Out>, Box<dyn std::error::Error>> {
    let Some(path) = common::path_with(tools) else {
        return Ok(None);
    };
    project(rules)?.run_on(&path, &["test"]).map(Some)
}

#[test]
fn trial_tree_rule_is_proven_on_files_cases_and_never_untested() -> Outcome {
    let out = test(TREE, &[])?;
    assert_eq!(out.stdout, "Tested 1 rule, 2 cases: 0 failed, 0 untested.\n", "{out:?}");
    assert_eq!(out.code, 0);
    Ok(())
}

#[test]
fn trial_tree_valid_files_case_that_is_caught_fails() -> Outcome {
    let broken = TREE.replace(
        "valid:\n      - files: {src/pkg/logic/models.py: \"x = 1\\n\"}",
        "valid:\n      - files: {src/pkg/logic/helper.py: \"x = 1\\n\"}",
    );
    let out = test(&broken, &[])?;
    assert_eq!(
        out.stdout,
        "t.logic: valid case 1: expected no finding, found 1 (the first at 1:1)\n\nTested 1 rule, 2 cases: 1 failed, 0 untested.\n",
        "{out:?}"
    );
    assert_eq!(out.code, 1);
    Ok(())
}

#[test]
fn trial_tree_rule_refuses_a_code_case_which_proves_no_directory() -> Outcome {
    let coded = TREE.replace("- files: {src/pkg/logic/models.py: \"x = 1\\n\"}", "- \"x = 1\\n\"");
    let out = test(&coded, &[])?;
    assert_eq!(out.code, 2, "{out:?}");
    assert!(out.stderr.contains("t.logic") && out.stderr.contains("tree"), "{out:?}");
    Ok(())
}

#[test]
fn trial_ty_rule_is_proven_on_files_cases_in_a_project_with_no_environment() -> Outcome {
    let Some(out) = tooled(TY, &["ty"])? else {
        return common::skip("ty");
    };
    assert_eq!(out.stdout, "Tested 1 rule, 2 cases: 0 failed, 0 untested.\n", "{out:?}");
    assert_eq!(out.code, 0);
    Ok(())
}

#[test]
fn trial_ty_invalid_case_that_finds_nothing_fails() -> Outcome {
    let broken = TY.replace("x: int = 'a'", "x: int = 2");
    let Some(out) = tooled(&broken, &["ty"])? else {
        return common::skip("ty");
    };
    assert_eq!(
        out.stdout,
        "t.ty: invalid case 1: expected a finding, found none\n\nTested 1 rule, 2 cases: 1 failed, 0 untested.\n",
        "{out:?}"
    );
    assert_eq!(out.code, 1);
    Ok(())
}

#[test]
fn trial_tach_rule_is_proven_on_files_cases_carrying_their_own_tach_toml() -> Outcome {
    let Some(out) = tooled(TACH, &["tach"])? else {
        return common::skip("tach");
    };
    assert_eq!(out.stdout, "Tested 1 rule, 2 cases: 0 failed, 0 untested.\n", "{out:?}");
    assert_eq!(out.code, 0);
    Ok(())
}

#[test]
fn trial_tach_valid_case_that_is_caught_fails() -> Outcome {
    let broken = TACH.replacen("depends_on = [\\\"pkg.b\\\"]", "depends_on = []", 1);
    let Some(out) = tooled(&broken, &["tach"])? else {
        return common::skip("tach");
    };
    assert!(
        out.stdout
            .starts_with("t.tach: valid case 1: expected no finding, found 1"),
        "{out:?}"
    );
    assert_eq!(out.code, 1);
    Ok(())
}

#[test]
fn trial_a_tool_missing_while_a_rule_needs_it_is_a_fault_not_a_skip() -> Outcome {
    let project = project(TY)?;
    let empty = project.path().join("nothing");
    std::fs::create_dir_all(&empty)?;
    let out = project.run_on(&common::only(&[&empty])?, &["test"])?;
    assert_eq!(out.code, 2, "{out:?}");
    assert!(out.stderr.contains("ty") && out.stderr.contains("t.ty"), "{out:?}");
    Ok(())
}

fn required(rules: &str) -> Result<Project, Box<dyn std::error::Error>> {
    let project = project(rules)?;
    project.file(
        "cat/catalogue.toml",
        &format!("{}require-cases = true\n", common::MANIFEST),
    )?;
    Ok(project)
}

#[test]
fn trial_require_cases_passes_a_catalogue_that_proves_every_rule() -> Outcome {
    let out = required(&format!("{GOOD}{SWAP}"))?.run(&["test"])?;
    assert_eq!(
        out.stdout, "Tested 2 rules, 5 cases: 0 failed, 0 untested.\n",
        "{out:?}"
    );
    assert_eq!(out.code, 0);
    Ok(())
}

#[test]
fn trial_require_cases_refuses_a_rule_with_no_valid_case_in_test_and_in_check() -> Outcome {
    let rules = GOOD.replace("valid: [\"x = a if b else c\\n\"]\n", "");
    let project = required(&rules)?;
    for command in ["test", "check"] {
        let out = project.run(&[command])?;
        assert_eq!(out.code, 2, "{command}: {out:?}");
        assert!(
            out.stderr.contains("t.elif") && out.stderr.contains("valid"),
            "{command}: {out:?}"
        );
    }
    Ok(())
}

#[test]
fn trial_require_cases_refuses_a_rule_with_no_invalid_case() -> Outcome {
    let rules = GOOD.replace("    invalid: [\"if a:\\n    pass\\nelif b:\\n    pass\\n\"]\n", "");
    let out = required(&rules)?.run(&["test"])?;
    assert_eq!(out.code, 2, "{out:?}");
    assert!(
        out.stderr.contains("t.elif") && out.stderr.contains("invalid"),
        "{out:?}"
    );
    Ok(())
}

#[test]
fn trial_require_cases_refuses_a_fixing_rule_with_no_fixed_case_and_not_a_fixless_one() -> Outcome {
    let rules = SWAP.replace("    fixed: [{code: \"old(1)\\n\", expect: \"new(1)\\n\"}]\n", "");
    let out = required(&rules)?.run(&["test"])?;
    assert_eq!(out.code, 2, "{out:?}");
    assert!(out.stderr.contains("t.swap") && out.stderr.contains("fixed"), "{out:?}");
    let fixless = required(GOOD)?.run(&["test"])?;
    assert_eq!(fixless.code, 0, "{fixless:?}");
    Ok(())
}

#[test]
fn trial_require_cases_names_every_unproven_rule_at_once() -> Outcome {
    let bare = "- id: t.one\n  message: m\n  check: {engine: pattern, rule: {kind: lambda}}\n  fix: {safety: none, reason: x}\n- id: t.two\n  message: m\n  check: {engine: pattern, rule: {kind: elif_clause}}\n  fix: {safety: none, reason: x}\n";
    let out = required(&format!("{GOOD}{bare}"))?.run(&["test"])?;
    assert_eq!(out.code, 2, "{out:?}");
    assert!(out.stderr.contains("t.one") && out.stderr.contains("t.two"), "{out:?}");
    assert!(!out.stderr.contains("t.elif"), "{out:?}");
    Ok(())
}

#[test]
fn trial_without_require_cases_a_bare_rule_is_still_a_failed_trial_not_a_refusal() -> Outcome {
    let bare = "- id: t.one\n  message: m\n  check: {engine: pattern, rule: {kind: lambda}}\n  fix: {safety: none, reason: x}\n";
    let out = test(bare, &[])?;
    assert_eq!(out.code, 1, "{out:?}");
    assert!(out.stdout.contains("t.one: invalid: no case"), "{out:?}");
    Ok(())
}

#[test]
fn trial_select_and_ignore_narrow_the_rules() -> Outcome {
    let broken = GOOD.replace(
        "invalid: [\"if a:\\n    pass\\nelif b:\\n    pass\\n\"]",
        "invalid: [\"x = 1\\n\"]",
    );
    let rules = format!("{broken}{SWAP}");
    let all = test(&rules, &[])?;
    assert_eq!(all.code, 1);
    let only = test(&rules, &["--select", "t.swap"])?;
    assert_eq!(only.stdout, "Tested 1 rule, 3 cases: 0 failed, 0 untested.\n");
    assert_eq!(only.code, 0);
    let ignored = test(&rules, &["--ignore", "t.elif"])?;
    assert_eq!(ignored.stdout, only.stdout);
    let none = test(&rules, &["--select", "nope.*"])?;
    assert_eq!(none.stdout, "Tested 0 rules, 0 cases: 0 failed, 0 untested.\n");
    assert_eq!(none.code, 0);
    Ok(())
}

#[test]
fn trial_needs_no_source_file_and_writes_nothing() -> Outcome {
    let project = project(SWAP)?;
    project.file("src/a.py", "old(1)\n")?;
    let out = project.run(&["test"])?;
    assert_eq!(out.code, 0);
    assert_eq!(std::fs::read(project.path().join("src/a.py"))?, b"old(1)\n");
    Ok(())
}

#[test]
fn trial_json_gives_the_same_facts_as_a_structure() -> Outcome {
    let rules = GOOD.replace(
        "invalid: [\"if a:\\n    pass\\nelif b:\\n    pass\\n\"]",
        "invalid: [\"x = 1\\n\"]",
    );
    let out = test(&rules, &["--output-format", "json"])?;
    assert_eq!(out.code, 1);
    let report: Value = serde_json::from_str(&out.stdout)?;
    assert_eq!(report["rules"], 1);
    assert_eq!(report["cases"], 2);
    assert_eq!(report["failed"], 1);
    assert_eq!(report["untested"], json!([]));
    assert_eq!(
        report["trials"],
        json!([
            {"rule": "t.elif", "kind": "valid", "index": 1, "pass": true},
            {"rule": "t.elif", "kind": "invalid", "index": 1, "pass": false, "detail": "expected a finding, found none"}
        ])
    );
    Ok(())
}

#[test]
fn trial_a_rule_that_cannot_compile_exits_2_naming_the_rule() -> Outcome {
    let rules = GOOD.replace("{kind: elif_clause}", "{pattern: \"def (\"}");
    let out = test(&rules, &[])?;
    assert_eq!(out.code, 2, "{out:?}");
    assert_eq!(out.stdout, "");
    assert!(out.stderr.starts_with("rule `t.elif`: "), "{}", out.stderr);
    Ok(())
}

#[test]
fn trial_without_a_project_exits_2() -> Outcome {
    let empty = Project::new()?;
    let out = empty.run(&["test"])?;
    assert_eq!(out.code, 2);
    assert_eq!(out.stdout, "");
    assert!(!out.stderr.is_empty());
    Ok(())
}
