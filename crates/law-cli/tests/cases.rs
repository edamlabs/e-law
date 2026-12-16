//! The live cases under `tests/unit/python`: each folder is a small project with its own `law.toml`, and its
//! `<case>_fixed` sibling is the golden of what `law check --fix-into --unsafe-fixes` makes of it.
//!
//! A new case is a new folder, no code change. `LAW_BLESS=1 cargo test -p law-cli --test cases` writes every golden
//! again, in place: read the diff of the goldens before committing it.

mod common;

use std::env;
use std::ffi::OsString;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

use common::{Outcome, RUFF, TACH, TY, path_with, skip};

const CASES: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/../../tests/unit/python");
const BASE: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/../../catalog/python/eager");
const LAW: &str = ".law";
const EAGER: &str = "catalog/eager";
const SUFFIX: &str = "_fixed";
const BLESS: &str = "LAW_BLESS";
const OUT: &str = "out";

fn cases() -> Result<Vec<PathBuf>, Box<dyn std::error::Error>> {
    let mut found = fs::read_dir(CASES)?
        .map(|entry| entry.map(|entry| entry.path()))
        .collect::<Result<Vec<_>, _>>()?;
    found.retain(|path| path.is_dir() && !path.to_string_lossy().ends_with(SUFFIX));
    found.sort();
    Ok(found)
}

fn copy(from: &Path, to: &Path) -> Outcome {
    fs::create_dir_all(to)?;
    fs::read_dir(from)?.try_for_each(|entry| -> Outcome {
        let entry = entry?;
        let target = to.join(entry.file_name());
        if entry.file_type()?.is_dir() {
            copy(&entry.path(), &target)
        } else {
            fs::copy(entry.path(), target).map(drop).map_err(Into::into)
        }
    })
}

fn made(case: &Path, path: &OsString, out: &Path) -> Result<String, Box<dyn std::error::Error>> {
    let output = Command::new(env!("CARGO_BIN_EXE_law"))
        .current_dir(case)
        .env("PATH", path)
        .args(["check", "--unsafe-fixes", "--fix-into"])
        .arg(out)
        .output()?;
    match output.status.code() {
        Some(0 | 1) => Ok(String::from_utf8(output.stdout)?),
        other => Err(format!(
            "{}: law ended with {other:?}: {}",
            case.display(),
            String::from_utf8_lossy(&output.stderr)
        )
        .into()),
    }
}

fn differences(golden: &Path, made: &Path) -> Result<String, Box<dyn std::error::Error>> {
    let diff = Command::new("diff").arg("-ruN").arg(golden).arg(made).output()?;
    match (diff.status.code(), golden.is_dir()) {
        (Some(0 | 1), true) => Ok(String::from_utf8(diff.stdout)?),
        (_, false) => Ok(format!("no golden at {}: LAW_BLESS=1 writes it\n", golden.display())),
        (code, true) => Err(format!("diff ended with {code:?}: {}", String::from_utf8_lossy(&diff.stderr)).into()),
    }
}

#[test]
fn cases_copy_equals_its_golden_byte_for_byte() -> Outcome {
    let Some(path) = path_with(&[RUFF, TY, TACH]) else {
        return skip(&[RUFF, TY, TACH].join(", "));
    };
    let blessing = env::var_os(BLESS).is_some();
    let mut wrong = Vec::new();
    for case in cases()? {
        let name = case
            .file_name()
            .ok_or("a case has no name")?
            .to_string_lossy()
            .into_owned();
        let scratch = tempfile::tempdir()?;
        let project = scratch.path().join(&name);
        copy(&case, &project)?;
        copy(Path::new(BASE), &project.join(LAW).join(EAGER))?;
        let out = scratch.path().join(OUT);
        made(&project, &path, &out)?;
        fs::remove_dir_all(out.join(LAW))?;
        let golden = case.with_file_name(format!("{name}{SUFFIX}"));
        if blessing {
            if golden.exists() {
                fs::remove_dir_all(&golden)?;
            }
            copy(&out, &golden)?;
        } else {
            let diff = differences(&golden, &out)?;
            if !diff.is_empty() {
                wrong.push(format!("{name}:\n{diff}"));
            }
        }
    }
    assert!(
        wrong.is_empty(),
        "the copy differs from its golden:\n{}",
        wrong.join("\n")
    );
    Ok(())
}
