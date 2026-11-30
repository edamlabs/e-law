mod common;

use common::{Outcome, Project, passed};

type Fault = Box<dyn std::error::Error>;

const DIRS: &str =
    "[\"src/*/providers/drivers/*\", \"src/*/providers/drivers/*/*\", \"src/*/providers/drivers/*/*/*\"]";
const LAST: &str = "[\"src/*/providers/drivers/*/*/*\"]";
const PROFILES: &str = "- kind: driver
  home: [\"src/*/providers/drivers/*/*.py\"]
  suffix: Driver
  companions: [models, ports, wires, auth, bank, vendor, base, handle, nodes]
";
const SITE: &str = ".venv/lib/python3.14/site-packages";
const GEMINI: &str = "src/pkg/providers/drivers/model/decide/gemini";
const CHAT: &str = "src/pkg/providers/drivers/model/chat";
const DRIVER: &str = "class GeminiDecideDriver: ...\n";

fn rule(judge: &str) -> String {
    let dirs = if judge == "lone" { LAST } else { DIRS };
    format!(
        "- id: t.companion
  message: judged
  check: {{engine: tree, dirs: {dirs}, companions: {{kind: driver, judge: {judge}}}}}
  fix: {{safety: none, reason: x}}
"
    )
}

fn world(judge: &str, files: &[(&str, &str)]) -> Result<Project, Fault> {
    let project = Project::with_rules("[\"src\"]", &rule(judge))?;
    project.file("cat/profiles/p.yml", PROFILES)?;
    for (path, body) in files {
        project.file(path, body)?;
    }
    Ok(project)
}

fn venv(project: &Project) -> Outcome {
    project.file(
        &format!("{SITE}/langchain_google_genai/__init__.py"),
        "from langchain_google_genai.chat_models import ChatGoogleGenerativeAI\n",
    )?;
    project.file(
        &format!("{SITE}/langchain_google_genai/chat_models.py"),
        "class ChatGoogleGenerativeAI: ...\n",
    )?;
    project.file(&format!("{SITE}/msgspec/__init__.py"), "class Struct: ...\n")?;
    Ok(())
}

///// free: the entity's module, a declared companion, or what holds an entity /////

#[test]
fn companion_free_the_kind_module_and_every_declared_companion_pass() -> Outcome {
    let project = world(
        "free",
        &[
            (&format!("{GEMINI}/driver.py"), DRIVER),
            (&format!("{GEMINI}/wires.py"), "class AskWire: ...\n"),
            (&format!("{GEMINI}/models.py"), "class Row: ...\n"),
            (&format!("{GEMINI}/bank.py"), "X = 1\n"),
            (&format!("{GEMINI}/nodes/read.py"), "class ReadNode: ...\n"),
            (&format!("{GEMINI}/__init__.py"), ""),
        ],
    )?;
    assert!(passed(&project.check(&[])?));
    Ok(())
}

#[test]
fn companion_free_an_undeclared_module_is_found_with_the_declared_list() -> Outcome {
    let project = world(
        "free",
        &[
            (&format!("{GEMINI}/driver.py"), DRIVER),
            (&format!("{GEMINI}/helpers.py"), "x = 1\n"),
            (&format!("{GEMINI}/enums.py"), "class Mode: ...\n"),
        ],
    )?;
    let out = project.check(&[])?;
    assert_eq!(out.code, 1, "{out:?}");
    assert!(
        out.stdout.contains(&format!(
            "{GEMINI}/helpers.py:1:1: t.companion judged: helpers.py is no companion of a driver (models, ports, wires, auth, bank, vendor, base, handle, nodes)"
        )),
        "{out:?}"
    );
    assert!(out.stdout.contains(&format!("{GEMINI}/enums.py:1:1")), "{out:?}");
    Ok(())
}

#[test]
fn companion_free_a_project_extends_the_list_in_law_toml_and_pyproject() -> Outcome {
    let files = [
        (format!("{GEMINI}/driver.py"), DRIVER),
        (format!("{GEMINI}/queries.py"), "Q = 1\n"),
    ];
    let files: Vec<(&str, &str)> = files.iter().map(|(path, body)| (path.as_str(), *body)).collect();
    let bare = world("free", &files)?;
    assert_eq!(bare.check(&[])?.code, 1);
    let toml = world("free", &files)?;
    toml.config("roots = [\"src\"]\ncatalogues = [\"cat/\"]\n[profiles.driver]\ncompanions = [\"queries\"]\n")?;
    assert!(passed(&toml.check(&[])?));
    let pyproject = world("free", &files)?;
    std::fs::remove_file(pyproject.path().join("law.toml"))?;
    pyproject.file(
        "pyproject.toml",
        "[tool.law]\nroots = [\"src\"]\ncatalogues = [\"cat/\"]\n[tool.law.profiles.driver]\ncompanions = [\"queries\"]\n",
    )?;
    assert!(passed(&pyproject.check(&[])?));
    Ok(())
}

#[test]
fn companion_free_brand_files_brand_packages_and_categories_hold_an_entity_and_pass() -> Outcome {
    let project = world(
        "free",
        &[
            (&format!("{CHAT}/gemini.py"), "class GeminiChatDriver: ...\n"),
            (&format!("{CHAT}/openai/driver.py"), "class OpenAIChatDriver: ...\n"),
            (&format!("{CHAT}/base.py"), "class TieredChatDriver: ...\n"),
            (&format!("{CHAT}/vendor.py"), "class GoogleChat: ...\n"),
            ("src/pkg/providers/drivers/store/base.py", "class PoolDriver: ...\n"),
        ],
    )?;
    assert!(passed(&project.check(&[])?));
    Ok(())
}

#[test]
fn companion_free_a_folder_holding_no_entity_is_not_judged() -> Outcome {
    let project = world("free", &[("src/pkg/providers/drivers/shared/helpers.py", "x = 1\n")])?;
    assert!(passed(&project.check(&[])?));
    Ok(())
}

#[test]
fn companion_free_a_companion_folder_is_never_judged_as_a_package() -> Outcome {
    let project = world(
        "free",
        &[
            (
                "src/pkg/providers/drivers/insurer/azd/quote.py",
                "class AZDQuoteDriver: ...\n",
            ),
            (
                "src/pkg/providers/drivers/insurer/azd/wires/car.py",
                "class LeadAskWire: ...\n",
            ),
            (
                "src/pkg/providers/drivers/insurer/azd/wires/moto.py",
                "class BundleAskWire: ...\n",
            ),
        ],
    )?;
    assert!(passed(&project.check(&[])?));
    Ok(())
}

///// entity: no entity in a companion but the family's base /////

#[test]
fn companion_entity_a_driver_in_a_companion_is_found_at_its_class() -> Outcome {
    let project = world(
        "{entity: {allowed: [base]}}",
        &[
            (&format!("{GEMINI}/driver.py"), DRIVER),
            (
                &format!("{GEMINI}/wires.py"),
                "class AskWire: ...\n\n\nclass AskDriver: ...\n",
            ),
            (&format!("{GEMINI}/nodes/read.py"), "class ReadDriver: ...\n"),
        ],
    )?;
    let out = project.check(&[])?;
    assert_eq!(out.code, 1, "{out:?}");
    assert!(
        out.stdout.contains(&format!(
            "{GEMINI}/wires.py:4:7: t.companion judged: AskDriver is an entity in wires, a companion"
        )),
        "{out:?}"
    );
    assert!(out.stdout.contains(&format!("{GEMINI}/nodes/read.py:1:7")), "{out:?}");
    Ok(())
}

#[test]
fn companion_entity_the_family_base_holds_its_abstract_driver() -> Outcome {
    let project = world(
        "{entity: {allowed: [base]}}",
        &[
            (&format!("{CHAT}/gemini.py"), "class GeminiChatDriver: ...\n"),
            (&format!("{CHAT}/base.py"), "class TieredChatDriver: ...\n"),
        ],
    )?;
    assert!(passed(&project.check(&[])?));
    Ok(())
}

///// lone: a folder three levels down is one entity's package /////

#[test]
fn companion_lone_a_second_entity_at_the_last_level_is_found() -> Outcome {
    let project = world(
        "lone",
        &[
            (
                "src/pkg/providers/drivers/insurer/azs/issue/driver.py",
                "class AZSIssueDriver: ...\n",
            ),
            (
                "src/pkg/providers/drivers/insurer/azs/issue/car.py",
                "class AZSCarIssueDriver: ...\n",
            ),
            (
                "src/pkg/providers/drivers/insurer/azs/issue/moto/driver.py",
                "class AZSMotoIssueDriver: ...\n",
            ),
        ],
    )?;
    let out = project.check(&[])?;
    assert_eq!(out.code, 1, "{out:?}");
    assert!(
        out.stdout
            .contains("insurer/azs/issue/car.py:1:1: t.companion judged: car.py holds AZSCarIssueDriver"),
        "{out:?}"
    );
    assert!(out.stdout.contains("insurer/azs/issue/moto:1:1"), "{out:?}");
    Ok(())
}

#[test]
fn companion_lone_one_entity_with_its_companions_and_base_passes() -> Outcome {
    let project = world(
        "lone",
        &[
            (&format!("{GEMINI}/driver.py"), DRIVER),
            (&format!("{GEMINI}/wires.py"), "class AskWire: ...\n"),
            (&format!("{GEMINI}/base.py"), "class DecideDriver: ...\n"),
        ],
    )?;
    assert!(passed(&project.check(&[])?));
    Ok(())
}

///// vendor: a third-party class corrected by inheritance lives in vendor.py /////

const VENDOR: &str = "{vendor: {home: vendor, data: [models, wires]}}";
const GOOGLE: &str = "from langchain_google_genai import ChatGoogleGenerativeAI\n\n\nclass GoogleChat(ChatGoogleGenerativeAI):\n    def invoke(self) -> None: ...\n";

#[test]
fn companion_vendor_a_third_party_subclass_beside_the_drivers_is_found() -> Outcome {
    let project = world(
        VENDOR,
        &[
            (&format!("{CHAT}/gemini.py"), "class GeminiChatDriver: ...\n"),
            (&format!("{CHAT}/google.py"), GOOGLE),
        ],
    )?;
    venv(&project)?;
    let out = project.check(&[])?;
    assert_eq!(out.code, 1, "{out:?}");
    assert!(
        out.stdout.contains(&format!(
            "{CHAT}/google.py:4:7: t.companion judged: GoogleChat inherits langchain_google_genai.chat_models.ChatGoogleGenerativeAI, a third-party class"
        )),
        "{out:?}"
    );
    Ok(())
}

#[test]
fn companion_vendor_the_vendor_module_the_entity_data_and_the_standard_library_pass() -> Outcome {
    let project = world(
        VENDOR,
        &[
            (&format!("{CHAT}/vendor.py"), GOOGLE),
            (
                &format!("{CHAT}/gemini.py"),
                "from enum import StrEnum\n\nfrom langchain_google_genai import ChatGoogleGenerativeAI\n\n\nclass Mode(StrEnum): ...\n\n\nclass GeminiChatDriver(ChatGoogleGenerativeAI): ...\n",
            ),
            (
                &format!("{GEMINI}/wires.py"),
                "import msgspec\n\n\nclass AskWire(msgspec.Struct): ...\n",
            ),
            (
                &format!("{GEMINI}/driver.py"),
                "from pkg.base import Base\n\n\nclass GeminiDecideDriver(Base): ...\n",
            ),
            ("src/pkg/base.py", "class Base: ...\n"),
            (
                &format!("{CHAT}/archive.py"),
                "import msgspec\n\n\nclass FindGround(msgspec.Struct):\n    terms: str\n",
            ),
        ],
    )?;
    venv(&project)?;
    assert!(passed(&project.check(&[])?));
    Ok(())
}

#[test]
fn companion_vendor_a_base_that_does_not_resolve_proves_nothing() -> Outcome {
    let project = world(
        VENDOR,
        &[
            (&format!("{CHAT}/gemini.py"), "class GeminiChatDriver: ...\n"),
            (&format!("{CHAT}/google.py"), GOOGLE),
        ],
    )?;
    assert!(passed(&project.check(&[])?));
    Ok(())
}

///// single: a module holding an entity holds that one class /////

const STORE: &str = "src/pkg/providers/drivers/store/database";

#[test]
fn companion_single_a_handle_beside_its_driver_is_routed_to_handle() -> Outcome {
    let project = world(
        "single",
        &[
            (
                &format!("{STORE}/psycopg.py"),
                "class PsycopgTransaction: ...\n\n\nclass PsycopgDatabaseDriver:\n    def open(self):\n        return PsycopgTransaction()\n",
            ),
            (
                "src/pkg/providers/drivers/http/driver.py",
                "from pkg.base import Holding\n\n\nclass SignedHTTP: ...\n\n\nclass HTTPDriver(Holding[SignedHTTP]): ...\n",
            ),
        ],
    )?;
    let out = project.check(&[])?;
    assert_eq!(out.code, 1, "{out:?}");
    assert!(
        out.stdout.contains(&format!(
            "{STORE}/psycopg.py:1:7: t.companion judged: PsycopgTransaction beside PsycopgDatabaseDriver: it reads as the handle the entity hands out: handle.py"
        )),
        "{out:?}"
    );
    assert!(
        out.stdout.contains(
            "drivers/http/driver.py:4:7: t.companion judged: SignedHTTP beside HTTPDriver: it reads as the handle"
        ),
        "{out:?}"
    );
    Ok(())
}

#[test]
fn companion_single_a_vendored_class_a_wire_and_merged_drivers_are_routed() -> Outcome {
    let project = world(
        "single",
        &[
            (
                &format!("{CHAT}/google.py"),
                &format!("{GOOGLE}\n\nclass GoogleChatDriver: ...\n"),
            ),
            (
                &format!("{CHAT}/vertex.py"),
                "class AskWire: ...\n\n\nclass VertexChatDriver: ...\n",
            ),
            (
                "src/pkg/providers/drivers/archive/ground.py",
                "import msgspec\n\n\nclass FindGround(msgspec.Struct):\n    terms: str\n\n\nclass GroundArchiveDriver:\n    def find(self) -> FindGround:\n        return FindGround(terms=\"\")\n",
            ),
            (
                "src/pkg/providers/drivers/insurer/azs/issue.py",
                "class AZSIssueDriver: ...\n\n\nclass AZSCarIssueDriver(AZSIssueDriver): ...\n\n\nclass AZSMotoIssueDriver(AZSIssueDriver): ...\n",
            ),
        ],
    )?;
    venv(&project)?;
    let out = project.check(&[])?;
    assert_eq!(out.code, 1, "{out:?}");
    for line in [
        "chat/google.py:4:7: t.companion judged: GoogleChat beside GoogleChatDriver: it reads as a vendored class: vendor.py",
        "chat/vertex.py:1:7: t.companion judged: AskWire beside VertexChatDriver: it reads as a wire: wires.py",
        "archive/ground.py:4:7: t.companion judged: FindGround beside GroundArchiveDriver: it reads as a model: models.py",
        "azs/issue.py:1:7: t.companion judged: AZSIssueDriver beside AZSMotoIssueDriver: it reads as another entity",
        "azs/issue.py:4:7: t.companion judged: AZSCarIssueDriver beside AZSMotoIssueDriver",
    ] {
        assert!(out.stdout.contains(line), "{line}\n{out:?}");
    }
    Ok(())
}

#[test]
fn companion_single_one_class_per_module_and_companions_pass() -> Outcome {
    let project = world(
        "single",
        &[
            (
                &format!("{STORE}/psycopg/driver.py"),
                "class PsycopgDatabaseDriver: ...\n",
            ),
            (&format!("{STORE}/psycopg/handle.py"), "class PsycopgTransaction: ...\n"),
            (
                &format!("{STORE}/psycopg/models.py"),
                "class Row: ...\n\n\nclass Page: ...\n",
            ),
        ],
    )?;
    assert!(passed(&project.check(&[])?));
    Ok(())
}

///// a declared companion in a home is no module of the kind /////

#[test]
fn companion_a_profile_rule_does_not_judge_a_companion_in_its_home() -> Outcome {
    let project = Project::with_rules(
        "[\"src\"]",
        "- id: t.present
  message: holds one
  check: {engine: profile, kinds: [driver], aspect: present}
  fix: {safety: none, reason: x}
",
    )?;
    project.file("cat/profiles/p.yml", PROFILES)?;
    project.file("src/pkg/providers/drivers/http/auth.py", "class KeyAuth: ...\n")?;
    project.file("src/pkg/providers/drivers/http/handle.py", "class SignedHTTP: ...\n")?;
    project.file("src/pkg/providers/drivers/http/client.py", "class Signed: ...\n")?;
    let out = project.check(&[])?;
    assert_eq!(out.code, 1, "{out:?}");
    assert!(out.stdout.contains("drivers/http/client.py:1:1"), "{out:?}");
    assert!(
        !out.stdout.contains("auth.py") && !out.stdout.contains("handle.py"),
        "{out:?}"
    );
    Ok(())
}
