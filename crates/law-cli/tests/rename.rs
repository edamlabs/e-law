mod common;

use std::fs;
use std::path::Path;
use std::process::Command;

use common::{Outcome, Project};

type Fault = Box<dyn std::error::Error>;

const PORTS: &str = "src/pkg/ports/store.py";
const NEED: &str = "src/pkg/logic/minutes/ports.py";
const PROTOCOL: &str = "from typing import Protocol\n\n\n";
const RULE: &str = "- id: t.rename
  message: every port ends in Port
  severity: error
  scope: {include: [\"src/**/ports/**/*.py\", \"src/**/ports.py\"]}
  check:
    engine: pattern
    rule:
      kind: class_definition
      has: {field: superclasses, regex: '\\bProtocol\\b'}
      not:
        has: {field: name, regex: 'Port$'}
    rename: {suffix: Port}
  fix: {safety: unsafe}
  cases:
    valid:
      - path: src/pkg/ports/store.py
        code: \"from typing import Protocol\\n\\n\\nclass StorePort(Protocol): ...\\n\"
    invalid:
      - path: src/pkg/ports/store.py
        code: \"from typing import Protocol\\n\\n\\nclass Store(Protocol): ...\\n\"
    fixed:
      - files:
          src/pkg/ports/store.py: \"from typing import Protocol\\n\\n\\nclass Store(Protocol): ...\\n\"
          src/pkg/app.py: \"from pkg.ports.store import Store\\n\\n\\nx: Store\\n\"
        expect:
          src/pkg/ports/store.py: \"from typing import Protocol\\n\\n\\nclass StorePort(Protocol): ...\\n\"
          src/pkg/app.py: \"from pkg.ports.store import StorePort\\n\\n\\nx: StorePort\\n\"
";
const BOTH: [&str; 2] = ["--fix", "--unsafe-fixes"];

const DEFINED: &str = "from typing import Protocol\n\n__all__ = [\"Store\"]\n\n\nclass Store(Protocol):\n    def get(self) -> int: ...\n\n\ndef make(other: \"Store\") -> Store: ...\n";
const DEFINED_FIXED: &str = "from typing import Protocol\n\n__all__ = [\"StorePort\"]\n\n\nclass StorePort(Protocol):\n    def get(self) -> int: ...\n\n\ndef make(other: \"StorePort\") -> StorePort: ...\n";
const FROM: &str = "from pkg.ports.store import Store\n\n\ndef use(s: Store, t: list[Store]) -> Store:\n    return Store.get(s)\n\n\nNAME = \"pkg.ports.store.Store\"\nWORD = \"Store\"\n";
const FROM_FIXED: &str = "from pkg.ports.store import StorePort\n\n\ndef use(s: StorePort, t: list[StorePort]) -> StorePort:\n    return StorePort.get(s)\n\n\nNAME = \"pkg.ports.store.StorePort\"\nWORD = \"Store\"\n";
const MODULE: &str = "import pkg.ports.store as s\nfrom pkg.ports import store\n\n\ndef use(x: s.Store, y: \"store.Store\") -> None:\n    z: \"s.Store\" = x\n    w = store.Store\n";
const MODULE_FIXED: &str = "import pkg.ports.store as s\nfrom pkg.ports import store\n\n\ndef use(x: s.StorePort, y: \"store.StorePort\") -> None:\n    z: \"s.StorePort\" = x\n    w = store.StorePort\n";
const WHOLE: &str = "import pkg.ports.store\n\n\nx: pkg.ports.store.Store\n";
const WHOLE_FIXED: &str = "import pkg.ports.store\n\n\nx: pkg.ports.store.StorePort\n";
const DRIVER: &str = "from pkg.ports.store import Store as Base\n\n\nclass Mem(Base): ...\n";
const DRIVER_FIXED: &str = "from pkg.ports.store import StorePort as Base\n\n\nclass Mem(Base): ...\n";

fn world(files: &[(&str, &str)]) -> Result<Project, Fault> {
    let project = Project::with_rules("[\"src\"]", RULE)?;
    for (path, text) in files {
        project.file(path, text)?;
    }
    Ok(project)
}

fn text(project: &Project, relative: &str) -> Result<String, Fault> {
    Ok(fs::read_to_string(project.path().join(relative))?)
}

fn compiles(root: &Path, relative: &str) -> Outcome {
    let status = Command::new("python3")
        .args(["-m", "py_compile"])
        .arg(root.join(relative))
        .env("PYTHONDONTWRITEBYTECODE", "1")
        .status()?;
    assert!(status.success(), "{relative} does not compile");
    Ok(())
}

fn main_files() -> [(&'static str, &'static str); 6] {
    [
        (PORTS, DEFINED),
        ("src/pkg/app.py", FROM),
        ("src/pkg/other.py", MODULE),
        ("src/pkg/whole.py", WHOLE),
        ("src/pkg/drivers/mem.py", DRIVER),
        ("src/pkg/ports/other.py", "X = 1\n"),
    ]
}

#[test]
fn rename_class_and_every_reference_to_it() -> Outcome {
    let project = world(&main_files())?;
    let out = project.check(&BOTH)?;
    assert_eq!(out.code, 0, "{out:?}");
    for (path, fixed) in [
        (PORTS, DEFINED_FIXED),
        ("src/pkg/app.py", FROM_FIXED),
        ("src/pkg/other.py", MODULE_FIXED),
        ("src/pkg/whole.py", WHOLE_FIXED),
        ("src/pkg/drivers/mem.py", DRIVER_FIXED),
    ] {
        assert_eq!(text(&project, path)?, fixed, "{path}");
        compiles(project.path(), path)?;
    }
    let again = project.check(&[])?;
    assert_eq!(again.code, 0, "{again:?}");
    Ok(())
}

#[test]
fn rename_without_the_unsafe_flag_writes_nothing() -> Outcome {
    let project = world(&main_files())?;
    let out = project.check(&["--fix"])?;
    assert_eq!(out.code, 1, "{out:?}");
    for (path, before) in main_files() {
        assert_eq!(text(&project, path)?, before, "{path}");
    }
    Ok(())
}

#[test]
fn rename_need_port_of_logic_ports_module() -> Outcome {
    let before = format!("{PROTOCOL}class Check(Protocol): ...\n");
    let project = world(&[
        (NEED, &before),
        (
            "src/pkg/logic/minutes/runner.py",
            "from pkg.logic.minutes.ports import Check\n\n\nclass Run:\n    check: Check\n",
        ),
    ])?;
    let out = project.check(&BOTH)?;
    assert_eq!(out.code, 0, "{out:?}");
    assert_eq!(
        text(&project, NEED)?,
        format!("{PROTOCOL}class CheckPort(Protocol): ...\n")
    );
    assert_eq!(
        text(&project, "src/pkg/logic/minutes/runner.py")?,
        "from pkg.logic.minutes.ports import CheckPort\n\n\nclass Run:\n    check: CheckPort\n"
    );
    Ok(())
}

fn refused(files: &[(&str, &str)]) -> Outcome {
    let project = world(files)?;
    let out = project.check(&BOTH)?;
    assert_eq!(out.code, 2, "{out:?}");
    assert!(out.stdout.contains("t.rename"), "{out:?}");
    assert!(out.stderr.contains("not fixed"), "{out:?}");
    for (path, before) in files {
        assert_eq!(text(&project, path)?, *before, "{path}");
    }
    Ok(())
}

#[test]
fn rename_refused_when_the_new_name_is_bound_in_the_defining_module() -> Outcome {
    let before = format!("{PROTOCOL}class StorePort(Protocol): ...\n\n\nclass Store(Protocol): ...\n");
    refused(&[(PORTS, &before)])
}

#[test]
fn rename_refused_when_the_new_name_is_bound_in_an_importer() -> Outcome {
    let before = format!("{PROTOCOL}class Store(Protocol): ...\n");
    refused(&[
        (PORTS, &before),
        (
            "src/pkg/app.py",
            "from pkg.ports.store import Store\n\n\nclass StorePort: ...\n",
        ),
    ])
}

#[test]
fn rename_refused_when_an_importer_imports_the_module_by_star() -> Outcome {
    let before = format!("{PROTOCOL}class Store(Protocol): ...\n");
    refused(&[(PORTS, &before), ("src/pkg/app.py", "from pkg.ports.store import *\n")])
}

#[test]
fn rename_refused_for_a_class_nested_in_a_function() -> Outcome {
    let before = format!("{PROTOCOL}def make() -> None:\n    class Store(Protocol): ...\n");
    let project = world(&[(PORTS, &before)])?;
    let out = project.check(&BOTH)?;
    assert_eq!(out.code, 1, "{out:?}");
    assert_eq!(text(&project, PORTS)?, before);
    Ok(())
}

#[test]
fn rename_reaches_a_test_outside_the_source_roots() -> Outcome {
    let before = format!("{PROTOCOL}class Store(Protocol): ...\n");
    let project = world(&[
        (PORTS, &before),
        (
            "tests/unit/test_x.py",
            "from pkg.ports.store import Store\n\n\ndef test_x(s: Store) -> None: ...\n",
        ),
        ("scripts/tool.py", "import pkg.ports.store as s\n\nx = s.Store\n"),
    ])?;
    let out = project.check(&BOTH)?;
    assert_eq!(out.code, 0, "{out:?}");
    assert_eq!(
        text(&project, "tests/unit/test_x.py")?,
        "from pkg.ports.store import StorePort\n\n\ndef test_x(s: StorePort) -> None: ...\n"
    );
    assert_eq!(
        text(&project, "scripts/tool.py")?,
        "import pkg.ports.store as s\n\nx = s.StorePort\n"
    );
    Ok(())
}
