mod common;

use std::io::Write;
use std::process::{Command, Stdio};

use common::{ELIF, Out, Outcome, Project, WITH_ELIF, output, passed};
use ssh_key::private::Ed25519Keypair;
use ssh_key::{HashAlg, LineEnding, PrivateKey};

const NAMESPACE: &str = "law-exceptions";
const SIGNERS: &str = ".law/allowed_signers";
const SIGNATURE: &str = ".law/exceptions.sig";
const RULE: &str = "law.exception-sealed";
const OWNER: &str = "only Damien re-signs";
const PRAGMA: &str = "# law: ignore[t.elif]\n";

const CANONICAL: &str = "law-exceptions/1
exception approved=\"damien\" expires=null path=\"src/pkg/a.py\" reach=\"file\" reason=\"legacy\" rule=\"t.elif\" symbol=null
exception approved=\"damien\" expires=null path=\"src/pkg/b.py\" reach=\"pragma\" reason=\"kept\" rule=\"t.elif\" symbol=null
pragma count=2 path=\"src/pkg/b.py\" rule=\"t.elif\"
";

fn key(seed: u8) -> PrivateKey {
    PrivateKey::from(Ed25519Keypair::from_seed(&[seed; 32]))
}

fn signers(key: &PrivateKey) -> Result<String, Box<dyn std::error::Error>> {
    Ok(format!("damien {}\n", key.public_key().to_openssh()?))
}

fn signed(key: &PrivateKey, namespace: &str, text: &str) -> Result<String, Box<dyn std::error::Error>> {
    Ok(key
        .sign(namespace, HashAlg::Sha512, text.as_bytes())?
        .to_pem(LineEnding::LF)?)
}

fn b_py(pragmas: usize) -> String {
    format!("{}{WITH_ELIF}", PRAGMA.repeat(pragmas))
}

fn config(exceptions: &str) -> String {
    format!(
        "roots = [\"src\"]\ncatalogues = [\"cat/\"]\n\n[seal]\nsigners = \"{SIGNERS}\"\nsignature = \"{SIGNATURE}\"\n\n{exceptions}"
    )
}

const EXCEPTIONS: &str = "[[exception]]
rule = \"t.elif\"
path = \"src/pkg/a.py\"
reason = \"legacy\"
approved = \"damien\"

[[exception]]
rule = \"t.elif\"
path = \"src/pkg/b.py\"
reach = \"pragma\"
reason = \"kept\"
approved = \"damien\"
";

/// Two files with an `elif`: `a.py` silenced by a file exception, `b.py` by two licensed pragmas.
fn project() -> Result<Project, Box<dyn std::error::Error>> {
    let project = Project::with_rules("[\"src\"]", ELIF)?;
    project.config(&config(EXCEPTIONS))?;
    project.file("src/pkg/a.py", WITH_ELIF)?;
    project.file(
        "src/pkg/b.py",
        "if a:\n    pass\n# law: ignore[t.elif]\nelif b:\n    pass\n# law: ignore[t.elif]\nelif c:\n    pass\n",
    )?;
    Ok(project)
}

fn canonical(project: &Project) -> Result<String, Box<dyn std::error::Error>> {
    let out = project.run(&["seal", "canonical"])?;
    assert_eq!((out.stderr.as_str(), out.code), ("", 0));
    Ok(out.stdout)
}

fn seal(project: &Project, key: &PrivateKey) -> Outcome {
    project.file(SIGNERS, &signers(key)?)?;
    project.file(SIGNATURE, &signed(key, NAMESPACE, &canonical(project)?)?)?;
    Ok(())
}

fn refused(out: &Out, detail: &str) {
    assert_eq!(out.code, 1, "{out:?}");
    assert!(out.stdout.contains(&format!("law.toml:1:1: {RULE} ")), "{}", out.stdout);
    assert!(out.stdout.contains(detail), "{detail} in {}", out.stdout);
    assert!(out.stdout.contains(OWNER), "{}", out.stdout);
    assert!(
        out.stdout.contains(&format!(
            "law seal canonical | ssh-keygen -Y sign -f ~/.ssh/id_damien -n {NAMESPACE} > {SIGNATURE}"
        )),
        "{}",
        out.stdout
    );
}

#[test]
fn seal_canonical_is_every_exception_sorted_then_the_pragma_counts() -> Outcome {
    assert_eq!(canonical(&project()?)?, CANONICAL);
    Ok(())
}

#[test]
fn seal_canonical_is_stable_when_lines_move() -> Outcome {
    let project = project()?;
    project.file(
        "src/pkg/b.py",
        "\n\n# a note\nif a:\n    pass\n\n# law: ignore[t.elif]\nelif b:\n    pass\n\n\n# law: ignore[t.elif]\nelif c:\n    pass\n",
    )?;
    assert_eq!(canonical(&project)?, CANONICAL);
    Ok(())
}

#[test]
fn seal_canonical_is_stable_when_the_entries_swap_places() -> Outcome {
    let project = project()?;
    let (first, second) = EXCEPTIONS.split_once("\n[[exception]]").ok_or("two entries")?;
    project.config(&config(&format!("[[exception]]{second}\n{first}")))?;
    assert_eq!(canonical(&project)?, CANONICAL);
    Ok(())
}

#[test]
fn seal_canonical_changes_on_every_new_edited_and_removed_entry() -> Outcome {
    let base = canonical(&project()?)?;
    let more = format!(
        "{EXCEPTIONS}\n[[exception]]\nrule = \"t.elif\"\npath = \"src/pkg/c.py\"\nreason = \"new\"\napproved = \"damien\"\n"
    );
    let changes = [
        ("new entry", config(&more)),
        ("edited reason", config(&EXCEPTIONS.replace("legacy", "legacy!"))),
        ("edited approver", config(&EXCEPTIONS.replace("damien", "someone"))),
        (
            "edited reach",
            config(&EXCEPTIONS.replacen("reach = \"pragma\"\n", "", 1)),
        ),
        (
            "added expiry",
            config(&EXCEPTIONS.replacen("legacy\"", "legacy\"\nexpires = \"2999-12-31\"", 1)),
        ),
        (
            "removed entry",
            config(EXCEPTIONS.split_once("\n[[exception]]").map_or("", |(first, _)| first)),
        ),
    ];
    for (what, text) in changes {
        let project = project()?;
        project.config(&text)?;
        assert_ne!(canonical(&project)?, base, "{what}");
    }
    Ok(())
}

#[test]
fn seal_canonical_changes_on_a_new_or_removed_pragma_and_on_one_in_another_file() -> Outcome {
    let base = canonical(&project()?)?;
    let b = |pragmas: usize| format!("{}{WITH_ELIF}", PRAGMA.repeat(pragmas));
    let changes = [
        ("new pragma", vec![("src/pkg/b.py", b(3))]),
        ("removed pragma", vec![("src/pkg/b.py", b(1))]),
        (
            "pragma moved to another file",
            vec![("src/pkg/b.py", b(1)), ("src/pkg/a.py", b(1))],
        ),
    ];
    for (what, files) in changes {
        let project = project()?;
        files
            .iter()
            .try_for_each(|(path, body)| project.file(path, body).map(drop))?;
        assert_ne!(canonical(&project)?, base, "{what}");
    }
    Ok(())
}

#[test]
fn seal_a_signed_project_passes_check_and_verify() -> Outcome {
    let project = project()?;
    seal(&project, &key(1))?;
    assert!(passed(&project.check(&[])?));
    let out = project.run(&["seal", "verify"])?;
    assert_eq!(
        (out.stdout.as_str(), out.stderr.as_str(), out.code),
        ("sealed\n", "", 0)
    );
    Ok(())
}

#[test]
fn seal_without_the_section_is_silent() -> Outcome {
    let project = project()?;
    project.config(&EXCEPTIONS.lines().fold(
        "roots = [\"src\"]\ncatalogues = [\"cat/\"]\n\n".to_owned(),
        |all, line| format!("{all}{line}\n"),
    ))?;
    assert!(passed(&project.check(&[])?));
    let out = project.run(&["seal", "verify"])?;
    assert_eq!(out.code, 2);
    assert!(out.stderr.contains("[seal]"), "{}", out.stderr);
    Ok(())
}

#[test]
fn seal_a_missing_signature_is_refused() -> Outcome {
    let project = project()?;
    project.file(SIGNERS, &signers(&key(1))?)?;
    let out = project.check(&[])?;
    refused(&out, "no signature at .law/exceptions.sig");
    assert_eq!(project.run(&["seal", "verify"])?.code, 1);
    Ok(())
}

#[test]
fn seal_a_bad_signature_is_refused() -> Outcome {
    let project = project()?;
    project.file(SIGNERS, &signers(&key(1))?)?;
    project.file(
        SIGNATURE,
        "-----BEGIN SSH SIGNATURE-----\nnot a signature\n-----END SSH SIGNATURE-----\n",
    )?;
    refused(&project.check(&[])?, "is not an SSH signature");
    Ok(())
}

#[test]
fn seal_a_signature_by_an_unknown_signer_is_refused() -> Outcome {
    let project = project()?;
    project.file(SIGNERS, &signers(&key(1))?)?;
    project.file(SIGNATURE, &signed(&key(2), NAMESPACE, &canonical(&project)?)?)?;
    refused(&project.check(&[])?, "no allowed signer holds the key");
    Ok(())
}

#[test]
fn seal_a_signature_of_another_namespace_is_refused() -> Outcome {
    let project = project()?;
    project.file(SIGNERS, &signers(&key(1))?)?;
    project.file(SIGNATURE, &signed(&key(1), "file", &canonical(&project)?)?)?;
    refused(&project.check(&[])?, "namespace `file`, not `law-exceptions`");
    Ok(())
}

#[test]
fn seal_a_signer_limited_to_another_namespace_is_unknown() -> Outcome {
    let project = project()?;
    seal(&project, &key(1))?;
    project.file(
        SIGNERS,
        &format!(
            "damien namespaces=\"git\" {}",
            signers(&key(1))?.trim_start_matches("damien ")
        ),
    )?;
    refused(&project.check(&[])?, "no allowed signer holds the key");
    Ok(())
}

#[test]
fn seal_a_missing_signers_file_is_refused() -> Outcome {
    let project = project()?;
    project.file(SIGNATURE, &signed(&key(1), NAMESPACE, &canonical(&project)?)?)?;
    refused(&project.check(&[])?, "no allowed signers at .law/allowed_signers");
    Ok(())
}

#[test]
fn seal_a_drifted_exception_is_refused() -> Outcome {
    for (what, change) in [
        (
            "edited reason",
            config(&EXCEPTIONS.replace("legacy", "legacy, but longer")),
        ),
        (
            "new entry",
            config(&format!(
                "{EXCEPTIONS}\n[[exception]]\nrule = \"t.other\"\npath = \"src/pkg/a.py\"\nreason = \"sneaked\"\napproved = \"damien\"\n"
            )),
        ),
        (
            "removed entry",
            config(EXCEPTIONS.split_once("\n[[exception]]").map_or("", |(first, _)| first)),
        ),
    ] {
        let project = project()?;
        seal(&project, &key(1))?;
        project.config(&change)?;
        let out = project.check(&[])?;
        assert!(out.stdout.contains(RULE), "{what}: {}", out.stdout);
        assert!(out.stdout.contains("does not verify"), "{what}: {}", out.stdout);
        assert!(out.stdout.contains(OWNER), "{what}: {}", out.stdout);
        assert_eq!(out.code, 1, "{what}");
    }
    Ok(())
}

#[test]
fn seal_a_drifted_pragma_is_refused() -> Outcome {
    let project = project()?;
    seal(&project, &key(1))?;
    project.file("src/pkg/b.py", &b_py(3))?;
    let out = project.check(&[])?;
    assert!(out.stdout.contains(RULE), "{}", out.stdout);
    assert!(out.stdout.contains("does not verify"), "{}", out.stdout);
    assert_eq!(out.code, 1);
    Ok(())
}

#[test]
fn seal_is_not_judged_on_a_run_of_given_paths() -> Outcome {
    let project = project()?;
    let out = project.check(&["src/pkg/a.py"])?;
    assert!(!out.stdout.contains(RULE), "{}", out.stdout);
    Ok(())
}

#[test]
fn seal_cannot_be_silenced_by_the_configuration() -> Outcome {
    let project = project()?;
    project.config(&format!(
        "{}\n[rules]\n\"{RULE}\" = \"warn\"\n\n[per-file-ignores]\n\"law.toml\" = [\"{RULE}\"]\n",
        config(EXCEPTIONS)
    ))?;
    let out = project.check(&[])?;
    assert!(out.stdout.contains(RULE), "{}", out.stdout);
    assert_eq!(out.code, 1);
    Ok(())
}

#[test]
fn seal_reads_what_ssh_keygen_signs() -> Outcome {
    let project = project()?;
    let dir = tempfile::tempdir()?;
    let id = dir.path().join("id");
    let made = output(
        Command::new("ssh-keygen")
            .args(["-q", "-t", "ed25519", "-N", "", "-C", "t", "-f"])
            .arg(&id),
    )?;
    assert!(made.status.success(), "{made:?}");
    let public = std::fs::read_to_string(dir.path().join("id.pub"))?;
    project.file(SIGNERS, &format!("damien {public}"))?;
    let mut signing = Command::new("ssh-keygen")
        .args(["-Y", "sign", "-n", NAMESPACE, "-f"])
        .arg(&id)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()?;
    signing
        .stdin
        .take()
        .ok_or("stdin")?
        .write_all(canonical(&project)?.as_bytes())?;
    let signature = signing.wait_with_output()?;
    assert!(signature.status.success(), "{signature:?}");
    let armored = String::from_utf8(signature.stdout)?;
    assert!(armored.starts_with("-----BEGIN SSH SIGNATURE-----"), "{armored}");
    project.file(SIGNATURE, &armored)?;
    assert!(passed(&project.check(&[])?));
    Ok(())
}
