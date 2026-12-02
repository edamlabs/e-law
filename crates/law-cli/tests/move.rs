mod common;

use std::fs;
use std::os::unix::fs::PermissionsExt;

use common::{Out, Outcome, Project};

type Fault = Box<dyn std::error::Error>;

const MODULE: &str = "src/pkg/engines/cache_store.py";
const MOVED: &str = "src/pkg/engines/cache/store.py";
const BODY: &str = "class CacheEngine: ...\n\n\nclass Row: ...\n";
const RULE: &str = "- id: t.move
  message: over
  severity: warning
  check:
    engine: tree
    dirs: [\"src/*/engines\", \"src/*/stores\"]
    only: [\"*.py\"]
    name: '__\\w+__\\.py|[^_]+\\.py'
    remedy: split
  fix: {safety: unsafe}
  cases:
    valid:
      - files:
          src/pkg/engines/cache.py: \"class CacheEngine: ...\\n\"
    invalid:
      - files:
          src/pkg/engines/cache_store.py: \"class CacheEngine: ...\\n\"
    fixed:
      - files: {src/pkg/engines/cache_store.py: \"class CacheEngine: ...\\n\"}
        expect: {src/pkg/engines/cache/store.py: \"class CacheEngine: ...\\n\"}
";
const BOTH: [&str; 2] = ["--fix", "--unsafe-fixes"];

fn world(files: &[(&str, &str)]) -> Result<Project, Fault> {
    let project = Project::with_rules("[\"src\", \"tests\"]", RULE)?;
    project.file(MODULE, BODY)?;
    project.dir("tests")?;
    for (path, text) in files {
        project.file(path, text)?;
    }
    Ok(project)
}

fn text(project: &Project, relative: &str) -> Result<String, Fault> {
    Ok(fs::read_to_string(project.path().join(relative))?)
}

fn rewrites(before: &str, after: &str) -> Outcome {
    let project = world(&[("src/pkg/app.py", before)])?;
    let out = project.check(&BOTH)?;
    assert_eq!(out.code, 0, "{out:?}");
    assert_eq!(text(&project, "src/pkg/app.py")?, after, "{out:?}");
    assert_eq!(text(&project, MOVED)?, BODY);
    assert!(!project.path().join(MODULE).exists());
    Ok(())
}

fn untouched(project: &Project, files: &[(&str, &str)]) -> Outcome {
    for (path, expected) in files {
        assert_eq!(text(project, path)?, *expected, "{path}");
    }
    assert!(project.path().join(MODULE).exists());
    assert!(!project.path().join(MOVED).exists());
    Ok(())
}

///// every import form /////

#[test]
fn move_import_of_the_module_and_its_attribute_chains() -> Outcome {
    rewrites(
        "import os\nimport pkg.engines.cache_store\n\nx = pkg.engines.cache_store.CacheEngine()\ny = pkg.engines.cache_store\n",
        "import os\nimport pkg.engines.cache.store\n\nx = pkg.engines.cache.store.CacheEngine()\ny = pkg.engines.cache.store\n",
    )
}

#[test]
fn move_import_among_several_names_of_one_statement() -> Outcome {
    rewrites(
        "import os, pkg.engines.cache_store, sys\n",
        "import os, pkg.engines.cache.store, sys\n",
    )
}

#[test]
fn move_import_as_an_alias_keeps_the_alias_and_its_uses() -> Outcome {
    rewrites(
        "import pkg.engines.cache_store as c\n\nx = c.CacheEngine()\n",
        "import pkg.engines.cache.store as c\n\nx = c.CacheEngine()\n",
    )
}

#[test]
fn move_from_import_of_the_module_keeps_every_name() -> Outcome {
    rewrites(
        "from pkg.engines.cache_store import CacheEngine, Row\nfrom pkg.engines.cache_store import *\n",
        "from pkg.engines.cache.store import CacheEngine, Row\nfrom pkg.engines.cache.store import *\n",
    )
}

#[test]
fn move_from_import_of_the_module_as_a_name() -> Outcome {
    rewrites(
        "from pkg.engines import cache_store\n\nx = cache_store.CacheEngine()\n",
        "from pkg.engines.cache import store as cache_store\n\nx = cache_store.CacheEngine()\n",
    )
}

#[test]
fn move_from_import_of_the_module_as_a_name_with_an_alias() -> Outcome {
    rewrites(
        "from pkg.engines import cache_store as k\n",
        "from pkg.engines.cache import store as k\n",
    )
}

#[test]
fn move_from_import_mixed_splits_the_statement_and_keeps_the_indentation() -> Outcome {
    rewrites(
        "from pkg.engines import cache_store, Thing\n\nif x:\n    from pkg.engines import Other, cache_store as k, More\n",
        "from pkg.engines import Thing\nfrom pkg.engines.cache import store as cache_store\n\nif x:\n    from pkg.engines import Other, More\n    from pkg.engines.cache import store as k\n",
    )
}

#[test]
fn move_from_import_mixed_in_parentheses_over_several_lines() -> Outcome {
    rewrites(
        "from pkg.engines import (\n    Thing,\n    cache_store,\n    More,\n)\n",
        "from pkg.engines import (\n    Thing,\n    More,\n)\nfrom pkg.engines.cache import store as cache_store\n",
    )
}

#[test]
fn move_from_import_mixed_on_a_one_line_block_is_joined_by_a_semicolon() -> Outcome {
    rewrites(
        "if x: from pkg.engines import Thing, cache_store\n",
        "if x: from pkg.engines import Thing; from pkg.engines.cache import store as cache_store\n",
    )
}

#[test]
fn move_type_checking_imports_and_string_annotations() -> Outcome {
    rewrites(
        "from typing import TYPE_CHECKING\n\nif TYPE_CHECKING:\n    import pkg.engines.cache_store\n    from pkg.engines.cache_store import CacheEngine\n\n\ndef f(a: \"pkg.engines.cache_store.CacheEngine\", b: 'list[pkg.engines.cache_store.Row] | None') -> \"pkg.engines.cache_store.Row\":\n    note = \"pkg.engines.cache_store.CacheEngine\"\n    return b\n",
        "from typing import TYPE_CHECKING\n\nif TYPE_CHECKING:\n    import pkg.engines.cache.store\n    from pkg.engines.cache.store import CacheEngine\n\n\ndef f(a: \"pkg.engines.cache.store.CacheEngine\", b: 'list[pkg.engines.cache.store.Row] | None') -> \"pkg.engines.cache.store.Row\":\n    note = \"pkg.engines.cache.store.CacheEngine\"\n    return b\n",
    )
}

#[test]
fn move_crlf_files_split_with_crlf() -> Outcome {
    rewrites(
        "from pkg.engines import cache_store, Thing\r\n",
        "from pkg.engines import Thing\r\nfrom pkg.engines.cache import store as cache_store\r\n",
    )
}

#[test]
fn move_names_that_only_look_alike_are_left() -> Outcome {
    let same = "import pkg.engines.cachier\nfrom pkg.engines.cache2 import X\nfrom other.engines import cache_store\n\nx = pkg.engines.cachier.Y\nz = a.pkg.engines.cache_store.W\n";
    let project = world(&[("src/pkg/app.py", same)])?;
    let out = project.check(&BOTH)?;
    assert_eq!(out.code, 0, "{out:?}");
    assert_eq!(text(&project, "src/pkg/app.py")?, same);
    assert_eq!(text(&project, MOVED)?, BODY);
    Ok(())
}

#[test]
fn move_the_importers_in_every_root_are_rewritten_tests_too() -> Outcome {
    let project = world(&[
        ("src/pkg/app.py", "from pkg.engines.cache_store import CacheEngine\n"),
        (
            "tests/test_cache.py",
            "import pkg.engines.cache_store as cache_store\nfrom pkg.engines import cache_store as other\n",
        ),
        ("tests/unit/test_deep.py", "from pkg.engines.cache_store import Row\n"),
    ])?;
    let out = project.check(&BOTH)?;
    assert_eq!(out.code, 0, "{out:?}");
    assert_eq!(
        text(&project, "src/pkg/app.py")?,
        "from pkg.engines.cache.store import CacheEngine\n"
    );
    assert_eq!(
        text(&project, "tests/test_cache.py")?,
        "import pkg.engines.cache.store as cache_store\nfrom pkg.engines.cache import store as other\n"
    );
    assert_eq!(
        text(&project, "tests/unit/test_deep.py")?,
        "from pkg.engines.cache.store import Row\n"
    );
    Ok(())
}

#[test]
fn move_the_mirrored_test_of_each_tier_goes_with_the_module() -> Outcome {
    let project = world(&[
        ("tests/unit/pkg/engines/test_cache_store.py", "u = 1\n"),
        ("tests/integration/pkg/engines/test_cache_store.py", "i = 1\n"),
        ("tests/unit/pkg/engines/test_other.py", "o = 1\n"),
    ])?;
    let out = project.check(&BOTH)?;
    assert_eq!(out.code, 0, "{out:?}");
    assert_eq!(text(&project, "tests/unit/pkg/engines/cache/test_store.py")?, "u = 1\n");
    assert_eq!(
        text(&project, "tests/integration/pkg/engines/cache/test_store.py")?,
        "i = 1\n"
    );
    assert!(
        !project
            .path()
            .join("tests/unit/pkg/engines/test_cache_store.py")
            .exists()
    );
    assert!(project.path().join("tests/unit/pkg/engines/test_other.py").exists());
    Ok(())
}

#[test]
fn move_a_mirrored_test_never_lands_on_a_file_that_exists() -> Outcome {
    let project = world(&[
        ("tests/unit/pkg/engines/test_cache_store.py", "u = 1\n"),
        ("tests/unit/pkg/engines/cache/test_store.py", "kept = 1\n"),
    ])?;
    let out = project.check(&BOTH)?;
    assert_eq!(out.code, 0, "{out:?}");
    assert_eq!(
        text(&project, "tests/unit/pkg/engines/cache/test_store.py")?,
        "kept = 1\n"
    );
    assert_eq!(text(&project, "tests/unit/pkg/engines/test_cache_store.py")?, "u = 1\n");
    Ok(())
}

#[test]
fn move_the_tach_path_of_the_module_is_rewritten_exactly() -> Outcome {
    let before = "[[modules]]\npath = \"pkg.engines.cache_store\"\ndepends_on = []\n\n[[modules]]\npath = \"pkg.app\"\ndepends_on = [{path = \"pkg.engines.cache_store\"}]\n\n[[modules]]\npath = \"pkg.engines.cache_store_two\"\ndepends_on = []\n";
    let project = world(&[("tach.toml", before)])?;
    let out = project.check(&BOTH)?;
    assert_eq!(out.code, 0, "{out:?}");
    assert_eq!(
        text(&project, "tach.toml")?,
        "[[modules]]\npath = \"pkg.engines.cache.store\"\ndepends_on = []\n\n[[modules]]\npath = \"pkg.app\"\ndepends_on = [{path = \"pkg.engines.cache.store\"}]\n\n[[modules]]\npath = \"pkg.engines.cache_store_two\"\ndepends_on = []\n"
    );
    Ok(())
}

#[test]
fn move_a_package_init_that_re_exports_the_module_follows() -> Outcome {
    let project = world(&[(
        "src/pkg/engines/__init__.py",
        "from pkg.engines.cache_store import CacheEngine\n",
    )])?;
    let out = project.check(&BOTH)?;
    assert_eq!(out.code, 0, "{out:?}");
    assert_eq!(
        text(&project, "src/pkg/engines/__init__.py")?,
        "from pkg.engines.cache.store import CacheEngine\n"
    );
    Ok(())
}

#[test]
fn move_the_project_root_spelling_of_a_module_is_rewritten_as_written() -> Outcome {
    let project = Project::with_rules("[\"src\", \".\"]", RULE)?;
    project.file(MODULE, BODY)?;
    project.file(
        "src/pkg/app.py",
        "from src.pkg.engines.cache_store import CacheEngine\n",
    )?;
    let out = project.check(&BOTH)?;
    assert_eq!(out.code, 0, "{out:?}");
    assert_eq!(
        text(&project, "src/pkg/app.py")?,
        "from src.pkg.engines.cache.store import CacheEngine\n"
    );
    Ok(())
}

///// strings that name the module /////

fn strings(before: &str, after: &str) -> Outcome {
    let project = world(&[("tests/test_patch.py", before)])?;
    let out = project.check(&BOTH)?;
    assert_eq!(out.code, 0, "{out:?}");
    assert_eq!(text(&project, "tests/test_patch.py")?, after, "{out:?}");
    assert_eq!(text(&project, MOVED)?, BODY);
    assert!(!project.path().join(MODULE).exists());
    Ok(())
}

#[test]
fn move_strings_of_patching_calls_in_a_file_that_imports_nothing_of_the_module() -> Outcome {
    strings(
        "def test_a(mocker, monkeypatch):\n    mocker.patch(\"pkg.engines.cache_store.CacheEngine\")\n    mocker.patch.object(x, 'y', new=\"pkg.engines.cache_store.Row.field\")\n    monkeypatch.setattr(\"pkg.engines.cache_store.Row\", 1)\n    importlib.import_module(\"pkg.engines.cache_store\")\n",
        "def test_a(mocker, monkeypatch):\n    mocker.patch(\"pkg.engines.cache.store.CacheEngine\")\n    mocker.patch.object(x, 'y', new=\"pkg.engines.cache.store.Row.field\")\n    monkeypatch.setattr(\"pkg.engines.cache.store.Row\", 1)\n    importlib.import_module(\"pkg.engines.cache.store\")\n",
    )
}

#[test]
fn move_strings_raw_unicode_single_and_triple_quoted() -> Outcome {
    strings(
        r#"a = r"pkg.engines.cache_store.X"
b = u'pkg.engines.cache_store'
c = """pkg.engines.cache_store.Y"""
d = '''pkg.engines.cache_store'''
e = R'pkg.engines.cache_store.Z'
"#,
        r#"a = r"pkg.engines.cache.store.X"
b = u'pkg.engines.cache.store'
c = """pkg.engines.cache.store.Y"""
d = '''pkg.engines.cache.store'''
e = R'pkg.engines.cache.store.Z'
"#,
    )
}

#[test]
fn move_strings_in_the_module_itself_and_beside_an_import_of_it() -> Outcome {
    let project = world(&[(
        "src/pkg/app.py",
        "from pkg.engines.cache_store import Row\n\nNAME = \"pkg.engines.cache_store.Row\"\n",
    )])?;
    project.file(
        MODULE,
        "WHO = \"pkg.engines.cache_store\"\n\n\nclass CacheEngine: ...\n",
    )?;
    let out = project.check(&BOTH)?;
    assert_eq!(out.code, 0, "{out:?}");
    assert_eq!(
        text(&project, "src/pkg/app.py")?,
        "from pkg.engines.cache.store import Row\n\nNAME = \"pkg.engines.cache.store.Row\"\n"
    );
    assert_eq!(
        text(&project, MOVED)?,
        "WHO = \"pkg.engines.cache.store\"\n\n\nclass CacheEngine: ...\n"
    );
    Ok(())
}

#[test]
fn move_strings_through_the_project_root_spelling_and_every_root() -> Outcome {
    let project = Project::with_rules("[\"src\", \".\"]", RULE)?;
    project.file(MODULE, BODY)?;
    project.file(
        "tools/run.py",
        "a = \"src.pkg.engines.cache_store.Row\"\nb = \"pkg.engines.cache_store.Row\"\n",
    )?;
    let out = project.check(&BOTH)?;
    assert_eq!(out.code, 0, "{out:?}");
    assert_eq!(
        text(&project, "tools/run.py")?,
        "a = \"src.pkg.engines.cache.store.Row\"\nb = \"pkg.engines.cache.store.Row\"\n"
    );
    Ok(())
}

#[test]
fn move_strings_that_only_look_alike_or_are_not_names_are_left() -> Outcome {
    let same = concat!(
        "import logging\n\n",
        "a = \"pkg.engines.cachex\"\n",
        "b = \"pkg.engines.cachex.Y\"\n",
        "c = \"pkg.engines.cache2.Y\"\n",
        "d = \"x.pkg.engines.cache_store.Y\"\n",
        "e = \"see pkg.engines.cache_store.Y for details\"\n",
        "f = \"pkg.engines.cache_store.\"\n",
        "g = \"pkg.engines.cache_store.1x\"\n",
        "h = \"pkg.engines.cache_store:Y\"\n",
        "i = \"SELECT * FROM pkg.engines.cache_store.Y\"\n",
        "logging.info(\"pkg.engines.cache_store.Y failed\")\n",
        "j = \"pkg.engines\"\n",
        "k = \"cache_store\"\n",
        "l = \"\"\n",
        "m = b\"pkg.engines.cache_store.Y\"\n",
        "n = f\"pkg.engines.cache_store.{j}\"\n",
        "o = \"pkg.engines.cache_store.\\n\"\n",
        "# pkg.engines.cache_store.Y\n",
        "\"pkg.engines.cache_store.Y\"\n",
        "\n\ndef f():\n    \"\"\"pkg.engines.cache_store.Y\"\"\"\n",
        "\n\nclass K:\n    \"pkg.engines.cache_store.Y\"\n",
    );
    let project = world(&[("tests/test_like.py", same)])?;
    let out = project.check(&BOTH)?;
    assert_eq!(out.code, 0, "{out:?}");
    assert_eq!(text(&project, "tests/test_like.py")?, same);
    assert_eq!(text(&project, MOVED)?, BODY);
    Ok(())
}

#[test]
fn move_strings_in_a_file_outside_the_run_paths_are_still_rewritten() -> Outcome {
    let project = world(&[
        ("src/pkg/stores/page_view.py", "class PageEngine: ...\n"),
        ("tests/test_patch.py", "a = \"pkg.stores.page_view.PageEngine\"\n"),
    ])?;
    let out = project.check(&["--fix", "--unsafe-fixes", "src/pkg/stores"])?;
    assert_eq!(out.code, 0, "{out:?}");
    assert_eq!(
        text(&project, "tests/test_patch.py")?,
        "a = \"pkg.stores.page.view.PageEngine\"\n"
    );
    Ok(())
}

#[test]
fn move_strings_of_a_read_only_file_are_a_fault_and_nothing_is_written() -> Outcome {
    let patch = "a = \"pkg.engines.cache_store.Row\"\n";
    let project = world(&[("tests/test_patch.py", patch)])?;
    fs::set_permissions(
        project.path().join("tests/test_patch.py"),
        fs::Permissions::from_mode(0o444),
    )?;
    let out = project.check(&BOTH)?;
    blocked(&out, "read-only");
    untouched(&project, &[("tests/test_patch.py", patch)])
}

#[test]
fn move_strings_are_in_the_fix_of_the_finding_not_of_a_second_one() -> Outcome {
    let project = world(&[("tests/test_patch.py", "a = \"pkg.engines.cache_store.Row\"\n")])?;
    let report = project.json(&[])?;
    let edits = report["findings"][0]["fix"]["edits"].as_array().ok_or("no edits")?;
    assert_eq!(edits.len(), 2, "{report}");
    assert_eq!(edits[0]["path"], "tests/test_patch.py");
    assert_eq!(edits[0]["text"], "pkg.engines.cache.store");
    assert_eq!(edits[1]["edit"], "move");
    Ok(())
}

///// what is named outside Python is reported, never edited /////

const MENTIONS: [(&str, &str); 3] = [
    ("pyproject.toml", "[tool.x]\nname = \"pkg.engines.cache_store\"\n"),
    ("Dockerfile", "FROM python\nCOPY src/pkg/engines/cache_store.py /app/\n"),
    ("docs/a.md", "nothing\nof\nit\n"),
];

#[test]
fn move_the_non_python_mentions_are_reported_in_the_message_and_never_edited() -> Outcome {
    let project = world(&[("src/pkg/app.py", "from pkg.engines.cache_store import Row\n")])?;
    for (path, body) in MENTIONS {
        project.file(path, body)?;
    }
    let plain = project.check(&[])?;
    assert!(
        plain
            .stdout
            .contains("t.move over: cache_store.py → cache/store.py\n: also named in Dockerfile:2\n: also named in cat/rules/r.yml:17\n: also named in pyproject.toml:2\n"),
        "{}",
        plain.stdout
    );
    assert!(!plain.stdout.contains("docs/a.md"), "{}", plain.stdout);
    let out = project.check(&BOTH)?;
    assert_eq!(out.code, 0, "{out:?}");
    assert!(
        out.stderr.contains(": also named in pyproject.toml:2") && out.stderr.contains(": also named in Dockerfile:2"),
        "{}",
        out.stderr
    );
    for (path, body) in MENTIONS {
        assert_eq!(text(&project, path)?, body, "{path}");
    }
    assert!(project.path().join(MOVED).exists());
    Ok(())
}

#[test]
fn move_a_name_written_as_a_regular_expression_is_a_mention() -> Outcome {
    let project = world(&[])?;
    project.file(
        "pyproject.toml",
        "[tool]\nfilterwarnings = ['ignore:Method pkg\\.engines\\.cache_store\\.CacheEngine\\.run:W']\n",
    )?;
    let out = project.check(&[])?;
    assert!(
        out.stdout.contains(": also named in pyproject.toml:2"),
        "{}",
        out.stdout
    );
    Ok(())
}

#[test]
fn move_a_non_python_name_that_only_looks_alike_is_not_a_mention() -> Outcome {
    let project = world(&[])?;
    project.file(
        "pyproject.toml",
        "a = \"pkg.engines.cachex\"\nb = \"x.pkg.engines.cache_store\"\nc = \"src/pkg/engines/cache_store.pyc\"\nd = \"pkg_engines_cache\"\n",
    )?;
    let out = project.check(&[])?;
    assert!(!out.stdout.contains("pyproject"), "{}", out.stdout);
    Ok(())
}

#[test]
fn move_built_site_output_is_not_a_mention() -> Outcome {
    let project = world(&[])?;
    project.file("site/api/index.html", "<p>pkg.engines.cache_store</p>\n")?;
    project.file("site/search/index.json", "{\"t\": \"pkg.engines.cache_store\"}\n")?;
    project.file("docs/page.svg", "<text>pkg.engines.cache_store</text>\n")?;
    project.file("README.md", "pkg.engines.cache_store\n")?;
    let out = project.check(&[])?;
    assert!(out.stdout.contains(": also named in README.md:1"), "{}", out.stdout);
    assert!(!out.stdout.contains("site/"), "{}", out.stdout);
    assert!(!out.stdout.contains(".svg"), "{}", out.stdout);
    Ok(())
}

#[test]
fn move_in_a_repository_the_mentions_are_the_tracked_files_only() -> Outcome {
    let project = world(&[])?;
    project.file(".gitignore", "ignored.md\n")?;
    project.file("tracked.md", "pkg.engines.cache_store\n")?;
    project.file("ignored.md", "pkg.engines.cache_store\n")?;
    project.file("untracked.md", "pkg.engines.cache_store\n")?;
    let git = |args: &[&str]| {
        std::process::Command::new("git")
            .current_dir(project.path())
            .args(args)
            .output()
    };
    git(&["init", "-q"])?;
    git(&["add", ".gitignore", "tracked.md", "cat", "law.toml", "src"])?;
    let out = project.check(&[])?;
    assert!(out.stdout.contains(": also named in tracked.md:1"), "{}", out.stdout);
    assert!(!out.stdout.contains("untracked.md"), "{}", out.stdout);
    assert!(!out.stdout.contains("ignored.md"), "{}", out.stdout);
    Ok(())
}

#[test]
fn move_a_name_escaped_twice_for_a_regular_expression_in_a_basic_string_is_a_mention() -> Outcome {
    let project = world(&[])?;
    project.file(
        "pyproject.toml",
        "[tool]\nfilterwarnings = [\"ignore:Method pkg\\\\.engines\\\\.cache_store\\\\.CacheEngine\\\\.run:W\"]\n",
    )?;
    let out = project.check(&[])?;
    assert!(
        out.stdout.contains(": also named in pyproject.toml:2"),
        "{}",
        out.stdout
    );
    Ok(())
}

#[test]
fn move_a_path_relative_to_a_deeper_folder_in_a_non_python_file_is_a_mention() -> Outcome {
    let project = world(&[])?;
    project.file("docs/a.md", "intro\nsee engines/cache_store.py for the store\n")?;
    project.file("docs/b.md", "see other_cache_store.py and engines/cache_storex.py\n")?;
    let out = project.check(&[])?;
    assert!(out.stdout.contains(": also named in docs/a.md:2"), "{}", out.stdout);
    assert!(!out.stdout.contains("docs/b.md"), "{}", out.stdout);
    Ok(())
}

#[test]
fn move_a_test_node_id_listed_as_data_is_a_mention() -> Outcome {
    let project = world(&[])?;
    project.file(
        "tests/nodes.yml",
        "slow:\n  - src/pkg/engines/cache_store.py::CacheEngine\n",
    )?;
    let out = project.check(&[])?;
    assert!(
        out.stdout.contains(": also named in tests/nodes.yml:2"),
        "{}",
        out.stdout
    );
    Ok(())
}

///// what a Python file names by a path or a short name /////

#[test]
fn move_a_python_string_that_is_exactly_the_modules_path_is_rewritten() -> Outcome {
    strings(
        "A = \"src/pkg/engines/cache_store.py\"\nB = \"pkg/engines/cache_store.py\"\n",
        "A = \"src/pkg/engines/cache/store.py\"\nB = \"pkg/engines/cache/store.py\"\n",
    )
}

#[test]
fn move_a_python_string_that_is_part_of_the_modules_path_is_reported_and_left() -> Outcome {
    let same = "A = \"engines/cache_store.py\"\nB = \"src/pkg/engines/cache_storex.py\"\n";
    let project = world(&[("tests/test_paths.py", same)])?;
    let plain = project.check(&[])?;
    assert!(
        plain.stdout.contains(": also named in tests/test_paths.py:1"),
        "{}",
        plain.stdout
    );
    assert!(!plain.stdout.contains("test_paths.py:2"), "{}", plain.stdout);
    let out = project.check(&BOTH)?;
    assert_eq!(out.code, 0, "{out:?}");
    assert_eq!(text(&project, "tests/test_paths.py")?, same);
    Ok(())
}

#[test]
fn move_a_short_dotted_name_in_a_test_file_is_reported_and_left() -> Outcome {
    let same = "import x\n\nTARGET = \"engines.cache_store.Row\"\nOTHER = \"engines.cache_storex\"\n";
    let project = world(&[("tests/conftest.py", same)])?;
    let plain = project.check(&[])?;
    assert!(
        plain.stdout.contains(": also named in tests/conftest.py:3"),
        "{}",
        plain.stdout
    );
    assert!(!plain.stdout.contains("conftest.py:4"), "{}", plain.stdout);
    let out = project.check(&BOTH)?;
    assert_eq!(out.code, 0, "{out:?}");
    assert_eq!(text(&project, "tests/conftest.py")?, same);
    Ok(())
}

#[test]
fn move_a_module_that_reads_its_own_path_is_reported_when_its_depth_changes() -> Outcome {
    let project = world(&[])?;
    project.file(
        MODULE,
        "from pathlib import Path\n\nROOT = Path(__file__).parents[2]\n\n\nclass CacheEngine: ...\n",
    )?;
    let out = project.check(&[])?;
    assert!(
        out.stdout.contains(": also named in src/pkg/engines/cache_store.py:3"),
        "{}",
        out.stdout
    );
    Ok(())
}

///// refusals and faults: nothing is written /////

fn blocked(out: &Out, why: &str) {
    assert_eq!(out.code, 2, "{out:?}");
    assert!(out.stderr.contains(why), "{}", out.stderr);
}

#[test]
fn move_a_relative_import_of_the_module_is_a_fault_and_nothing_is_written() -> Outcome {
    let importer = "from .engines import cache_store\n";
    let project = world(&[
        ("src/pkg/app.py", importer),
        ("src/pkg/other.py", "from pkg.engines.cache_store import Row\n"),
    ])?;
    let out = project.check(&BOTH)?;
    blocked(&out, "src/pkg/app.py");
    assert!(out.stderr.contains("relative import"), "{}", out.stderr);
    untouched(
        &project,
        &[
            ("src/pkg/app.py", importer),
            ("src/pkg/other.py", "from pkg.engines.cache_store import Row\n"),
        ],
    )
}

#[test]
fn move_a_relative_import_of_something_else_does_not_stop_it() -> Outcome {
    let project = world(&[
        (
            "src/pkg/app.py",
            "from . import other\nfrom pkg.engines.cache_store import Row\n",
        ),
        ("src/pkg/other.py", "x = 1\n"),
    ])?;
    let out = project.check(&BOTH)?;
    assert_eq!(out.code, 0, "{out:?}");
    assert_eq!(
        text(&project, "src/pkg/app.py")?,
        "from . import other\nfrom pkg.engines.cache.store import Row\n"
    );
    Ok(())
}

#[test]
fn move_a_relative_import_inside_the_module_itself_is_a_fault_and_nothing_is_written() -> Outcome {
    let project = Project::with_rules("[\"src\", \"tests\"]", RULE)?;
    project.file(MODULE, "from . import other\n\nclass CacheEngine: ...\n")?;
    project.file("src/pkg/app.py", "import pkg.engines.cache_store\n")?;
    let out = project.check(&BOTH)?;
    blocked(&out, MODULE);
    assert!(project.path().join(MODULE).exists() && !project.path().join(MOVED).exists());
    assert_eq!(text(&project, "src/pkg/app.py")?, "import pkg.engines.cache_store\n");
    Ok(())
}

#[test]
fn move_a_relative_import_is_a_fault_only_when_the_fix_is_asked() -> Outcome {
    let project = world(&[("src/pkg/app.py", "from .engines import cache_store\n")])?;
    let out = project.check(&[])?;
    assert_eq!(out.code, 0, "{out:?}");
    assert_eq!(out.stderr, "");
    let safe = project.check(&["--fix"])?;
    assert_eq!(safe.code, 0, "{safe:?}");
    assert_eq!(safe.stderr, "");
    Ok(())
}

#[test]
fn move_onto_a_file_that_exists_is_a_fault_and_nothing_is_written() -> Outcome {
    let importer = "from pkg.engines.cache_store import Row\n";
    let project = world(&[("src/pkg/app.py", importer), (MOVED, "mine = 1\n")])?;
    let out = project.check(&BOTH)?;
    blocked(&out, "a move onto a file that exists");
    assert_eq!(text(&project, "src/pkg/app.py")?, importer);
    assert_eq!(text(&project, MOVED)?, "mine = 1\n");
    assert_eq!(text(&project, MODULE)?, BODY);
    Ok(())
}

#[test]
fn move_of_a_read_only_module_is_a_fault_and_nothing_is_written() -> Outcome {
    let importer = "from pkg.engines.cache_store import Row\n";
    let project = world(&[("src/pkg/app.py", importer)])?;
    fs::set_permissions(project.path().join(MODULE), fs::Permissions::from_mode(0o444))?;
    let out = project.check(&BOTH)?;
    blocked(&out, "read-only");
    untouched(&project, &[("src/pkg/app.py", importer)])
}

#[test]
fn move_an_importer_that_is_read_only_is_a_fault_and_nothing_is_written() -> Outcome {
    let importer = "from pkg.engines.cache_store import Row\n";
    let project = world(&[("src/pkg/app.py", importer)])?;
    fs::set_permissions(project.path().join("src/pkg/app.py"), fs::Permissions::from_mode(0o444))?;
    let out = project.check(&BOTH)?;
    blocked(&out, "read-only");
    untouched(&project, &[("src/pkg/app.py", importer)])
}

///// the flags, and what a second check says /////

#[test]
fn move_fix_alone_leaves_the_tree_untouched() -> Outcome {
    let importer = "from pkg.engines.cache_store import Row\n";
    let project = world(&[("src/pkg/app.py", importer)])?;
    let out = project.check(&["--fix"])?;
    assert_eq!(out.code, 0, "{out:?}");
    assert!(
        out.stdout
            .contains("src/pkg/engines/cache_store.py:1:1: t.move over: cache_store.py → cache/store.py"),
        "{}",
        out.stdout
    );
    assert!(!out.stdout.contains("Fixed"), "{}", out.stdout);
    untouched(&project, &[("src/pkg/app.py", importer)])
}

#[test]
fn move_the_fix_is_in_the_report_edits_first_the_move_last() -> Outcome {
    let project = world(&[("src/pkg/app.py", "from pkg.engines.cache_store import Row\n")])?;
    let report = project.json(&[])?;
    let fix = &report["findings"][0]["fix"];
    assert_eq!(fix["safety"], "unsafe");
    let edits = fix["edits"].as_array().ok_or("no edits")?;
    assert_eq!(edits.len(), 2, "{fix}");
    assert_eq!(edits[0]["edit"], "replace");
    assert_eq!(edits[0]["path"], "src/pkg/app.py");
    assert_eq!(
        edits[1],
        serde_json::json!({"edit": "move", "from": MODULE, "to": MOVED})
    );
    Ok(())
}

#[test]
fn move_the_second_check_finds_nothing_and_a_third_fixes_nothing() -> Outcome {
    let project = world(&[("src/pkg/app.py", "from pkg.engines.cache_store import Row\n")])?;
    let first = project.check(&BOTH)?;
    assert_eq!(first.code, 0, "{first:?}");
    assert!(first.stdout.contains("Fixed 1 finding."), "{}", first.stdout);
    let again = project.json(&[])?;
    assert_eq!(again["findings"].as_array().ok_or("no findings")?.len(), 0, "{again}");
    let third = project.check(&BOTH)?;
    assert!(!third.stdout.contains("Fixed"), "{}", third.stdout);
    assert_eq!(text(&project, MOVED)?, BODY);
    Ok(())
}

#[test]
fn move_a_name_with_an_empty_word_is_found_and_gets_no_fix() -> Outcome {
    let project = Project::with_rules("[\"src\"]", RULE)?;
    project.file("src/pkg/engines/_private.py", BODY)?;
    let report = project.json(&[])?;
    let findings = report["findings"].as_array().ok_or("no findings")?;
    assert_eq!(findings.len(), 1, "{report}");
    assert!(findings[0]["fix"].is_null(), "{report}");
    Ok(())
}

#[test]
fn move_two_modules_in_one_import_line_land_over_two_passes() -> Outcome {
    let project = world(&[
        ("src/pkg/engines/page_view.py", "class PageEngine: ...\n"),
        ("src/pkg/app.py", "from pkg.engines import cache_store, page_view\n"),
    ])?;
    let out = project.check(&BOTH)?;
    assert_eq!(out.code, 0, "{out:?}");
    let mut lines: Vec<String> = text(&project, "src/pkg/app.py")?.lines().map(str::to_owned).collect();
    lines.sort();
    assert_eq!(
        lines,
        [
            "from pkg.engines.cache import store as cache_store",
            "from pkg.engines.page import view as page_view"
        ]
    );
    assert!(project.path().join("src/pkg/engines/page/view.py").exists());
    assert!(project.path().join(MOVED).exists());
    assert!(!project.path().join(MODULE).exists() && !project.path().join("src/pkg/engines/page_view.py").exists());
    Ok(())
}

#[test]
fn move_a_path_outside_the_run_is_not_moved() -> Outcome {
    let project = world(&[
        ("src/pkg/other.py", "x = 1\n"),
        ("src/pkg/stores/page_view.py", "class PageEngine: ...\n"),
    ])?;
    let out = project.check(&["--fix", "--unsafe-fixes", "src/pkg/stores"])?;
    assert_eq!(out.code, 0, "{out:?}");
    assert!(project.path().join(MODULE).exists());
    assert!(project.path().join("src/pkg/stores/page/view.py").exists());
    Ok(())
}

#[test]
fn move_a_moved_module_that_imports_another_moved_module_is_rewritten_then_moved() -> Outcome {
    let project = world(&[("src/pkg/engines/page_view.py", "class PageEngine: ...\n")])?;
    project.file(
        MODULE,
        "from pkg.engines.page_view import PageEngine\n\n\nclass CacheEngine(PageEngine): ...\n",
    )?;
    let out = project.check(&BOTH)?;
    assert_eq!(out.code, 0, "{out:?}");
    assert_eq!(
        text(&project, MOVED)?,
        "from pkg.engines.page.view import PageEngine\n\n\nclass CacheEngine(PageEngine): ...\n"
    );
    assert!(project.path().join("src/pkg/engines/page/view.py").exists());
    assert!(!project.path().join(MODULE).exists() && !project.path().join("src/pkg/engines/page_view.py").exists());
    Ok(())
}

#[test]
fn move_a_rule_that_moves_needs_a_fix_policy_and_a_fix_policy_needs_the_move() -> Outcome {
    for rule in [
        RULE.replace("fix: {safety: unsafe}", "fix: {safety: none, reason: x}"),
        RULE.replace("    remedy: split\n", ""),
    ] {
        let project = Project::with_rules("[\"src\"]", &rule)?;
        project.file(MODULE, BODY)?;
        let out = project.check(&[])?;
        assert_eq!(out.code, 2, "{out:?}");
        assert!(out.stderr.contains("t.move"), "{}", out.stderr);
    }
    Ok(())
}

///// law test proves an unsafe fix across files /////

#[test]
fn move_law_test_proves_a_fix_across_files() -> Outcome {
    let project = world(&[])?;
    let out = project.run(&["test"])?;
    assert_eq!(out.code, 0, "{out:?}");
    Ok(())
}

#[test]
fn move_law_test_fails_a_wrong_expectation() -> Outcome {
    let wrong = RULE.replace("cache/store.py: ", "cache/driver.py: ");
    assert_ne!(wrong, RULE);
    let project = Project::with_rules("[\"src\"]", &wrong)?;
    let out = project.run(&["test"])?;
    assert_eq!(out.code, 1, "{out:?}");
    assert!(out.stdout.contains("the fix gives"), "{}", out.stdout);
    Ok(())
}

#[test]
fn move_law_test_proves_a_string_across_files() -> Outcome {
    let rule = RULE
        .replace(
            "expect: {src/pkg/engines/cache/store.py: \"class CacheEngine: ...\\n\"}",
            "expect: {src/pkg/engines/cache/store.py: \"class CacheEngine: ...\\n\", tests/test_a.py: \"x = 'pkg.engines.cache.store.A'\\n\"}",
        )
        .replace(
            "files: {src/pkg/engines/cache_store.py: \"class CacheEngine: ...\\n\"}",
            "files: {src/pkg/engines/cache_store.py: \"class CacheEngine: ...\\n\", tests/test_a.py: \"x = 'pkg.engines.cache_store.A'\\n\"}",
        );
    assert_ne!(rule, RULE);
    let project = Project::with_rules("[\"src\", \"tests\"]", &rule)?;
    let out = project.run(&["test"])?;
    assert_eq!(out.code, 0, "{out:?}");
    Ok(())
}

#[test]
fn move_rewrites_an_importer_outside_the_source_roots() -> Outcome {
    let project = Project::with_rules("[\"src\"]", RULE)?;
    project.file(MODULE, BODY)?;
    project.file(
        "tests/unit/test_x.py",
        "from pkg.engines.cache_store import CacheEngine\n\n\nx = CacheEngine\n",
    )?;
    let out = project.check(&BOTH)?;
    assert_eq!(out.code, 0, "{out:?}");
    assert_eq!(
        text(&project, "tests/unit/test_x.py")?,
        "from pkg.engines.cache.store import CacheEngine\n\n\nx = CacheEngine\n"
    );
    Ok(())
}
