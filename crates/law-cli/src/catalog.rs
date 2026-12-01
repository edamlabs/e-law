use std::collections::BTreeMap;

use law_config::{Source, load};
use law_engine::Run;
use law_model::Catalogue;
use serde_json::json;

use crate::builtin::{Builtin, NAMES};
use crate::cli::{CatalogArgs, CatalogCommand};
use crate::exit::Exit;
use crate::installed::Installed;

const SET: &str = "set";
const NONE: &str = "none";

impl CatalogArgs {
    fn loaded(&self, sources: &[Source]) -> Result<Vec<Catalogue>, Exit> {
        let opened = self.project.open(sources)?;
        Ok(opened.loaded.catalogues)
    }

    fn list(&self) -> Result<(), Exit> {
        let cwd = std::env::current_dir().map_err(|error| Exit::faults([error]))?;
        let root = self.project.open(&[]).map_or(cwd, |opened| opened.root().to_owned());
        let installed = Installed::discover(&root);
        let builtins: Vec<Catalogue> = NAMES
            .iter()
            .filter_map(|name| {
                let project = law_config::Project {
                    root: root.clone(),
                    path: root.clone(),
                    config: law_config::Config {
                        catalog: vec![Source::Builtin((*name).to_owned())],
                        ..law_config::Config::default()
                    },
                };
                load(&project, &Builtin::resolve).ok()?.catalogues.into_iter().next()
            })
            .collect();
        let rows: Vec<(String, String, String, String)> = builtins
            .iter()
            .map(|catalog| {
                (
                    catalog.name.clone(),
                    catalog.version.clone(),
                    "built-in".to_owned(),
                    "-".to_owned(),
                )
            })
            .chain(installed.0.iter().map(|found| {
                (
                    found.name.clone(),
                    format!("{} {}", found.dist, found.version),
                    found.place.word().to_owned(),
                    found.dir.display().to_string(),
                )
            }))
            .collect();
        Exit::emit(|out| match self.output_format {
            law_report::Format::Text => rows.iter().try_for_each(|(name, version, place, dir)| {
                writeln!(out, "{name:<12} {version:<24} {place:<17} {dir}")
            }),
            law_report::Format::Json => {
                let all: Vec<_> = rows
                    .iter()
                    .map(|(name, version, place, dir)| json!({"name": name, "version": version, "origin": place, "path": dir}))
                    .collect();
                serde_json::to_writer_pretty(&mut *out, &all)?;
                writeln!(out)
            }
        })
    }

    fn show(&self, name: &str) -> Result<(), Exit> {
        let catalogs = self.loaded(&[Source::from(name.to_owned())])?;
        Exit::emit(|out| {
            catalogs.iter().try_for_each(|catalog| {
                let mut by: BTreeMap<String, usize> = BTreeMap::new();
                catalog.rules.iter().for_each(|rule| {
                    let sets: Vec<&str> = rule
                        .tags
                        .iter()
                        .filter(|(key, _)| *key == SET)
                        .flat_map(|(_, values)| values)
                        .collect();
                    if sets.is_empty() {
                        *by.entry(NONE.to_owned()).or_default() += 1;
                    }
                    for set in sets {
                        *by.entry(set.to_owned()).or_default() += 1;
                    }
                });
                let kinds: Vec<&str> = catalog.profiles.iter().map(|profile| profile.kind.as_str()).collect();
                let sets: Vec<String> = by.iter().map(|(set, count)| format!("{set} {count}")).collect();
                writeln!(out, "{} {}", catalog.name, catalog.version)?;
                writeln!(out, "  rules     {}", catalog.rules.len())?;
                writeln!(out, "  by set    {}", sets.join(", "))?;
                writeln!(out, "  profiles  {}", kinds.join(", "))?;
                writeln!(out, "  prose     {}", catalog.prose.len())
            })
        })
    }

    fn verify(&self) -> Result<(), Exit> {
        let catalogs = self.loaded(&[])?;
        let stamps = catalogs
            .iter()
            .map(|catalog| Run::stamp(catalog).map_err(|fault| Exit::faults([fault])))
            .collect::<Result<Vec<_>, _>>()?;
        Exit::emit(|out| {
            stamps
                .iter()
                .try_for_each(|stamp| writeln!(out, "{} {} {}", stamp.name, stamp.version, stamp.digest))
        })
    }

    /// The catalogs: those it can load (`list`), one's contents (`show`), the configuration's, loaded and stamped
    /// (`verify`).
    #[must_use]
    pub fn run(&self) -> Exit {
        let done = match &self.command {
            CatalogCommand::List => self.list(),
            CatalogCommand::Show { name } => self.show(name),
            CatalogCommand::Verify => self.verify(),
        };
        done.map_or_else(|exit| exit, |()| Exit::Clean)
    }
}
