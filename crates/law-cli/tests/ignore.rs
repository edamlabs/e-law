mod common;

use common::{Out, Outcome, Project, RUFF, passed, path_with, skip};

type Fault = Box<dyn std::error::Error>;

const PRAGMA: &str = "law.pragma silenced inline: register an exception instead";
const DEAD: &str = "law.pragma-dead the pragma silences nothing, its rule would not flag the line: remove it";
const EXCEPTIONS: &str = "ex.toml";
const NAMED: &str = "danger(1)  # law: ignore[t.danger]\n";

const TWO: &str = "- id: t.danger
  message: no danger
  scope: {include: [\"src/**/*.py\"]}
  check: {engine: pattern, rule: {pattern: \"danger($A)\"}}
  fix: {safety: none, reason: x}
- id: t.other
  message: no other
  scope: {include: [\"src/**/*.py\"]}
  check: {engine: pattern, rule: {pattern: \"other($A)\"}}
  fix: {safety: none, reason: x}
";

const PRINT: &str = "- id: t.print
  message: no print
  scope: {include: [\"src/**/*.py\"]}
  check: {engine: ruff, code: T201}
  fix: {safety: safe}
";

fn licence(rule: &str, path: &str) -> String {
    format!(
        "[[exception]]\nrule = \"{rule}\"\npath = \"{path}\"\nreach = \"pragma\"\nreason = \"r\"\napproved = \"d\"\n\n"
    )
}

fn licensed(project: &Project, roots: &str, rules: &[&str], path: &str) -> Result<(), Fault> {
    project.config(&format!(
        "roots = {roots}\ncatalogues = [\"cat/\"]\nexceptions = \"{EXCEPTIONS}\"\n"
    ))?;
    project.file(
        EXCEPTIONS,
        &rules.iter().map(|rule| licence(rule, path)).collect::<String>(),
    )?;
    Ok(())
}

fn one(rules: &str, code: &str) -> Result<Project, Fault> {
    let project = Project::with_rules("[\"src\"]", rules)?;
    project.file("src/a.py", code)?;
    Ok(project)
}

fn refused(rules: &str, code: &str) -> Result<Out, Fault> {
    one(rules, code)?.check(&[])
}

fn silenced(rules: &str, code: &str, rule: &str) -> Result<Out, Fault> {
    let project = one(rules, code)?;
    licensed(&project, "[\"src\"]", &[rule], "src/a.py")?;
    project.check(&[])
}

/// An engine's rule: refused as a finding plus the unlicensed pragma, then silenced and quiet once licensed.
fn judged(project: &Project, roots: &str, rule: &str, path: &str) -> Outcome {
    let before = project.check(&[])?;
    assert!(
        before
            .stdout
            .contains(&format!("{PRAGMA}: {rule} has no registered exception\n")),
        "{}",
        before.stdout
    );
    assert!(before.stdout.contains(&format!(": {rule} ")), "{}", before.stdout);
    assert_eq!(before.code, 1);
    licensed(project, roots, &[rule], path)?;
    let after = project.check(&[])?;
    assert!(passed(&after), "{after:?}");
    Ok(())
}

#[test]
fn ignore_pattern_trailing_comment_silences_its_line_and_no_other() -> Outcome {
    let out = silenced(TWO, "danger(1)  # law: ignore[t.danger]\ndanger(2)\n", "t.danger")?;
    assert_eq!(
        out.stdout,
        "src/a.py:2:1: t.danger no danger\n\nFound 1 finding (1 error, 0 warnings).\n"
    );
    assert_eq!(out.code, 1);
    Ok(())
}

#[test]
fn ignore_pattern_comment_alone_on_a_line_silences_the_next_line() -> Outcome {
    let out = silenced(
        TWO,
        "x = 1\n# law: ignore[t.danger]\ndanger(1)\ndanger(2)\n",
        "t.danger",
    )?;
    assert_eq!(
        out.stdout,
        "src/a.py:4:1: t.danger no danger\n\nFound 1 finding (1 error, 0 warnings).\n"
    );
    Ok(())
}

#[test]
fn ignore_pattern_comment_after_a_multiline_statement_silences_its_first_line() -> Outcome {
    let out = silenced(TWO, "danger(\n    1,\n)  # law: ignore[t.danger]\n", "t.danger")?;
    assert!(passed(&out), "{out:?}");
    Ok(())
}

#[test]
fn ignore_pattern_unlicensed_silences_nothing() -> Outcome {
    let project = one(TWO, NAMED)?;
    judged(&project, "[\"src\"]", "t.danger", "src/a.py")
}

#[test]
fn ignore_two_ids_each_judged_alone_and_each_silences_its_own_rule() -> Outcome {
    let code = "danger(other(1))  # law: ignore[t.danger, t.other]\n";
    let project = one(TWO, code)?;
    licensed(&project, "[\"src\"]", &["t.danger"], "src/a.py")?;
    let half = project.check(&[])?;
    assert_eq!(
        half.stdout,
        format!(
            "src/a.py:1:8: t.other no other\nsrc/a.py:1:19: {PRAGMA}: t.other has no registered exception\n\nFound 2 findings (2 errors, 0 warnings).\n"
        )
    );
    licensed(&project, "[\"src\"]", &["t.danger", "t.other"], "src/a.py")?;
    assert!(passed(&project.check(&[])?));
    Ok(())
}

#[test]
fn ignore_names_a_rule_other_than_the_one_that_fires_silences_nothing() -> Outcome {
    let out = silenced(TWO, "danger(1)  # law: ignore[t.other]\n", "t.other")?;
    assert_eq!(
        out.stdout,
        format!(
            "src/a.py:1:1: t.danger no danger\nsrc/a.py:1:12: {DEAD}: t.other flags nothing at line 1\n\nFound 2 findings (2 errors, 0 warnings).\n"
        )
    );
    Ok(())
}

#[test]
fn ignore_bare_is_refused_and_silences_nothing() -> Outcome {
    for pragma in [
        "law: ignore",
        "law: ignore[]",
        "law: ignore[ ,  ]",
        "law: ignore t.danger",
    ] {
        let out = refused(TWO, &format!("danger(1)  # {pragma}\n"))?;
        assert_eq!(
            out.stdout,
            format!(
                "src/a.py:1:1: t.danger no danger\nsrc/a.py:1:12: {PRAGMA}: names no rule\n\nFound 2 findings (2 errors, 0 warnings).\n"
            ),
            "{pragma}"
        );
    }
    Ok(())
}

#[test]
fn ignore_unknown_id_is_a_fault_and_silences_nothing() -> Outcome {
    let out = silenced(TWO, "danger(1)  # law: ignore[t.nope, t.danger]\n", "t.danger")?;
    assert_eq!(
        out.stdout,
        format!("src/a.py:1:12: {PRAGMA}: t.nope is not a rule\n\nFound 1 finding (1 error, 0 warnings).\n")
    );
    Ok(())
}

#[test]
fn ignore_reserved_rule_cannot_be_silenced() -> Outcome {
    let out = refused(TWO, "x = 1  # law: ignore[law.pragma]\n")?;
    assert_eq!(
        out.stdout,
        format!(
            "src/a.py:1:8: {PRAGMA}: law.pragma is not silenced by a law pragma\n\nFound 1 finding (1 error, 0 warnings).\n"
        )
    );
    Ok(())
}

#[test]
fn ignore_external_rule_keeps_its_tools_syntax() -> Outcome {
    let Some(path) = path_with(&[RUFF]) else {
        return skip(RUFF);
    };
    let project = one(&format!("{PRINT}{TWO}"), "print(1)  # law: ignore[t.print]\n")?;
    let out = project.check_on(&path, &[])?;
    assert_eq!(
        out.stdout,
        format!(
            "src/a.py:1:1: t.print no print\nsrc/a.py:1:11: {PRAGMA}: t.print is not silenced by a law pragma\n\nFound 2 findings (2 errors, 0 warnings).\n"
        )
    );
    Ok(())
}

#[test]
fn ignore_prose_is_not_a_pragma() -> Outcome {
    let out = refused(
        TWO,
        "danger(1)  # see law: ignore[t.danger]\ndanger(2)  # law: ignored[t.danger]\n",
    )?;
    assert_eq!(
        out.stdout,
        "src/a.py:1:1: t.danger no danger\nsrc/a.py:2:1: t.danger no danger\n\nFound 2 findings (2 errors, 0 warnings).\n"
    );
    Ok(())
}

#[test]
fn ignore_trailing_prose_after_the_list_is_allowed() -> Outcome {
    let out = silenced(
        TWO,
        "danger(1)  # law: ignore[t.danger] the vendor wants it\n",
        "t.danger",
    )?;
    assert!(passed(&out), "{out:?}");
    Ok(())
}

#[test]
fn ignore_crlf_lines_silence_and_are_read() -> Outcome {
    let out = silenced(
        TWO,
        "danger(1)  # law: ignore[t.danger]\r\n# law: ignore[t.danger]\r\ndanger(2)\r\ndanger(3)\r\n",
        "t.danger",
    )?;
    assert_eq!(
        out.stdout,
        "src/a.py:4:1: t.danger no danger\n\nFound 1 finding (1 error, 0 warnings).\n"
    );
    Ok(())
}

#[test]
fn ignore_unused_licence_is_reported_when_no_pragma_names_the_rule() -> Outcome {
    let out = silenced(TWO, "x = 1\n", "t.danger")?;
    assert!(out.stdout.contains("law.exception-unused"), "{}", out.stdout);
    assert_eq!(out.code, 1);
    Ok(())
}

#[test]
fn ignore_licence_of_one_path_does_not_cover_another() -> Outcome {
    let project = one(TWO, NAMED)?;
    project.file("src/b.py", NAMED)?;
    licensed(&project, "[\"src\"]", &["t.danger"], "src/a.py")?;
    let out = project.check(&[])?;
    assert_eq!(
        out.stdout,
        format!(
            "src/b.py:1:1: t.danger no danger\nsrc/b.py:1:12: {PRAGMA}: t.danger has no registered exception\n\nFound 2 findings (2 errors, 0 warnings).\n"
        )
    );
    Ok(())
}

///// the former form /////

const FORMER: &str = "danger(1)  # ast-grep-ignore: t.danger\n";

#[test]
fn ignore_former_form_unlicensed_silences_nothing() -> Outcome {
    let project = one(TWO, FORMER)?;
    let out = project.check(&[])?;
    assert_eq!(
        out.stdout,
        format!(
            "src/a.py:1:1: t.danger no danger\nsrc/a.py:1:12: {PRAGMA}: ast-grep-ignore is now law: ignore[t.danger]\nsrc/a.py:1:12: {PRAGMA}: t.danger has no registered exception\n\nFound 3 findings (3 errors, 0 warnings).\n"
        )
    );
    Ok(())
}

#[test]
fn ignore_former_form_licensed_silences_and_is_respelled_by_fix_byte_exact() -> Outcome {
    let code = "danger(1)  # ast-grep-ignore: t.danger  because\r\nother(1)  # ast-grep-ignore: t.other\r\n";
    let project = one(TWO, code)?;
    licensed(&project, "[\"src\"]", &["t.danger", "t.other"], "src/a.py")?;
    let before = project.check(&[])?;
    assert_eq!(
        before.stdout,
        format!(
            "src/a.py:1:12: {PRAGMA}: ast-grep-ignore is now law: ignore[t.danger]\nsrc/a.py:2:11: {PRAGMA}: ast-grep-ignore is now law: ignore[t.other]\n\nFound 2 findings (2 errors, 0 warnings).\n"
        )
    );
    let fixed = project.check(&["--fix"])?;
    assert_eq!(fixed.stdout, "Fixed 2 findings.\nAll checks passed.\n");
    assert_eq!(
        std::fs::read_to_string(project.path().join("src/a.py"))?,
        "danger(1)  # law: ignore[t.danger]  because\r\nother(1)  # law: ignore[t.other]\r\n"
    );
    Ok(())
}

#[test]
fn ignore_former_form_silences_every_native_engine_through_the_same_path() -> Outcome {
    let rule = "- id: t.members\n  message: genealogy\n  scope: {include: [\"src/**/*.py\"]}\n  check: {engine: members, lineage: {common: [common]}}\n  fix: {safety: none, reason: x}\n";
    let project = one(
        rule,
        "class A:\n    def _helper(self): ...  # ast-grep-ignore: t.members\n",
    )?;
    licensed(&project, "[\"src\"]", &["t.members"], "src/a.py")?;
    let out = project.check(&[])?;
    assert_eq!(
        out.stdout,
        format!(
            "src/a.py:2:29: {PRAGMA}: ast-grep-ignore is now law: ignore[t.members]\n\nFound 1 finding (1 error, 0 warnings).\n"
        )
    );
    Ok(())
}

#[test]
fn ignore_former_id_in_the_former_form_converges_over_the_fix_passes() -> Outcome {
    let rules = "- id: t.danger\n  message: no danger\n  formerly: [danger-old]\n  scope: {include: [\"src/**/*.py\"]}\n  check: {engine: pattern, rule: {pattern: \"danger($A)\"}}\n  fix: {safety: none, reason: x}\n";
    let project = one(rules, "danger(1)  # ast-grep-ignore: danger-old\n")?;
    licensed(&project, "[\"src\"]", &["t.danger"], "src/a.py")?;
    let out = project.check(&["--fix"])?;
    assert_eq!(out.stdout, "Fixed 2 findings.\nAll checks passed.\n");
    assert_eq!(
        std::fs::read_to_string(project.path().join("src/a.py"))?,
        "danger(1)  # law: ignore[t.danger]\n"
    );
    Ok(())
}

///// the engines /////

#[test]
fn ignore_members_at_the_def_line() -> Outcome {
    let rule = "- id: t.members\n  message: genealogy\n  scope: {include: [\"src/**/*.py\"]}\n  check: {engine: members, order: privates-first}\n  fix: {safety: none, reason: x}\n";
    let code = "class A:\n    def run(self): ...\n    def _run_x(self):  # law: ignore[t.members]\n        ...\n";
    judged(&one(rule, code)?, "[\"src\"]", "t.members", "src/a.py")
}

#[test]
fn ignore_members_the_probe_case_a_decorated_def_and_the_line_above() -> Outcome {
    let rule = "- id: t.members\n  message: genealogy\n  scope: {include: [\"src/**/*.py\"]}\n  check: {engine: members, lineage: {common: [common]}}\n  fix: {safety: none, reason: x}\n";
    let code = "class A:\n    @staticmethod\n    # law: ignore[t.members]\n    def _helper(): ...\n    def _other(self): ...\n";
    let out = silenced(rule, code, "t.members")?;
    assert_eq!(
        out.stdout,
        "src/a.py:5:9: t.members genealogy: _other serves no public of A\n\nFound 1 finding (1 error, 0 warnings).\n"
    );
    Ok(())
}

#[test]
fn ignore_profile_at_the_class_line() -> Outcome {
    let rule = "- id: t.p\n  message: m\n  scope: {}\n  check: {engine: profile, kinds: [unit], aspect: surname}\n  fix: {safety: none, reason: x}\n";
    let project = Project::with_rules("[\"app\"]", rule)?;
    project.file(
        "cat/profiles/p.yml",
        "- kind: unit\n  home: [\"app/pkg/u/*.py\"]\n  suffix: Unit\n",
    )?;
    project.file("app/pkg/u/m.py", "class Row:  # law: ignore[t.p]\n    ...\n")?;
    judged(&project, "[\"app\"]", "t.p", "app/pkg/u/m.py")
}

#[test]
fn ignore_shape_a_whole_file_finding_is_at_line_1() -> Outcome {
    let rule = "- id: t.shape\n  message: shape holds\n  scope: {include: [\"src/**/*.py\"]}\n  check: {engine: shape, classes: {count: 1}}\n  fix: {safety: none, reason: x}\n";
    let project = Project::with_rules("[\"src\"]", rule)?;
    project.file("src/a.py", "# law: ignore[t.shape]\nclass A: ...\nclass B: ...\n")?;
    judged(&project, "[\"src\"]", "t.shape", "src/a.py")
}

#[test]
fn ignore_shape_a_whole_file_pragma_on_any_later_line_does_not_reach_line_1() -> Outcome {
    let rule = "- id: t.shape\n  message: shape holds\n  scope: {include: [\"src/**/*.py\"]}\n  check: {engine: shape, classes: {count: 1}}\n  fix: {safety: none, reason: x}\n";
    let project = Project::with_rules("[\"src\"]", rule)?;
    project.file(
        "src/a.py",
        "x = 1\n# law: ignore[t.shape]\nclass A: ...\nclass B: ...\n",
    )?;
    licensed(&project, "[\"src\"]", &["t.shape"], "src/a.py")?;
    let out = project.check(&[])?;
    assert_eq!(
        out.stdout,
        format!(
            "src/a.py:1:1: t.shape shape holds: 2 classes, 1 allowed\nsrc/a.py:2:1: {DEAD}: t.shape flags nothing at line 3\n\nFound 2 findings (2 errors, 0 warnings).\n"
        )
    );
    Ok(())
}

#[test]
fn ignore_shape_a_trailing_pragma_on_line_1_also_reaches_the_whole_file() -> Outcome {
    let rule = "- id: t.shape\n  message: shape holds\n  scope: {include: [\"src/**/*.py\"]}\n  check: {engine: shape, classes: {count: 1}}\n  fix: {safety: none, reason: x}\n";
    let project = Project::with_rules("[\"src\"]", rule)?;
    project.file(
        "src/a.py",
        "import os  # law: ignore[t.shape]\nclass A: ...\nclass B: ...\n",
    )?;
    judged(&project, "[\"src\"]", "t.shape", "src/a.py")
}

#[test]
fn ignore_metric_at_line_1() -> Outcome {
    let rule = "- id: t.m\n  message: m\n  scope: {}\n  check: {engine: metric, kinds: [unit], measure: lines, over: size}\n  fix: {safety: none, reason: x}\n";
    let project = Project::with_rules("[\"app\"]", rule)?;
    project.file(
        "cat/profiles/p.yml",
        "- kind: unit\n  home: [\"app/pkg/u/*.py\"]\n  suffix: Unit\n  thresholds: {size: 1}\n",
    )?;
    project.file("app/pkg/u/m.py", "# law: ignore[t.m]\nx = 1\ny = 2\n")?;
    judged(&project, "[\"app\"]", "t.m", "app/pkg/u/m.py")
}

#[test]
fn ignore_parity_at_the_class_line() -> Outcome {
    let rule = "- id: t.parity\n  message: mirror\n  scope: {include: [\"src/*/*/state.py\"]}\n  check: {engine: parity, names: {class: \"{Dir}State\", of: attributes}, entries: {beside: true}, relation: equal}\n  fix: {safety: none, reason: x}\n";
    let project = Project::with_rules("[\"src\"]", rule)?;
    project.file(
        "src/pkg/engines/state.py",
        "class EnginesState:  # law: ignore[t.parity]\n    cache: int\n",
    )?;
    project.file("src/pkg/engines/cache.py", "")?;
    project.file("src/pkg/engines/queue.py", "")?;
    judged(&project, "[\"src\"]", "t.parity", "src/pkg/engines/state.py")
}

#[test]
fn ignore_graph_at_the_import_of_the_cycle() -> Outcome {
    let rule = "- id: t.cycle\n  message: cycle\n  check: {engine: graph, aspect: cycle, typing: false}\n  fix: {safety: none, reason: x}\n";
    let project = Project::with_rules("[\"src\"]", rule)?;
    project.file("src/pkg/a.py", "x = 1\nimport pkg.b  # law: ignore[t.cycle]\n")?;
    project.file("src/pkg/b.py", "from pkg import a\n")?;
    judged(&project, "[\"src\"]", "t.cycle", "src/pkg/a.py")
}

#[test]
fn ignore_tree_a_directory_finding_has_no_line_to_carry_a_pragma() -> Outcome {
    let rule = "- id: t.logic\n  message: logic holds\n  check: {engine: tree, dirs: [\"src/*/logic\"], allow: [\"README.md\"]}\n  fix: {safety: none, reason: x}\n";
    let project = Project::with_rules("[\"src\"]", rule)?;
    project.file("src/pkg/logic/README.md", "")?;
    project.file("src/pkg/logic/x.py", "# law: ignore[t.logic]\n")?;
    licensed(&project, "[\"src\"]", &["t.logic"], "src/pkg/logic/x.py")?;
    let out = project.check(&[])?;
    assert_eq!(
        out.stdout,
        format!(
            "src/pkg/logic:1:1: t.logic logic holds: x.py is not allowed\nsrc/pkg/logic/x.py:1:1: {DEAD}: t.logic flags nothing at line 2\n\nFound 2 findings (2 errors, 0 warnings).\n"
        )
    );
    Ok(())
}

#[test]
fn ignore_former_form_is_not_respelled_by_a_fix_when_the_pragma_rule_is_not_selected() -> Outcome {
    let code = "danger(1)  # ast-grep-ignore: t.danger\n";
    for args in [
        vec!["--fix", "--select", "t.danger"],
        vec!["--fix", "--ignore", "law.pragma"],
    ] {
        let project = one(TWO, code)?;
        licensed(&project, "[\"src\"]", &["t.danger"], "src/a.py")?;
        project.check(&args)?;
        assert_eq!(
            std::fs::read_to_string(project.path().join("src/a.py"))?,
            code,
            "{args:?}"
        );
    }
    Ok(())
}
