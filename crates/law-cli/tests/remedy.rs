mod common;

use std::fs;

use common::{Outcome, Project, RUFF, path_with, skip};

type Fault = Box<dyn std::error::Error>;

const BOTH: [&str; 2] = ["--fix", "--unsafe-fixes"];
const INIT: &str = "- id: t.init
  message: no init
  check: {engine: tree, dirs: [\"src\", \"src/**\"], deny: [\"__init__.py\"], remedy: drop}
  fix: {safety: safe}
";
const SPLIT: &str = "- id: t.split
  message: one word
  check: {engine: tree, dirs: [\"src/*\"], only: [\"*.py\", \"*/\"], name: '[^_]+(\\.py)?', remedy: split}
  fix: {safety: unsafe}
";
const NEST: &str = "- id: t.nest
  message: not here
  check: {engine: tree, dirs: [\"src/*\"], deny: [\"adapters/\"], remedy: {nest: providers}}
  fix: {safety: unsafe}
";
const RELATIVE: &str = "- id: t.relative
  message: absolute
  check: {engine: ruff, code: TID252, remedy: absolute, settings: {lint.flake8-tidy-imports.ban-relative-imports: all}}
  fix: {safety: safe}
";

fn text(project: &Project, relative: &str) -> Result<String, Fault> {
    Ok(fs::read_to_string(project.path().join(relative))?)
}

fn world(rules: &str, files: &[(&str, &str)]) -> Result<Project, Fault> {
    let project = Project::with_rules("[\"src\"]", rules)?;
    for (path, body) in files {
        project.file(path, body)?;
    }
    Ok(project)
}

///// drop /////

#[test]
fn remedy_drop_deletes_an_empty_or_docstring_only_init_with_safe_fixes() -> Outcome {
    let project = world(
        INIT,
        &[
            ("src/pkg/__init__.py", ""),
            ("src/pkg/a/__init__.py", "\"\"\"The a package.\"\"\"\n"),
            ("src/pkg/b/__init__.py", "# only a note\n\n\"\"\"Doc.\"\"\"\n"),
            ("src/pkg/a/m.py", "x = 1\n"),
        ],
    )?;
    let out = project.check(&["--fix"])?;
    assert_eq!(out.code, 0, "{out:?}");
    for gone in ["src/pkg/__init__.py", "src/pkg/a/__init__.py", "src/pkg/b/__init__.py"] {
        assert!(!project.path().join(gone).exists(), "{gone}");
    }
    assert_eq!(text(&project, "src/pkg/a/m.py")?, "x = 1\n");
    Ok(())
}

#[test]
fn remedy_drop_leaves_an_init_that_holds_code_and_still_reports_it() -> Outcome {
    let bodies = [
        "from pkg.a import m\n",
        "__all__ = []\n",
        "\"\"\"Doc.\"\"\"\n\"\"\"Second.\"\"\"\n",
        "f\"\"\"Doc {x}\"\"\"\n",
        "x = 1  # not a docstring\n",
    ];
    for body in bodies {
        let project = world(INIT, &[("src/pkg/__init__.py", body)])?;
        let out = project.check(&BOTH)?;
        assert_eq!(out.code, 1, "{body:?}: {out:?}");
        assert!(out.stdout.contains("src/pkg/__init__.py:1:1: t.init"), "{out:?}");
        assert_eq!(text(&project, "src/pkg/__init__.py")?, body);
    }
    Ok(())
}

///// split /////

#[test]
fn remedy_split_waits_for_the_unsafe_allowance() -> Outcome {
    let project = world(
        SPLIT,
        &[
            ("src/pkg/my_models.py", "x = 1\n"),
            ("src/pkg/app.py", "from pkg.my_models import x\n"),
        ],
    )?;
    let out = project.check(&["--fix"])?;
    assert_eq!(out.code, 1, "{out:?}");
    assert_eq!(text(&project, "src/pkg/my_models.py")?, "x = 1\n");
    assert_eq!(text(&project, "src/pkg/app.py")?, "from pkg.my_models import x\n");
    Ok(())
}

#[test]
fn remedy_split_makes_a_folder_of_every_word_and_rewrites_every_importer() -> Outcome {
    let project = world(
        SPLIT,
        &[
            ("src/pkg/doc_loader_cache.py", "x = 1\n"),
            (
                "src/pkg/app.py",
                "import pkg.doc_loader_cache as c\nfrom pkg import doc_loader_cache\n",
            ),
        ],
    )?;
    let out = project.check(&BOTH)?;
    assert_eq!(out.code, 0, "{out:?}");
    assert_eq!(text(&project, "src/pkg/doc/loader/cache.py")?, "x = 1\n");
    assert_eq!(
        text(&project, "src/pkg/app.py")?,
        "import pkg.doc.loader.cache as c\nfrom pkg.doc.loader import cache as doc_loader_cache\n"
    );
    assert!(!project.path().join("src/pkg/doc_loader_cache.py").exists());
    Ok(())
}

#[test]
fn remedy_split_refuses_a_module_that_would_hide_the_folder() -> Outcome {
    let project = world(
        SPLIT,
        &[("src/pkg/my_models.py", "x = 1\n"), ("src/pkg/my.py", "y = 1\n")],
    )?;
    let out = project.check(&BOTH)?;
    assert_eq!(out.code, 2, "{out:?}");
    assert!(out.stderr.contains("hides the folder"), "{out:?}");
    assert_eq!(text(&project, "src/pkg/my_models.py")?, "x = 1\n");
    assert!(!project.path().join("src/pkg/my").exists());
    Ok(())
}

#[test]
fn remedy_split_leaves_a_name_it_cannot_split_and_a_package() -> Outcome {
    let project = world(
        SPLIT,
        &[
            ("src/pkg/_private.py", "x = 1\n"),
            ("src/pkg/a__b.py", "x = 1\n"),
            ("src/pkg/my_pkg/m.py", "x = 1\n"),
        ],
    )?;
    let out = project.check(&BOTH)?;
    assert_eq!(out.code, 1, "{out:?}");
    for kept in ["src/pkg/_private.py", "src/pkg/a__b.py", "src/pkg/my_pkg/m.py"] {
        assert!(project.path().join(kept).exists(), "{kept}");
    }
    Ok(())
}

#[test]
fn remedy_split_onto_a_file_that_exists_writes_nothing() -> Outcome {
    let project = world(
        SPLIT,
        &[
            ("src/pkg/my_models.py", "x = 1\n"),
            ("src/pkg/my/models.py", "y = 1\n"),
            ("src/pkg/app.py", "from pkg.my_models import x\n"),
        ],
    )?;
    let out = project.check(&BOTH)?;
    assert_eq!(out.code, 2, "{out:?}");
    assert_eq!(text(&project, "src/pkg/my_models.py")?, "x = 1\n");
    assert_eq!(text(&project, "src/pkg/my/models.py")?, "y = 1\n");
    assert_eq!(text(&project, "src/pkg/app.py")?, "from pkg.my_models import x\n");
    Ok(())
}

///// nest /////

#[test]
fn remedy_nest_moves_the_whole_folder_and_rewrites_its_importers() -> Outcome {
    let project = world(
        NEST,
        &[
            ("src/pkg/adapters/agui.py", "x = 1\n"),
            ("src/pkg/adapters/store/redis.py", "from pkg.adapters.agui import x\n"),
            ("src/pkg/app.py", "from pkg.adapters.store import redis\n"),
        ],
    )?;
    let out = project.check(&BOTH)?;
    assert_eq!(out.code, 0, "{out:?}");
    assert_eq!(text(&project, "src/pkg/providers/adapters/agui.py")?, "x = 1\n");
    assert_eq!(
        text(&project, "src/pkg/providers/adapters/store/redis.py")?,
        "from pkg.providers.adapters.agui import x\n"
    );
    assert_eq!(
        text(&project, "src/pkg/app.py")?,
        "from pkg.providers.adapters.store import redis\n"
    );
    assert!(!project.path().join("src/pkg/adapters/agui.py").exists());
    Ok(())
}

#[test]
fn remedy_nest_takes_the_mirrored_tests_of_every_tier_and_the_tach_paths() -> Outcome {
    let tach = "[[modules]]\npath = \"pkg.adapters\"\ndepends_on = []\n\n[[modules]]\npath = \"pkg.adapters.agui\"\ndepends_on = [{ path = \"pkg.adapters\" }]\n\n[[modules]]\npath = \"pkg.adapters_x\"\ndepends_on = []\n";
    let project = world(
        NEST,
        &[
            ("src/pkg/adapters/agui.py", "x = 1\n"),
            ("src/pkg/adapters/store/redis.py", "y = 1\n"),
            (
                "tests/unit/pkg/adapters/test_agui.py",
                "from pkg.adapters.agui import x\n",
            ),
            ("tests/integration/pkg/adapters/test_agui.py", "t = 1\n"),
            ("tests/unit/pkg/adapters/store/test_redis.py", "t = 2\n"),
            ("tests/unit/pkg/other/test_agui.py", "t = 3\n"),
            ("tach.toml", tach),
        ],
    )?;
    let out = project.check(&BOTH)?;
    assert_eq!(out.code, 0, "{out:?}");
    assert_eq!(
        text(&project, "tests/unit/pkg/providers/adapters/test_agui.py")?,
        "from pkg.providers.adapters.agui import x\n"
    );
    assert_eq!(
        text(&project, "tests/integration/pkg/providers/adapters/test_agui.py")?,
        "t = 1\n"
    );
    assert_eq!(
        text(&project, "tests/unit/pkg/providers/adapters/store/test_redis.py")?,
        "t = 2\n"
    );
    assert!(project.path().join("tests/unit/pkg/other/test_agui.py").exists());
    assert!(!project.path().join("tests/unit/pkg/adapters/test_agui.py").exists());
    assert_eq!(
        text(&project, "tach.toml")?,
        "[[modules]]\npath = \"pkg.providers.adapters\"\ndepends_on = []\n\n[[modules]]\npath = \"pkg.providers.adapters.agui\"\ndepends_on = [{ path = \"pkg.providers.adapters\" }]\n\n[[modules]]\npath = \"pkg.adapters_x\"\ndepends_on = []\n"
    );
    Ok(())
}

#[test]
fn remedy_nest_onto_a_module_that_exists_writes_nothing() -> Outcome {
    let project = world(
        NEST,
        &[
            ("src/pkg/adapters/agui.py", "x = 1\n"),
            ("src/pkg/adapters/other.py", "z = 1\n"),
            ("src/pkg/providers/adapters/other.py", "y = 1\n"),
        ],
    )?;
    let out = project.check(&BOTH)?;
    assert_eq!(out.code, 2, "{out:?}");
    assert_eq!(text(&project, "src/pkg/adapters/agui.py")?, "x = 1\n");
    assert_eq!(text(&project, "src/pkg/adapters/other.py")?, "z = 1\n");
    assert_eq!(text(&project, "src/pkg/providers/adapters/other.py")?, "y = 1\n");
    Ok(())
}

#[test]
fn remedy_nest_that_would_rewrite_one_statement_twice_is_refused_whole() -> Outcome {
    let project = world(
        NEST,
        &[
            ("src/pkg/adapters/a.py", "x = 1\n"),
            ("src/pkg/adapters/b.py", "y = 1\n"),
            ("src/pkg/app.py", "from pkg.adapters import a, b\n"),
        ],
    )?;
    let out = project.check(&BOTH)?;
    assert_eq!(out.code, 2, "{out:?}");
    assert!(out.stderr.contains("rewrite one import twice"), "{out:?}");
    assert_eq!(text(&project, "src/pkg/app.py")?, "from pkg.adapters import a, b\n");
    assert!(project.path().join("src/pkg/adapters/a.py").exists());
    Ok(())
}

///// absolute /////

#[test]
fn remedy_absolute_writes_the_import_from_the_dotted_name_of_the_file() -> Outcome {
    let Some(path) = path_with(&[RUFF]) else {
        return skip(RUFF);
    };
    let project = world(
        RELATIVE,
        &[
            (
                "src/pkg/sub/mod.py",
                "from . import a\nfrom .b import c\nfrom ..up import d\n",
            ),
            ("src/pkg/sub/__init__.py", "from .b import c\n"),
        ],
    )?;
    let out = project.run_on(&path, &["check", "--fix"])?;
    assert_eq!(out.code, 0, "{out:?}");
    assert_eq!(
        text(&project, "src/pkg/sub/mod.py")?,
        "from pkg.sub import a\nfrom pkg.sub.b import c\nfrom pkg.up import d\n"
    );
    assert_eq!(text(&project, "src/pkg/sub/__init__.py")?, "from pkg.sub.b import c\n");
    Ok(())
}

#[test]
fn remedy_absolute_leaves_what_climbs_above_the_root_and_a_file_outside_it() -> Outcome {
    let Some(path) = path_with(&[RUFF]) else {
        return skip(RUFF);
    };
    let project = world(
        RELATIVE,
        &[
            ("src/top.py", "from . import a\nfrom .. import b\n"),
            ("scripts/run.py", "from . import a\n"),
        ],
    )?;
    let out = project.run_on(&path, &["check", "--fix", "--unsafe-fixes"])?;
    assert_eq!(out.code, 1, "{out:?}");
    assert_eq!(text(&project, "src/top.py")?, "from . import a\nfrom .. import b\n");
    assert_eq!(text(&project, "scripts/run.py")?, "from . import a\n");
    Ok(())
}

#[test]
fn remedy_absolute_resolves_against_the_nearest_source_root_that_holds_the_file() -> Outcome {
    let Some(path) = path_with(&[RUFF]) else {
        return skip(RUFF);
    };
    let project = Project::with_rules("[\".\"]", RELATIVE)?;
    project.file("shop/src/pkg/sub/mod.py", "from . import a\nfrom ..up import d\n")?;
    project.file("my-app/src/pkg/mod.py", "from . import a\n")?;
    let out = project.run_on(&path, &["check", "--fix"])?;
    assert_eq!(out.code, 0, "{out:?}");
    assert_eq!(
        text(&project, "shop/src/pkg/sub/mod.py")?,
        "from pkg.sub import a\nfrom pkg.up import d\n"
    );
    assert_eq!(text(&project, "my-app/src/pkg/mod.py")?, "from pkg import a\n");
    Ok(())
}

#[test]
fn remedy_absolute_offers_no_fix_where_the_name_would_not_be_an_identifier() -> Outcome {
    let Some(path) = path_with(&[RUFF]) else {
        return skip(RUFF);
    };
    let project = Project::with_rules("[\".\"]", RELATIVE)?;
    project.file("my-app/pkg/mod.py", "from . import a\n")?;
    project.file("2fast/mod.py", "from .b import c\n")?;
    project.file("lib/class/mod.py", "from . import a\n")?;
    let out = project.run_on(&path, &["check", "--fix", "--unsafe-fixes"])?;
    assert_eq!(out.code, 1, "{out:?}");
    assert_eq!(text(&project, "my-app/pkg/mod.py")?, "from . import a\n");
    assert_eq!(text(&project, "2fast/mod.py")?, "from .b import c\n");
    assert_eq!(text(&project, "lib/class/mod.py")?, "from . import a\n");
    Ok(())
}

///// the graph /////

#[test]
fn remedy_graph_is_drawn_only_when_a_finding_asks_for_a_move() -> Outcome {
    let quiet = world(SPLIT, &[("src/pkg/models.py", "x = 1\n")])?;
    let out = quiet.check(&["-v"])?;
    assert_eq!(out.code, 0, "{out:?}");
    assert!(!out.stderr.lines().any(|line| line.starts_with("graph:")), "{out:?}");
    let asking = world(
        SPLIT,
        &[
            ("src/pkg/my_models.py", "x = 1\n"),
            ("src/pkg/app.py", "import pkg.my_models\n"),
        ],
    )?;
    let out = asking.check(&["-v"])?;
    assert!(
        out.stderr.lines().any(|line| line.starts_with("graph: 2 modules")),
        "{out:?}"
    );
    let explicit = asking.check(&["-v", "src/pkg"])?;
    assert!(
        explicit.stderr.lines().any(|line| line.starts_with("graph: 2 modules")),
        "{explicit:?}"
    );
    Ok(())
}

///// the spec and the policy /////

#[test]
fn remedy_with_a_policy_of_none_is_refused_at_load_whatever_the_engine() -> Outcome {
    let rules = [
        "- id: t.r\n  message: m\n  check: {engine: tree, dirs: [\"src\"], deny: [\"x\"], remedy: drop}\n  fix: {safety: none, reason: x}\n",
        "- id: t.r\n  message: m\n  check: {engine: ruff, code: TID252, remedy: absolute}\n  fix: {safety: none, reason: x}\n",
        "- id: t.r\n  message: m\n  check: {engine: tree, dirs: [\"src\"], deny: [\"x\"]}\n  fix: {safety: safe}\n",
    ];
    for rule in rules {
        let project = Project::with_rules("[\"src\"]", rule)?;
        let out = project.check(&[])?;
        assert_eq!(out.code, 2, "{rule}: {out:?}");
        assert!(out.stderr.contains("rule `t.r`: a fix in the spec"), "{rule}: {out:?}");
    }
    Ok(())
}
