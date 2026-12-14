mod common;

use common::{Outcome, Project};

type Fault = Box<dyn std::error::Error>;
type Files<'a> = &'a [(&'a str, &'a str)];

const MANIFEST: &str = "name = \"own\"\nversion = \"0.1.0\"\ndescription = \"the project's own kinds\"\n";
const PREDICTOR: &str = "- kind: predictor
  home: [\"src/*/logic/predictors/**/*.py\"]
  suffix: Predictor
";
const SHARED: &str = "  shared: [models, bank]\n";
const PIECE: &str = "- kind: piece
  home: [\"src/*/logic/state/channels/**/*.py\"]
  base: Piece
";
const FAMILY: Files<'static> = &[
    ("src/pkg/logic/predictors/models.py", "class Datum: ...\n"),
    ("src/pkg/logic/predictors/bank.py", "class Phrase: ...\n"),
    (
        "src/pkg/logic/predictors/city.py",
        "from pkg.logic.predictors.bank import Phrase\nfrom pkg.logic.predictors.models import Datum\n\n\nclass CityPredictor: ...\n",
    ),
    (
        "src/pkg/logic/predictors/birth.py",
        "from pkg.logic.predictors.bank import Phrase\nfrom pkg.logic.predictors.models import Datum\n\n\nclass BirthPredictor: ...\n",
    ),
];
const CHANNELS: Files<'static> = &[
    ("src/pkg/logic/state/base.py", "class Piece: ...\n"),
    ("src/pkg/logic/state/held.py", "class HeldState: ...\n"),
    (
        "src/pkg/logic/state/channels/sale/choice.py",
        "from pkg.logic.state.base import Piece\n\n\nclass Choice(Piece): ...\n",
    ),
];
const PLAIN: &str = "src/pkg/logic/state/channels/sale/choice.py";

/// A project on the eager catalog and one of its own declaring `kinds`, holding `files`.
fn world(kinds: &str, files: Files<'_>) -> Result<Project, Fault> {
    let project = Project::new()?;
    project.config("roots = [\"src\"]\ncatalogues = [\"eager\", \"own/\"]\n")?;
    project.file("own/catalog.toml", MANIFEST)?;
    project.file("own/profiles/kinds.yml", kinds)?;
    files
        .iter()
        .try_for_each(|(path, text)| project.file(path, text).map(drop))?;
    Ok(project)
}

/// The paths a rule reports, in order.
fn flagged(project: &Project, id: &str) -> Result<Vec<String>, Fault> {
    let report = project.json(&["--select", id])?;
    Ok(report["findings"]
        .as_array()
        .ok_or("no findings")?
        .iter()
        .filter_map(|finding| finding["path"].as_str().map(str::to_owned))
        .collect())
}

#[test]
fn kinds_shared_absent_keeps_entity_sibling_strict() -> Outcome {
    let project = world(PREDICTOR, FAMILY)?;
    assert_eq!(
        flagged(&project, "natures.entity-sibling")?,
        ["src/pkg/logic/predictors/bank.py", "src/pkg/logic/predictors/models.py"]
    );
    Ok(())
}

#[test]
fn kinds_shared_admits_the_family_companions() -> Outcome {
    let project = world(&format!("{PREDICTOR}{SHARED}"), FAMILY)?;
    assert_eq!(flagged(&project, "natures.entity-sibling")?, Vec::<String>::new());
    Ok(())
}

#[test]
fn kinds_shared_admits_only_its_stems() -> Outcome {
    let project = world(&format!("{PREDICTOR}  shared: [bank]\n"), FAMILY)?;
    assert_eq!(
        flagged(&project, "natures.entity-sibling")?,
        ["src/pkg/logic/predictors/models.py"]
    );
    Ok(())
}

#[test]
fn kinds_shared_stays_in_the_kind_home() -> Outcome {
    let moved: Vec<(String, String)> = FAMILY
        .iter()
        .map(|(path, text)| {
            let swap = |text: &str| text.replace("predictors", "guessers").replace("Predictor", "Guesser");
            (swap(path), swap(text))
        })
        .collect();
    let files: Vec<(&str, &str)> = moved
        .iter()
        .map(|(path, text)| (path.as_str(), text.as_str()))
        .collect();
    let project = world(&format!("{PREDICTOR}{SHARED}"), &files)?;
    assert_eq!(
        flagged(&project, "natures.entity-sibling")?,
        ["src/pkg/logic/guessers/bank.py", "src/pkg/logic/guessers/models.py"]
    );
    Ok(())
}

#[test]
fn kinds_without_base_leave_a_folder_of_pieces_a_drawer() -> Outcome {
    let project = world(PREDICTOR, CHANNELS)?;
    assert_eq!(
        flagged(&project, "natures.entity-companion")?,
        ["src/pkg/logic/state/channels"]
    );
    Ok(())
}

#[test]
fn kinds_base_names_the_entities_of_its_home() -> Outcome {
    let project = world(PIECE, CHANNELS)?;
    assert_eq!(flagged(&project, "natures.entity-companion")?, Vec::<String>::new());
    Ok(())
}

#[test]
fn kinds_base_names_no_class_that_does_not_write_it() -> Outcome {
    let files: Vec<(&str, &str)> = CHANNELS
        .iter()
        .map(|(path, text)| match *path {
            PLAIN => (*path, "class Choice: ...\n"),
            _ => (*path, *text),
        })
        .collect();
    let project = world(PIECE, &files)?;
    assert_eq!(
        flagged(&project, "natures.entity-companion")?,
        ["src/pkg/logic/state/channels"]
    );
    Ok(())
}

#[test]
fn kinds_base_reads_a_dotted_name_as_written() -> Outcome {
    let dotted = "- kind: piece
  home: [\"src/*/logic/state/channels/**/*.py\"]
  base: pkg.logic.state.base.Piece
";
    let project = world(dotted, CHANNELS)?;
    assert_eq!(flagged(&project, "natures.entity-companion")?, Vec::<String>::new());
    let elsewhere = "- kind: piece
  home: [\"src/*/logic/state/channels/**/*.py\"]
  base: other.Piece
";
    let project = world(elsewhere, CHANNELS)?;
    assert_eq!(
        flagged(&project, "natures.entity-companion")?,
        ["src/pkg/logic/state/channels"]
    );
    Ok(())
}

#[test]
fn kinds_base_names_the_entities_a_profile_rule_judges() -> Outcome {
    let project = world(&format!("{PIECE}  methods: [run]\n"), CHANNELS)?;
    project.file(
        "own/rules/r.yml",
        "- id: own.piece-run\n  message: a piece runs\n  check: {engine: profile, kinds: [piece], aspect: methods}\n  fix: {safety: none, reason: x}\n",
    )?;
    project.file(
        "src/pkg/logic/state/channels/sale/route.py",
        "from pkg.logic.state.base import Piece\n\n\nclass Pick: ...\n\n\nclass Route(Piece):\n    def run(self) -> None: ...\n",
    )?;
    assert_eq!(flagged(&project, "own.piece-run")?, [PLAIN]);
    Ok(())
}

#[test]
fn kinds_profile_shows_base_and_shared() -> Outcome {
    let project = world(&format!("{PREDICTOR}{SHARED}{PIECE}"), &[])?;
    let out = project.run(&["profile", "predictor", "piece"])?;
    assert_eq!(out.code, 0, "{}", out.stderr);
    assert!(
        out.stdout.contains("  shared      models, bank (default)\n"),
        "{}",
        out.stdout
    );
    assert!(out.stdout.contains("  base        Piece\n"), "{}", out.stdout);
    let json = project.run(&["profile", "piece", "--output-format", "json"])?;
    let all: Vec<serde_json::Value> = serde_json::from_str(&json.stdout)?;
    assert_eq!(all[0]["base"], "Piece");
    Ok(())
}

///// declared by the project: `[profiles.<kind>]` in its configuration /////

const DECLARED_PREDICTOR: &str = "[profiles.predictor]
home = [\"src/*/logic/predictors/**/*.py\"]
suffix = \"Predictor\"
";
const DECLARED_PIECE: &str = "[profiles.piece]
home = [\"src/*/logic/state/channels/**/*.py\"]
base = \"Piece\"
";

/// A project on the eager catalog alone, its own kinds declared in its configuration (`profiles`), holding `files`.
fn declared(profiles: &str, files: Files<'_>) -> Result<Project, Fault> {
    let project = Project::new()?;
    project.config(&format!("roots = [\"src\"]\ncatalogues = [\"eager\"]\n\n{profiles}"))?;
    files
        .iter()
        .try_for_each(|(path, text)| project.file(path, text).map(drop))?;
    Ok(project)
}

#[test]
fn kinds_declared_shared_admits_the_family_companions() -> Outcome {
    let strict = declared(DECLARED_PREDICTOR, FAMILY)?;
    assert_eq!(
        flagged(&strict, "natures.entity-sibling")?,
        ["src/pkg/logic/predictors/bank.py", "src/pkg/logic/predictors/models.py"]
    );
    let shared = declared(
        &format!("{DECLARED_PREDICTOR}shared = [\"models\", \"bank\"]\n"),
        FAMILY,
    )?;
    assert_eq!(flagged(&shared, "natures.entity-sibling")?, Vec::<String>::new());
    Ok(())
}

#[test]
fn kinds_declared_base_names_the_entities_of_its_home() -> Outcome {
    let bare = declared("", CHANNELS)?;
    assert_eq!(
        flagged(&bare, "natures.entity-companion")?,
        ["src/pkg/logic/state/channels"]
    );
    let piece = declared(DECLARED_PIECE, CHANNELS)?;
    assert_eq!(flagged(&piece, "natures.entity-companion")?, Vec::<String>::new());
    Ok(())
}

#[test]
fn kinds_declared_show_in_the_effective_profile() -> Outcome {
    let project = declared(
        &format!("{DECLARED_PREDICTOR}shared = [\"models\"]\n\n{DECLARED_PIECE}"),
        &[],
    )?;
    let out = project.run(&["profile", "predictor", "piece"])?;
    assert_eq!(out.code, 0, "{}", out.stderr);
    assert!(out.stdout.contains("  suffix      Predictor\n"), "{}", out.stdout);
    assert!(
        out.stdout.contains("  shared      models (project)\n"),
        "{}",
        out.stdout
    );
    assert!(
        out.stdout.contains("  home        src/*/logic/predictors/**/*.py\n"),
        "{}",
        out.stdout
    );
    assert!(out.stdout.contains("  base        Piece\n"), "{}", out.stdout);
    Ok(())
}

#[test]
fn kinds_declared_without_home_or_name_is_a_fault() -> Outcome {
    let cases = [
        (
            "[profiles.piece]\nbase = \"Piece\"\n",
            "profile `piece` declares a new kind with no `home`",
        ),
        (
            "[profiles.piece]\nhome = [\"src/**/*.py\"]\n",
            "profile `piece` declares a new kind with neither `suffix` nor `base`",
        ),
        (
            "[profiles.logic]\nhome = [\"src/**/*.py\"]\n",
            "profile `logic` redeclares `home` of a catalog's kind",
        ),
        (
            "[profiles.driver]\nsuffix = \"Client\"\n",
            "profile `driver` redeclares `suffix` of a catalog's kind",
        ),
    ];
    for (profiles, message) in cases {
        let out = declared(profiles, &[])?.check(&[])?;
        assert_eq!(out.code, 2, "{profiles}: {}", out.stdout);
        assert!(out.stderr.contains(message), "{profiles}: {}", out.stderr);
    }
    Ok(())
}
