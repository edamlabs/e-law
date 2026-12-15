mod common;

use common::{Out, Outcome, Project, passed};
use ssh_key::private::Ed25519Keypair;
use ssh_key::{HashAlg, LineEnding, PrivateKey};

const RULE: &str = "- id: t.entity
  message: declared
  scope: {include: [\"src/**/*.py\"]}
  check:
    engine: entity
    surnames: [Engine, Runner, Port]
    layers: [\"src/*/engines\", \"src/*/ports\", \"src/*/logic\"]
  fix: {safety: none, reason: x}
";
const ENGINE: &str = "src/pkg/engines/vault/engine.py";
const PORT: &str = "src/pkg/ports/store.py";
const ROW: &str = "src/pkg/logic/memory/recall/models.py";
const SIGNERS: &str = ".law/allowed_signers";
const SIGNATURE: &str = ".law/exceptions.sig";
const NAMESPACE: &str = "law-exceptions";
const RESIGN: &str = "only Damien re-signs: `law seal canonical | ssh-keygen -Y sign -f ~/.ssh/id_damien -n law-exceptions > .law/exceptions.sig`";
const REGISTRY: &str = "[entities]
classes = [\"StorePort\", \"VaultEngine\"]
folders = [\"src/pkg/engines/vault\", \"src/pkg/logic/memory/recall\"]
";
const SEAL: &str = "[seal]\nsigners = \".law/allowed_signers\"\nsignature = \".law/exceptions.sig\"\n";
const LEGACY: &str = "law-exceptions/1\n";
const ENTITIES: &str = "law-exceptions/1
entity class=\"StorePort\"
entity class=\"VaultEngine\"
entity folder=\"src/pkg/engines/vault\"
entity folder=\"src/pkg/logic/memory/recall\"
";

fn config(extra: &str) -> String {
    format!("roots = [\"src\"]\ncatalogues = [\"cat/\"]\n\n{extra}")
}

/// An engine and a port at the top of their layers, and a folder of the logic: two classes, two folders.
fn project(extra: &str) -> Result<Project, Box<dyn std::error::Error>> {
    let project = Project::with_rules("[\"src\"]", RULE)?;
    project.config(&config(extra))?;
    project.file(ENGINE, "class VaultEngine:\n    async def run(self): ...\n")?;
    project.file(PORT, "class StorePort(Protocol): ...\n\nclass Store: ...\n")?;
    project.file(ROW, "class Row: ...\n")?;
    Ok(project)
}

fn key(seed: u8) -> PrivateKey {
    PrivateKey::from(Ed25519Keypair::from_seed(&[seed; 32]))
}

fn sealed(project: &Project, key: &PrivateKey) -> Outcome {
    project.file(SIGNERS, &format!("damien {}\n", key.public_key().to_openssh()?))?;
    let canonical = project.run(&["seal", "canonical"])?.stdout;
    let signature = key
        .sign(NAMESPACE, HashAlg::Sha512, canonical.as_bytes())?
        .to_pem(LineEnding::LF)?;
    project.file(SIGNATURE, &signature)?;
    Ok(())
}

fn canonical(project: &Project) -> Result<String, Box<dyn std::error::Error>> {
    let out = project.run(&["seal", "canonical"])?;
    assert_eq!((out.stderr.as_str(), out.code), ("", 0));
    Ok(out.stdout)
}

fn lines(out: &Out) -> Vec<&str> {
    out.stdout.lines().take_while(|line| !line.is_empty()).collect()
}

#[test]
fn entities_absent_registry_flags_every_entity() -> Outcome {
    let out = project("")?.check(&[])?;
    assert_eq!(out.code, 1, "{out:?}");
    assert_eq!(
        lines(&out),
        [
            "src/pkg/engines/vault:1:1: t.entity declared: folder `src/pkg/engines/vault` is not a declared entity: add it to `folders` in `[entities]`",
            "src/pkg/engines/vault/engine.py:1:7: t.entity declared: class `VaultEngine` is not a declared entity: add it to `classes` in `[entities]`",
            "src/pkg/logic/memory/recall:1:1: t.entity declared: folder `src/pkg/logic/memory/recall` is not a declared entity: add it to `folders` in `[entities]`",
            "src/pkg/ports/store.py:1:7: t.entity declared: class `StorePort` is not a declared entity: add it to `classes` in `[entities]`",
        ]
    );
    Ok(())
}

#[test]
fn entities_listed_pass() -> Outcome {
    assert!(passed(&project(REGISTRY)?.check(&[])?));
    Ok(())
}

#[test]
fn entities_a_new_one_is_found_and_the_owner_signs_again() -> Outcome {
    let project = project(&format!("{REGISTRY}\n{SEAL}"))?;
    sealed(&project, &key(1))?;
    assert!(passed(&project.check(&[])?));
    project.file("src/pkg/engines/cache.py", "class CacheEngine: ...\n")?;
    let out = project.check(&[])?;
    assert_eq!(
        lines(&out),
        [format!(
            "src/pkg/engines/cache.py:1:7: t.entity declared: class `CacheEngine` is not a declared entity: add it to `classes` in `[entities]`; {RESIGN}"
        )]
    );
    Ok(())
}

#[test]
fn entities_a_registry_edited_after_the_signature_breaks_the_seal() -> Outcome {
    let project = project(&format!("{REGISTRY}\n{SEAL}"))?;
    sealed(&project, &key(1))?;
    project.file("src/pkg/engines/cache.py", "class CacheEngine: ...\n")?;
    project.config(&config(&format!(
        "{}\n{SEAL}",
        REGISTRY.replace("\"StorePort\"", "\"CacheEngine\", \"StorePort\"")
    )))?;
    let out = project.check(&[])?;
    assert_eq!(out.code, 1, "{out:?}");
    assert!(
        out.stdout.contains("law.exception-sealed") && out.stdout.contains("they changed since it was signed"),
        "{}",
        out.stdout
    );
    Ok(())
}

#[test]
fn entities_a_listed_one_that_is_gone_is_stale() -> Outcome {
    let project = project(REGISTRY)?;
    project.config(&config(
        &REGISTRY
            .replace("\"StorePort\"", "\"GoneRunner\", \"StorePort\"")
            .replace(
                "\"src/pkg/engines/vault\"",
                "\"src/pkg/engines/gone\", \"src/pkg/engines/vault\"",
            ),
    ))?;
    let out = project.check(&[])?;
    assert_eq!(
        lines(&out),
        [
            "law.toml:1:1: t.entity declared: `GoneRunner` in `classes` names no entity class of the project: remove it from `[entities]`",
            "law.toml:1:1: t.entity declared: `src/pkg/engines/gone` in `folders` names no entity folder of the project: remove it from `[entities]`",
        ]
    );
    Ok(())
}

#[test]
fn entities_pyproject_registry_is_the_tool_table() -> Outcome {
    let project = Project::with_rules("[\"src\"]", RULE)?;
    std::fs::remove_file(project.path().join("law.toml"))?;
    project.file(
        "pyproject.toml",
        "[tool.law]\nroots = [\"src\"]\ncatalogues = [\"cat/\"]\n\n[tool.law.entities]\nclasses = [\"VaultEngine\"]\n",
    )?;
    project.file(ENGINE, "class VaultEngine: ...\n")?;
    let out = project.check(&[])?;
    assert_eq!(
        lines(&out),
        [
            "src/pkg/engines/vault:1:1: t.entity declared: folder `src/pkg/engines/vault` is not a declared entity: add it to `folders` in `[tool.law.entities]`"
        ]
    );
    Ok(())
}

#[test]
fn entities_paths_asked_are_not_judged() -> Outcome {
    assert!(passed(&project("")?.check(&[ENGINE])?));
    Ok(())
}

#[test]
fn entities_tests_are_not_read() -> Outcome {
    let project = project(REGISTRY)?;
    project.file("tests/unit/pkg/engines/vault/test_engine.py", "class FakeEngine: ...\n")?;
    assert!(passed(&project.check(&[])?));
    Ok(())
}

#[test]
fn entities_canonical_is_unchanged_without_a_registry() -> Outcome {
    assert_eq!(canonical(&project("")?)?, LEGACY);
    Ok(())
}

#[test]
fn entities_canonical_lists_the_registry_sorted_whatever_the_order_written() -> Outcome {
    let shuffled = "[entities]
classes = [\"VaultEngine\", \"StorePort\"]
folders = [\"src/pkg/logic/memory/recall\", \"src/pkg/engines/vault\"]
";
    assert_eq!(canonical(&project(REGISTRY)?)?, ENTITIES);
    assert_eq!(canonical(&project(shuffled)?)?, ENTITIES);
    Ok(())
}

#[test]
fn entities_canonical_changes_with_every_entry() -> Outcome {
    let base = canonical(&project(REGISTRY)?)?;
    let changes = [
        (
            "class added",
            REGISTRY.replace("\"StorePort\"", "\"CacheEngine\", \"StorePort\""),
        ),
        ("class removed", REGISTRY.replace("\"StorePort\", ", "")),
        (
            "folder added",
            REGISTRY.replace(
                "\"src/pkg/engines/vault\"",
                "\"src/pkg/engines/cache\", \"src/pkg/engines/vault\"",
            ),
        ),
        (
            "folder removed",
            REGISTRY.replace(", \"src/pkg/logic/memory/recall\"", ""),
        ),
    ];
    for (what, text) in changes {
        assert_ne!(canonical(&project(&text)?)?, base, "{what}");
    }
    Ok(())
}

#[test]
fn entities_init_prints_the_entities_as_they_stand() -> Outcome {
    let out = project("select = [\"nothing.*\"]\n")?.run(&["entities", "init"])?;
    assert_eq!(
        (out.stdout.as_str(), out.stderr.as_str(), out.code),
        (
            "### The entities the project holds today: review each, then sign the registry with the exceptions.

[entities]
classes = [
    \"StorePort\",
    \"VaultEngine\",
]
folders = [
    \"src/pkg/engines/vault\",
    \"src/pkg/logic/memory/recall\",
]

",
            "",
            0
        )
    );
    Ok(())
}

#[test]
fn entities_init_output_is_the_registry_that_passes() -> Outcome {
    let project = project("")?;
    let scaffold = project.run(&["entities", "init"])?.stdout;
    project.config(&config(&scaffold))?;
    assert!(passed(&project.check(&[])?));
    Ok(())
}
