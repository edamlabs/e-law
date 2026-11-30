mod common;

use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};

use common::{ELIF, MANIFEST, Out, Outcome, Project, WITH_ELIF};

const SWAP: &str = "- id: t.swap
  message: use new
  scope: {include: [\"src/**/*.py\"]}
  check:
    engine: pattern
    rule: {pattern: \"old($A)\"}
    fix: \"new($A)\"
  fix: {safety: safe}
";

const UNSAFE_DROP: &str = "- id: t.drop
  message: drop it
  scope: {include: [\"src/**/*.py\"]}
  check:
    engine: pattern
    rule: {pattern: \"drop($A)\"}
    fix: \"$A\"
  fix: {safety: unsafe}
";

const MARKER: &str = ".law-fixed";

/// A project under `proj/` of the temporary directory, so that a sibling of its root is still inside it.
fn nested(rules: &str, source: &str) -> Result<Project, Box<dyn std::error::Error>> {
    let project = Project::new()?;
    project.file("proj/law.toml", "roots = [\"src\"]\ncatalogues = [\"cat/\"]\n")?;
    project.file("proj/cat/catalogue.toml", MANIFEST)?;
    project.file("proj/cat/rules/r.yml", rules)?;
    project.file("proj/src/a.py", source)?;
    Ok(project)
}

fn into(project: &Project, args: &[&str]) -> Result<Out, Box<dyn std::error::Error>> {
    let mut all = vec!["check"];
    all.extend_from_slice(args);
    project.run_in("proj", &all)
}

fn tree(dir: &Path) -> Result<BTreeMap<PathBuf, Vec<u8>>, Box<dyn std::error::Error>> {
    let mut files = BTreeMap::new();
    let mut pending = vec![dir.to_owned()];
    while let Some(next) = pending.pop() {
        for entry in fs::read_dir(&next)? {
            let path = entry?.path();
            if path.is_dir() {
                pending.push(path);
            } else {
                files.insert(path.strip_prefix(dir)?.to_owned(), fs::read(&path)?);
            }
        }
    }
    Ok(files)
}

fn names(dir: &Path) -> Result<Vec<String>, Box<dyn std::error::Error>> {
    Ok(tree(dir)?
        .keys()
        .map(|path| path.to_string_lossy().into_owned())
        .collect())
}

fn read(project: &Project, relative: &str) -> Result<String, Box<dyn std::error::Error>> {
    Ok(fs::read_to_string(project.path().join(relative))?)
}

#[test]
fn into_default_dir_is_the_root_name_with_fixed_beside_it() -> Outcome {
    let project = nested(SWAP, "old(1)\n")?;
    let out = into(&project, &["--fix-into"])?;
    assert_eq!(out.stdout, "Fixed 1 finding.\nAll checks passed.\n");
    assert_eq!(out.code, 0);
    assert_eq!(read(&project, "proj_fixed/src/a.py")?, "new(1)\n");
    assert_eq!(read(&project, "proj/src/a.py")?, "old(1)\n");
    Ok(())
}

#[test]
fn into_explicit_dir_is_relative_to_the_working_directory() -> Outcome {
    let project = nested(SWAP, "old(1)\n")?;
    let out = into(&project, &["--fix-into=../elsewhere"])?;
    assert_eq!(out.code, 0, "{}", out.stderr);
    assert_eq!(read(&project, "elsewhere/src/a.py")?, "new(1)\n");
    assert!(!project.path().join("proj_fixed").exists());
    Ok(())
}

#[test]
fn into_leaves_the_original_tree_untouched() -> Outcome {
    let both = format!("{SWAP}{ELIF}");
    let project = nested(&both, &format!("old(1)\n{WITH_ELIF}"))?;
    let before = tree(&project.path().join("proj"))?;
    into(&project, &["--fix-into"])?;
    assert_eq!(tree(&project.path().join("proj"))?, before);
    Ok(())
}

#[test]
fn into_composes_with_unsafe_fixes_and_stands_for_fix() -> Outcome {
    let project = nested(UNSAFE_DROP, "drop(x)\n")?;
    let safe = into(&project, &["--fix-into"])?;
    assert_eq!(safe.code, 1);
    assert_eq!(read(&project, "proj_fixed/src/a.py")?, "drop(x)\n");
    let all = into(&project, &["--fix-into", "--unsafe-fixes"])?;
    assert_eq!(all.stdout, "Fixed 1 finding.\nAll checks passed.\n");
    assert_eq!(read(&project, "proj_fixed/src/a.py")?, "x\n");
    Ok(())
}

#[test]
fn into_writes_the_recheck_text_as_the_marker() -> Outcome {
    let both = format!("{SWAP}{ELIF}");
    let project = nested(&both, &format!("old(1)\n{WITH_ELIF}"))?;
    let out = into(&project, &["--fix-into"])?;
    let marker = read(&project, &format!("proj_fixed/{MARKER}"))?;
    assert_eq!(
        marker,
        "src/a.py:4:1: t.elif no elif\n\nFound 1 finding (1 error, 0 warnings).\n"
    );
    assert_eq!(
        out.stdout,
        "src/a.py:4:1: t.elif no elif\n\nFixed 1 finding.\nFound 1 finding (1 error, 0 warnings).\n"
    );
    assert!(!marker.contains(project.path().to_string_lossy().as_ref()));
    Ok(())
}

#[test]
fn into_exit_code_is_the_recheck_of_the_copy() -> Outcome {
    let both = format!("{SWAP}{ELIF}");
    let project = nested(&both, &format!("old(1)\n{WITH_ELIF}"))?;
    assert_eq!(into(&project, &["--fix-into"])?.code, 1);
    project.file("proj/src/a.py", "old(1)\n")?;
    assert_eq!(into(&project, &["--fix-into"])?.code, 0);
    Ok(())
}

#[test]
fn into_respects_select() -> Outcome {
    let both = format!("{SWAP}{ELIF}");
    let project = nested(&both, &format!("old(1)\n{WITH_ELIF}"))?;
    let out = into(&project, &["--fix-into", "--select", "t.swap"])?;
    assert_eq!(out.stdout, "Fixed 1 finding.\nAll checks passed.\n");
    assert_eq!(out.code, 0);
    assert_eq!(read(&project, &format!("proj_fixed/{MARKER}"))?, "All checks passed.\n");
    Ok(())
}

#[test]
fn into_replaces_a_dir_that_holds_the_marker() -> Outcome {
    let project = nested(SWAP, "old(1)\n")?;
    into(&project, &["--fix-into"])?;
    project.file("proj_fixed/stale.txt", "gone")?;
    project.file("proj/src/a.py", "old(2)\n")?;
    let out = into(&project, &["--fix-into"])?;
    assert_eq!(out.code, 0, "{}", out.stderr);
    assert!(!project.path().join("proj_fixed/stale.txt").exists());
    assert_eq!(read(&project, "proj_fixed/src/a.py")?, "new(2)\n");
    Ok(())
}

#[test]
fn into_refuses_a_dir_without_the_marker_and_writes_nothing() -> Outcome {
    let project = nested(SWAP, "old(1)\n")?;
    project.file("proj_fixed/mine.txt", "keep")?;
    let out = into(&project, &["--fix-into"])?;
    assert_eq!(out.code, 2);
    assert!(out.stderr.contains(MARKER), "{}", out.stderr);
    assert_eq!(out.stdout, "");
    assert_eq!(names(&project.path().join("proj_fixed"))?, ["mine.txt"]);
    Ok(())
}

#[test]
fn into_refuses_a_dir_inside_the_root_and_one_around_it() -> Outcome {
    let project = nested(SWAP, "old(1)\n")?;
    let inside = into(&project, &["--fix-into=out"])?;
    assert_eq!(inside.code, 2);
    assert!(!project.path().join("proj/out").exists());
    let around = into(&project, &["--fix-into=.."])?;
    assert_eq!(around.code, 2);
    assert_eq!(read(&project, "proj/src/a.py")?, "old(1)\n");
    Ok(())
}

#[test]
fn into_copy_links_the_environment_to_the_original() -> Outcome {
    let project = nested(SWAP, "old(1)\n")?;
    project.file("proj/.venv/pyvenv.cfg", "home = x\n")?;
    into(&project, &["--fix-into=../out"])?;
    let link = project.path().join("out/.venv");
    assert!(fs::symlink_metadata(&link)?.file_type().is_symlink());
    assert_eq!(
        fs::read_link(&link)?,
        fs::canonicalize(project.path().join("proj/.venv"))?
    );
    assert_eq!(fs::read_to_string(link.join("pyvenv.cfg"))?, "home = x\n");
    Ok(())
}

#[test]
fn into_copy_skips_vcs_caches_environments_and_a_previous_copy() -> Outcome {
    let project = nested(SWAP, "old(1)\n")?;
    for skipped in [".git/HEAD", "src/__pycache__/a.pyc", "target/x", "proj_fixed/old.txt"] {
        project.file(&format!("proj/{skipped}"), "x")?;
    }
    project.file("proj/docs/note.md", "kept")?;
    into(&project, &["--fix-into=../out"])?;
    assert_eq!(
        names(&project.path().join("out"))?,
        [
            MARKER,
            "cat/catalogue.toml",
            "cat/rules/r.yml",
            "docs/note.md",
            "law.toml",
            "src/a.py"
        ]
    );
    Ok(())
}
