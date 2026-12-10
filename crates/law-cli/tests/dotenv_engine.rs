mod common;

use common::{Out, Outcome, Project, noun, passed};

const ROOTS: &str = "[\"src\"]";
const RULE: &str = "- id: t.dotenv\n  message: env\n  scope: {include: [\"src/*/infra/config/**/*.py\", \"src/*/infra/settings.py\"]}\n  check: {engine: dotenv}\n  fix: {safety: none, reason: x}\n";
const CONFIG: &str = "src/pkg/infra/config/infra.py";
const SETTINGS: &str = "class InfraSettings(BaseSettings):\n    APP_ENV: str = 'dev'\n    DECISION_MODEL_API_KEY: str | None = None\n    PORT: int\n";
const EXAMPLE: &str = ".env.example";

fn checked(files: &[(&str, &str)]) -> Result<Out, Box<dyn std::error::Error>> {
    let project = Project::with_rules(ROOTS, RULE)?;
    for (path, text) in files {
        project.file(path, text)?;
    }
    project.check(&[])
}

fn report(lines: &[(&str, &str)]) -> String {
    let body: Vec<String> = lines
        .iter()
        .map(|(at, message)| format!("{at}: t.dotenv env: {message}"))
        .collect();
    format!(
        "{}\n\nFound {} ({}, 0 warnings).\n",
        body.join("\n"),
        noun(lines.len(), "finding", "findings"),
        noun(lines.len(), "error", "errors"),
    )
}

#[test]
fn dotenv_keys_of_the_settings_under_a_section_pass() -> Outcome {
    let out = checked(&[
        (CONFIG, SETTINGS),
        (
            EXAMPLE,
            "##### APP #####\n### prose=ignored\nAPP_ENV=dev\n#DECISION_MODEL_API_KEY=\nPORT=1\n",
        ),
    ])?;
    assert!(passed(&out), "{out:?}");
    Ok(())
}

#[test]
fn dotenv_a_commented_key_naming_no_setting_is_found_with_the_nearest() -> Outcome {
    let out = checked(&[
        (CONFIG, SETTINGS),
        (EXAMPLE, "##### APP #####\nAPP_ENV=dev\n#DECISION_API_KEY=\n"),
    ])?;
    assert_eq!(
        out.stdout,
        report(&[(
            ".env.example:3:2",
            "`DECISION_API_KEY` names no setting; nearest: `DECISION_MODEL_API_KEY`"
        )])
    );
    assert_eq!((out.stderr.as_str(), out.code), ("", 1));
    Ok(())
}

#[test]
fn dotenv_a_key_with_no_near_setting_is_found_without_nearest() -> Outcome {
    let out = checked(&[(CONFIG, SETTINGS), (EXAMPLE, "##### APP #####\nZZZ_QQQ=1\n")])?;
    assert_eq!(
        out.stdout,
        report(&[(".env.example:2:1", "`ZZZ_QQQ` names no setting")])
    );
    Ok(())
}

#[test]
fn dotenv_a_key_before_any_section_is_found() -> Outcome {
    let out = checked(&[(CONFIG, SETTINGS), (EXAMPLE, "APP_ENV=dev\n##### APP #####\nPORT=1\n")])?;
    assert_eq!(
        out.stdout,
        report(&[(".env.example:1:1", "`APP_ENV` sits under no `##### NAME #####` section")])
    );
    Ok(())
}

#[test]
fn dotenv_a_foreign_section_spares_the_keys_it_holds() -> Outcome {
    let out = checked(&[
        (CONFIG, SETTINGS),
        (
            EXAMPLE,
            "##### APP #####\nPORT=1\n##### MARVIN TEST (foreign) #####\nPOSTGRES_PASSWORD=x\n##### BACK #####\nOTHER=1\n",
        ),
    ])?;
    assert_eq!(out.stdout, report(&[(".env.example:6:1", "`OTHER` names no setting")]));
    Ok(())
}

#[test]
fn dotenv_the_env_file_and_every_example_are_read() -> Outcome {
    let out = checked(&[
        (CONFIG, SETTINGS),
        (".env", "##### APP #####\nPORT=1\nBAD_ONE=2\n"),
        (".env.prod.example", "##### APP #####\nBAD_TWO=2\n"),
        (".env.local", "BAD_THREE=3\n"),
    ])?;
    assert_eq!(
        out.stdout,
        report(&[
            (".env:3:1", "`BAD_ONE` names no setting"),
            (".env.prod.example:2:1", "`BAD_TWO` names no setting"),
        ])
    );
    Ok(())
}

#[test]
fn dotenv_a_prefix_and_an_alias_name_the_environment() -> Outcome {
    let settings = "class DbSettings(BaseSettings):\n    model_config = SettingsConfigDict(env_prefix='DB_')\n    HOST: str = 'x'\n    TOKEN: str = Field('t', validation_alias='SECRET_TOKEN')\n";
    let out = checked(&[
        ("src/pkg/infra/settings.py", settings),
        (
            EXAMPLE,
            "##### DB #####\nDB_HOST=x\nSECRET_TOKEN=y\nHOST=z\nDB_TOKEN=q\n",
        ),
    ])?;
    assert_eq!(
        out.stdout,
        report(&[
            (".env.example:4:1", "`HOST` names no setting; nearest: `DB_HOST`"),
            (".env.example:5:1", "`DB_TOKEN` names no setting"),
        ])
    );
    Ok(())
}

#[test]
fn dotenv_a_project_without_settings_is_left_alone() -> Outcome {
    let out = checked(&[
        (
            "src/pkg/infra/config/plain.py",
            "class Tier(BaseModel):\n    NAME: str\n",
        ),
        (EXAMPLE, "ANYTHING=1\n"),
    ])?;
    assert!(passed(&out), "{out:?}");
    Ok(())
}
