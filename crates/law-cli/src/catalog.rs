use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};

use law_config::{Source, TRACKED, catalogue};
use law_engine::Run;
use law_model::Catalogue;
use serde_json::json;

use crate::cli::{CatalogArgs, CatalogCommand, ProjectArgs};
use crate::exit::Exit;

const SET: &str = "set";
const NONE: &str = "none";
const MANIFESTS: [&str; 2] = ["catalog.toml", "catalogue.toml"];
const UNREAD: &str = "-";

impl CatalogArgs {
    fn loaded(&self, sources: &[Source]) -> Result<Vec<Catalogue>, Exit> {
        let opened = self.project.open(sources)?;
        Ok(opened.loaded.catalogues)
    }

    /// The catalog directories below `dir`: those holding a manifest, not searched any deeper.
    fn tracked(dir: &Path) -> Vec<PathBuf> {
        let mut found = Vec::new();
        let mut pending = vec![dir.to_owned()];
        while let Some(current) = pending.pop() {
            if MANIFESTS.iter().any(|manifest| current.join(manifest).is_file()) {
                found.push(current);
            } else {
                pending.extend(
                    fs::read_dir(&current)
                        .into_iter()
                        .flatten()
                        .flatten()
                        .map(|entry| entry.path())
                        .filter(|path| path.is_dir()),
                );
            }
        }
        found.sort();
        found
    }

    fn list(&self) -> Result<(), Exit> {
        let cwd = std::env::current_dir().map_err(|error| Exit::faults([error]))?;
        let root = ProjectArgs::project(&cwd, self.project.config.as_deref(), &[]).map_or(cwd, |project| project.root);
        let base = root.join(TRACKED);
        let rows: Vec<(String, String, String)> = Self::tracked(&base)
            .iter()
            .filter_map(|dir| {
                let name = dir.strip_prefix(&base).ok()?.display().to_string();
                let version = catalogue(dir).map_or_else(|_| UNREAD.to_owned(), |catalog| catalog.version);
                Some((name, version, dir.strip_prefix(&root).ok()?.display().to_string()))
            })
            .collect();
        Exit::emit(|out| match self.output_format {
            law_report::Format::Text => rows
                .iter()
                .try_for_each(|(name, version, dir)| writeln!(out, "{name:<12} {version:<8} {dir}")),
            law_report::Format::Json => {
                let all: Vec<_> = rows
                    .iter()
                    .map(|(name, version, dir)| json!({"name": name, "version": version, "path": dir}))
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
