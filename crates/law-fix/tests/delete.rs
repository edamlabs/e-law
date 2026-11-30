mod common;

use std::collections::BTreeMap;
use std::fs;
use std::os::unix::fs::PermissionsExt;
use std::path::{Path, PathBuf};

use common::{Outcome, finding, read, relocate, replace, tree};
use law_fix::{Fault, apply, patch, project};
use law_model::{Finding, Safety};
use serde_json::{Value, json};

fn delete(path: &str) -> Value {
    json!({"edit": "delete", "path": path})
}

fn dropping(rule: &str, path: &str, safety: &str) -> Result<Finding, Box<dyn std::error::Error>> {
    finding(rule, path, safety, &[delete(path)])
}

#[test]
fn delete_removes_the_file_and_leaves_its_neighbours() -> Outcome {
    let dir = tree(&[("src/pkg/__init__.py", b""), ("src/pkg/a.py", b"x = 1\n")])?;
    let gone = dropping("t.d", "src/pkg/__init__.py", "safe")?;
    let applied = apply(dir.path(), std::slice::from_ref(&gone), Safety::Safe);
    assert_eq!(applied.fixed, [gone]);
    assert!(applied.faults.is_empty() && applied.skipped.is_empty());
    assert!(!dir.path().join("src/pkg/__init__.py").exists());
    assert_eq!(read(dir.path(), "src/pkg/a.py")?, "x = 1\n");
    Ok(())
}

#[test]
fn delete_waits_for_the_allowance_of_its_safety() -> Outcome {
    let dir = tree(&[("a.py", b"")])?;
    let gone = dropping("t.d", "a.py", "unsafe")?;
    let applied = apply(dir.path(), std::slice::from_ref(&gone), Safety::Safe);
    assert!(applied.fixed.is_empty());
    assert!(dir.path().join("a.py").exists());
    let applied = apply(dir.path(), &[gone], Safety::Unsafe);
    assert_eq!(applied.fixed.len(), 1);
    assert!(!dir.path().join("a.py").exists());
    Ok(())
}

#[test]
fn delete_conflicts_with_a_splice_of_the_same_file() -> Outcome {
    let dir = tree(&[("a.py", b"abc")])?;
    let splice = finding("t.s", "a.py", "safe", &[replace("a.py", 0, 1, "X")])?;
    let gone = dropping("t.d", "a.py", "safe")?;
    let applied = apply(dir.path(), &[splice, gone], Safety::Safe);
    assert_eq!(applied.fixed.len(), 1);
    assert_eq!(applied.skipped.len(), 1);
    Ok(())
}

#[test]
fn delete_of_a_missing_file_is_an_io_fault_and_nothing_else_is_touched() -> Outcome {
    let dir = tree(&[("a.py", b"abc")])?;
    let other = finding("t.s", "a.py", "safe", &[replace("a.py", 0, 1, "X")])?;
    let gone = dropping("t.d", "missing.py", "safe")?;
    let applied = apply(dir.path(), &[other, gone], Safety::Safe);
    assert!(matches!(applied.faults.as_slice(), [Fault::Io { .. }]));
    assert_eq!(read(dir.path(), "a.py")?, "Xbc");
    Ok(())
}

#[test]
fn delete_of_a_read_only_directory_is_a_fault_and_the_file_stays() -> Outcome {
    let dir = tree(&[("sub/a.py", b"")])?;
    let sub = dir.path().join("sub");
    fs::set_permissions(&sub, fs::Permissions::from_mode(0o555))?;
    let applied = apply(dir.path(), &[dropping("t.d", "sub/a.py", "safe")?], Safety::Safe);
    fs::set_permissions(&sub, fs::Permissions::from_mode(0o755))?;
    assert!(!applied.faults.is_empty());
    assert!(applied.fixed.is_empty());
    assert!(sub.join("a.py").exists());
    Ok(())
}

#[test]
fn delete_in_a_tree_held_in_memory_removes_the_entry() -> Outcome {
    let files: BTreeMap<PathBuf, String> = [("a.py", "x"), ("b.py", "")]
        .into_iter()
        .map(|(path, text)| (PathBuf::from(path), text.to_owned()))
        .collect();
    let (after, applied) = project(&files, &[dropping("t.d", "b.py", "safe")?], Safety::Safe);
    assert_eq!(applied.fixed.len(), 1);
    assert_eq!(after.keys().collect::<Vec<_>>(), [&PathBuf::from("a.py")]);
    Ok(())
}

#[test]
fn delete_is_not_taken_by_a_patch_of_one_text() -> Outcome {
    let (text, applied) = patch(
        Path::new("a.py"),
        "x",
        &[dropping("t.d", "a.py", "safe")?],
        Safety::Safe,
    );
    assert_eq!(text, "x");
    assert!(applied.fixed.is_empty());
    Ok(())
}

#[test]
fn delete_and_move_prune_the_folders_they_empty_and_keep_the_others() -> Outcome {
    let dir = tree(&[
        ("src/old/deep/a.py", b"x"),
        ("src/old/deep/__pycache__/a.pyc", b"b"),
        ("src/old/b.py", b"y"),
        ("src/keep/c.py", b"z"),
        ("src/keep/d.py", b"w"),
        ("src/zero/__init__.py", b""),
    ])?;
    let findings = [
        relocate("t.m", "src/old/deep/a.py", "src/new/a.py", &[])?,
        relocate("t.m", "src/old/b.py", "src/new/b.py", &[])?,
        relocate("t.m", "src/keep/c.py", "src/new/c.py", &[])?,
        dropping("t.d", "src/zero/__init__.py", "unsafe")?,
    ];
    let applied = apply(dir.path(), &findings, Safety::Unsafe);
    assert_eq!(applied.fixed.len(), 4);
    for gone in ["src/old", "src/zero"] {
        assert!(!dir.path().join(gone).exists(), "{gone}");
    }
    assert!(dir.path().join("src/keep/d.py").exists());
    assert!(dir.path().join("src/new/c.py").exists());
    assert!(dir.path().join("src").is_dir());
    Ok(())
}
