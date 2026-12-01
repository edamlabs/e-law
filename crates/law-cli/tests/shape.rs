mod common;

use common::{Outcome, Project, found, passed};

const MODULE: &str = "src/pkg/driver/psqlpy.py";

fn project(spec: &str) -> Result<Project, Box<dyn std::error::Error>> {
    Project::with_rules(
        "[\"src\"]",
        &format!(
            "- id: t.shape\n  message: shape holds\n  scope: {{include: [\"src/**/*.py\"]}}\n  check: {{engine: shape, {spec}}}\n  fix: {{safety: none, reason: x}}\n"
        ),
    )
}

fn verdict(spec: &str, code: &str) -> Result<common::Out, Box<dyn std::error::Error>> {
    let project = project(spec)?;
    project.file(MODULE, code)?;
    project.check(&[])
}

fn at(line: u32, column: u32, detail: &str) -> String {
    found(
        &format!("{MODULE}:{line}:{column}"),
        "t.shape",
        &format!("shape holds: {detail}"),
        1,
        0,
    )
}

#[test]
fn shape_classes_count_fails_at_line_1() -> Outcome {
    let out = verdict("classes: {count: 1}", "class A: ...\nclass B: ...\n")?;
    assert_eq!(out.stdout, at(1, 1, "2 classes, 1 allowed"));
    assert_eq!(out.code, 1);
    Ok(())
}

#[test]
fn shape_classes_count_zero_found_fails_and_exact_passes() -> Outcome {
    let none = verdict("classes: {count: 1}", "x = 1\n")?;
    assert_eq!(none.stdout, at(1, 1, "0 classes, 1 allowed"));
    assert!(passed(&verdict("classes: {count: 1}", "class A: ...\n")?));
    Ok(())
}

#[test]
fn shape_classes_name_template_fills_dir_and_stem() -> Outcome {
    let spec = "classes: {name: \"{Stem}{Dir}\"}";
    assert!(passed(&verdict(spec, "class PsqlpyDriver: ...\n")?));
    let out = verdict(spec, "x = 1\n\nclass Other: ...\n")?;
    assert_eq!(out.stdout, at(3, 1, "class Other is not named PsqlpyDriver"));
    assert_eq!(out.code, 1);
    Ok(())
}

#[test]
fn shape_classes_name_decorated_class_is_judged_at_its_definition() -> Outcome {
    let out = verdict("classes: {name: \"{Stem}{Dir}\"}", "@frozen\nclass Other: ...\n")?;
    assert_eq!(out.stdout, at(2, 1, "class Other is not named PsqlpyDriver"));
    Ok(())
}

#[test]
fn shape_classes_bases_glob_matches_the_bare_name_of_one_base() -> Outcome {
    let spec = "classes: {bases: \"*Base\"}";
    assert!(passed(&verdict(
        spec,
        "class A(mod.DriverBase[T], metaclass=Meta): ...\n"
    )?));
    assert!(passed(&verdict(spec, "class A(Generic[T], DriverBase): ...\n")?));
    let out = verdict(spec, "class A(Other): ...\n")?;
    assert_eq!(out.stdout, at(1, 1, "class A has no base named *Base"));
    let bare = verdict(spec, "class B: ...\n")?;
    assert_eq!(bare.stdout, at(1, 1, "class B has no base named *Base"));
    Ok(())
}

#[test]
fn shape_functions_max_flags_each_beyond_the_allowed() -> Outcome {
    let out = verdict("functions: {max: 1}", "def a(): ...\ndef b(): ...\ndef c(): ...\n")?;
    assert_eq!(
        out.stdout,
        "src/pkg/driver/psqlpy.py:2:1: t.shape shape holds: function b beyond the 1 allowed\nsrc/pkg/driver/psqlpy.py:3:1: t.shape shape holds: function c beyond the 1 allowed\n\nFound 2 findings (2 errors, 0 warnings).\n"
    );
    assert!(passed(&verdict("functions: {max: 1}", "def a(): ...\n")?));
    Ok(())
}

#[test]
fn shape_functions_asynchronous_forbids_sync() -> Outcome {
    let spec = "functions: {asynchronous: true}";
    assert!(passed(&verdict(
        spec,
        "async def a(): ...\n@get('/')\nasync def b(): ...\n"
    )?));
    let out = verdict(spec, "async def a(): ...\ndef b(): ...\n")?;
    assert_eq!(out.stdout, at(2, 1, "function b is not async"));
    let decorated = verdict(spec, "@cache\ndef c(): ...\n")?;
    assert_eq!(decorated.stdout, at(2, 1, "function c is not async"));
    Ok(())
}

#[test]
fn shape_constants_max_flags_each_beyond_the_allowed() -> Outcome {
    let out = verdict("constants: {max: 1}", "A = 1\nB = 2\n")?;
    assert_eq!(out.stdout, at(2, 1, "constant beyond the 1 allowed"));
    assert!(passed(&verdict("constants: {max: 1}", "A = 1\n")?));
    Ok(())
}

#[test]
fn shape_constants_annotation_must_match_the_whole_text() -> Outcome {
    let spec = "constants: {annotation: \"Final(\\\\[.*\\\\])?\"}";
    assert!(passed(&verdict(spec, "A: Final = 1\nB: Final[int] = 2\n")?));
    let out = verdict(spec, "A: int = 1\nB = 2\n")?;
    assert_eq!(
        out.stdout,
        "src/pkg/driver/psqlpy.py:1:1: t.shape shape holds: annotation int is not Final(\\[.*\\])?\nsrc/pkg/driver/psqlpy.py:2:1: t.shape shape holds: annotation none is not Final(\\[.*\\])?\n\nFound 2 findings (2 errors, 0 warnings).\n"
    );
    Ok(())
}

#[test]
fn shape_constants_literals_false_forbids_a_string_in_the_value() -> Outcome {
    let spec = "constants: {literals: false}";
    assert!(passed(&verdict(spec, "A = 1\nB = b'raw'\nC = f'{A}'\nD = (1, 2)\n")?));
    let out = verdict(spec, "A = 'x'\nB = (1, \"y\")\n")?;
    assert_eq!(
        out.stdout,
        "src/pkg/driver/psqlpy.py:1:1: t.shape shape holds: a string literal in a constant\nsrc/pkg/driver/psqlpy.py:2:1: t.shape shape holds: a string literal in a constant\n\nFound 2 findings (2 errors, 0 warnings).\n"
    );
    Ok(())
}

#[test]
fn shape_constants_literals_allowed_by_default() -> Outcome {
    assert!(passed(&verdict("constants: {max: 3}", "A = 'x'\n")?));
    Ok(())
}

#[test]
fn shape_judges_only_the_top_level() -> Outcome {
    let code = "class A:\n    X = 1\n    def f(self): ...\n    class B: ...\n";
    assert!(passed(&verdict(
        "classes: {count: 1}, functions: {max: 0}, constants: {max: 0}",
        code
    )?));
    Ok(())
}

#[test]
fn shape_scope_fences_the_modules_judged() -> Outcome {
    let project = project("classes: {count: 0}")?;
    project.file("src/a.py", "")?;
    project.file("tests/a.py", "class A: ...\n")?;
    project.config("roots = [\"src\", \"tests\"]\ncatalogues = [\"cat/\"]\n")?;
    assert!(passed(&project.check(&[])?));
    Ok(())
}

#[test]
fn shape_order_and_sections_left_the_model_as_unknown_fields() -> Outcome {
    for (spec, field) in [
        ("order: privates-first", "order"),
        ("sections: \"#+ .+ #+\"", "sections"),
        ("classes: {count: 1}, order: privates-first", "order"),
    ] {
        let project = project(spec)?;
        project.file(MODULE, "class A: ...\n")?;
        let out = project.check(&[])?;
        assert_eq!(out.code, 2, "{spec}");
        assert_eq!(out.stdout, "", "{spec}");
        assert!(
            out.stderr.starts_with(&format!(
                "cat/rules/r.yml:4: unknown field `{field}`, expected one of classes, functions, constants"
            )),
            "{spec}: {}",
            out.stderr
        );
    }
    Ok(())
}

#[test]
fn shape_load_refuses_an_unknown_placeholder_and_an_empty_template() -> Outcome {
    for name in ["{Nope}Driver", ""] {
        let out = project(&format!("classes: {{name: \"{name}\"}}"))?.check(&[])?;
        assert_eq!((out.stdout.as_str(), out.code), ("", 2), "{name}: {out:?}");
        assert!(out.stderr.contains("bad-template"), "{name}: {}", out.stderr);
    }
    Ok(())
}

#[test]
fn shape_classes_name_template_keeps_its_glob_semantics() -> Outcome {
    let spec = "classes: {name: \"{Stem}*\"}";
    assert!(passed(&verdict(
        spec,
        "class PsqlpyDriver: ...\nclass PsqlpyOther: ...\n"
    )?));
    Ok(())
}

const SPLIT: &str = "body: {preamble: [__init__], split: {private: \"##### PRIVATE #####\", public: \"##### PUBLIC #####\", rule: \"#####\"}}";

fn fixed(
    spec: &str,
    safety: &str,
    code: &str,
    args: &[&str],
) -> Result<(common::Out, String), Box<dyn std::error::Error>> {
    let project = Project::with_rules(
        "[\"src\"]",
        &format!(
            "- id: t.shape\n  message: shape holds\n  scope: {{include: [\"src/**/*.py\"]}}\n  check: {{engine: shape, {spec}}}\n  fix: {{safety: {safety}}}\n"
        ),
    )?;
    let path = project.file(MODULE, code)?;
    let out = project.check(args)?;
    Ok((out, std::fs::read_to_string(path)?))
}

#[test]
fn shape_constants_top_finds_a_stray_reading_a_later_definition_and_leaves_it() -> Outcome {
    let code = "class A: ...\n\n\nX = lambda: f()\n\n\ndef f(): ...\n";
    let (out, after) = fixed("constants: {top: true}", "safe", code, &["--fix"])?;
    assert_eq!(out.stdout, at(4, 1, "X sits below A"));
    assert_eq!(after, code);
    Ok(())
}

#[test]
fn shape_constants_top_keeps_a_table_of_a_class_and_what_reads_it_and_hoists_the_rest() -> Outcome {
    let code = "class RiskWire:\n    @staticmethod\n    def key(value): ...\n\n\nRISKS = {1: RiskWire.key}\nFIELDS = {name: 1 for name in RISKS}\nLIMIT = 3\n";
    let (out, after) = fixed("constants: {top: true}", "safe", code, &["--fix"])?;
    assert_eq!(out.code, 0, "{out:?}");
    assert_eq!(
        after,
        "LIMIT = 3\n\n\nclass RiskWire:\n    @staticmethod\n    def key(value): ...\n\n\nRISKS = {1: RiskWire.key}\nFIELDS = {name: 1 for name in RISKS}\n"
    );
    Ok(())
}

#[test]
fn shape_constants_top_leaves_a_rebinding_a_class_reads_above() -> Outcome {
    let code = "X = 1\n\n\nclass A:\n    y = X\n\n\nX = 2\n";
    let (out, after) = fixed("constants: {top: true}", "safe", code, &["--fix"])?;
    assert_eq!(out.stdout, at(8, 1, "X sits below A"));
    assert_eq!(after, code);
    Ok(())
}

#[test]
fn shape_constants_top_fix_needs_an_ordering_shape_and_an_ordering_shape_a_fix() -> Outcome {
    for (spec, safety) in [
        ("constants: {top: true}", "none, reason: x"),
        ("classes: {count: 1}", "safe"),
    ] {
        let (out, _) = fixed(spec, safety, "class A: ...\n", &[])?;
        assert_eq!(out.code, 2, "{spec}: {out:?}");
        assert!(out.stderr.contains("fix"), "{spec}: {}", out.stderr);
    }
    Ok(())
}

#[test]
fn shape_body_split_lays_out_an_ordered_class_safely_and_reorders_only_unsafely() -> Outcome {
    let ordered = "class A:\n    def __init__(self): ...\n\n    def _run_x(self): ...\n\n    def run(self): ...\n";
    let (out, after) = fixed(SPLIT, "unsafe", ordered, &["--fix"])?;
    assert_eq!(out.code, 0, "{out:?}");
    assert_eq!(
        after,
        "class A:\n    def __init__(self): ...\n\n    ##### PRIVATE #####\n\n    def _run_x(self): ...\n\n    #####\n\n    ##### PUBLIC #####\n\n    def run(self): ...\n"
    );
    let reversed = "class A:\n    def run(self): ...\n\n    def _run_x(self): ...\n";
    let (out, after) = fixed(SPLIT, "unsafe", reversed, &["--fix"])?;
    assert_eq!(out.code, 1, "{out:?}");
    assert_eq!(after, reversed);
    let (out, after) = fixed(SPLIT, "unsafe", reversed, &["--fix", "--unsafe-fixes"])?;
    assert_eq!(out.code, 0, "{out:?}");
    assert_eq!(
        after,
        "class A:\n    ##### PRIVATE #####\n\n    def _run_x(self): ...\n\n    #####\n\n    ##### PUBLIC #####\n\n    def run(self): ...\n"
    );
    Ok(())
}

#[test]
fn shape_body_split_declines_a_fix_when_an_attribute_sits_among_the_methods() -> Outcome {
    let code = "class A:\n    def run(self): ...\n\n    size = 1\n\n    def _run_x(self): ...\n";
    let (out, after) = fixed(SPLIT, "unsafe", code, &["--fix", "--unsafe-fixes"])?;
    assert_eq!(
        out.stdout,
        at(
            1,
            7,
            "class A: _run_x is not under `##### PRIVATE #####`; run is not under `##### PUBLIC #####`"
        )
    );
    assert_eq!(after, code);
    Ok(())
}

#[test]
fn shape_body_split_carries_a_comment_after_a_body_with_the_method_below_it() -> Outcome {
    let code = "class A:\n    def run(self):\n        pass\n\n    ### why\n    @cache\n    def _run_x(self): ...\n";
    let (out, after) = fixed(SPLIT, "unsafe", code, &["--fix", "--unsafe-fixes"])?;
    assert_eq!(out.code, 0, "{out:?}");
    assert_eq!(
        after,
        "class A:\n    ##### PRIVATE #####\n\n    ### why\n    @cache\n    def _run_x(self): ...\n\n    #####\n\n    ##### PUBLIC #####\n\n    def run(self):\n        pass\n"
    );
    Ok(())
}

#[test]
fn shape_body_top_judges_nested_classes_and_hoists_within_each() -> Outcome {
    let code = "class A:\n    def run(self): ...\n\n    class B:\n        def run(self): ...\n\n        size = 1\n";
    let (out, after) = fixed("body: {top: true}", "safe", code, &["--fix"])?;
    assert_eq!(out.code, 0, "{out:?}");
    assert_eq!(
        after,
        "class A:\n    def run(self): ...\n\n    class B:\n        size = 1\n\n        def run(self): ...\n"
    );
    Ok(())
}
