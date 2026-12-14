use std::borrow::Cow;
use std::collections::BTreeMap;
use std::io::{self, Write};

use law_model::{Glob, Kind, Overrides, Profile};
use law_report::Format;
use serde_json::{Value, json};

use crate::cli::ProfileArgs;
use crate::exit::Exit;
use crate::project::Opened;

const DEFAULT: &str = "default";
const PROJECT: &str = "project";
const LIST: &str = ", ";
const NONE: &str = "none";

/// One kind's profile as a project runs it: the catalogue's, tuned by the project's overrides, each entry with where
/// it comes from.
struct Effective<'a> {
    profile: Cow<'a, Profile>,
    overrides: Option<&'a Overrides>,
}

impl Effective<'_> {
    fn from(project: bool) -> &'static str {
        if project { PROJECT } else { DEFAULT }
    }

    /// A list the project only extends: the default's entries, then the project's that the default lacks.
    fn extended<'b>(default: &'b [String], added: Option<&'b [String]>) -> Vec<(&'b str, &'static str)> {
        let added = added.unwrap_or_default();
        default
            .iter()
            .map(|name| (name.as_str(), DEFAULT))
            .chain(
                added
                    .iter()
                    .filter(|name| !default.contains(name))
                    .map(|name| (name.as_str(), PROJECT)),
            )
            .collect()
    }

    fn categories(&self) -> Vec<(&str, &'static str)> {
        Self::extended(
            &self.profile.categories,
            self.overrides.map(|over| over.categories.as_slice()),
        )
    }

    fn companions(&self) -> Vec<(&str, &'static str)> {
        Self::extended(
            &self.profile.companions,
            self.overrides.map(|over| over.companions.as_slice()),
        )
    }

    fn shared(&self) -> Vec<(&str, &'static str)> {
        Self::extended(&self.profile.shared, self.overrides.map(|over| over.shared.as_slice()))
    }

    /// The `line` a project names stands in place of the profile's.
    fn line(&self) -> (Vec<&str>, &'static str) {
        match self.overrides.filter(|over| !over.line.is_empty()) {
            Some(over) => (over.line.iter().map(String::as_str).collect(), PROJECT),
            None => (self.profile.line.iter().map(String::as_str).collect(), DEFAULT),
        }
    }

    fn thresholds(&self) -> Vec<(&str, u32, &'static str)> {
        self.profile
            .thresholds
            .iter()
            .map(|(name, number)| {
                let over = self.overrides.and_then(|over| over.thresholds.get(name));
                (name.as_str(), *over.unwrap_or(number), Self::from(over.is_some()))
            })
            .collect()
    }

    fn json(&self) -> Value {
        let entries = |list: Vec<(&str, &str)>| -> Vec<Value> {
            list.into_iter()
                .map(|(name, from)| json!({"name": name, "from": from}))
                .collect()
        };
        let (line, from) = self.line();
        let thresholds: BTreeMap<&str, Value> = self
            .thresholds()
            .into_iter()
            .map(|(name, value, from)| (name, json!({"value": value, "from": from})))
            .collect();
        json!({
            "kind": self.profile.kind.as_str(),
            "home": self.profile.home.iter().map(Glob::as_str).collect::<Vec<_>>(),
            "suffix": self.profile.suffix,
            "base": self.profile.base,
            "shared": entries(self.shared()),
            "categories": entries(self.categories()),
            "companions": entries(self.companions()),
            "line": {"values": line, "from": from},
            "thresholds": thresholds,
        })
    }

    /// Entries grouped by where they come from: `a, b (default) · c (project)`.
    fn grouped(list: &[(&str, &'static str)]) -> String {
        let group = |from: &str| -> Option<String> {
            let names: Vec<&str> = list
                .iter()
                .filter(|(_, origin)| *origin == from)
                .map(|(name, _)| *name)
                .collect();
            (!names.is_empty()).then(|| format!("{} ({from})", names.join(LIST)))
        };
        let groups: Vec<String> = [group(DEFAULT), group(PROJECT)].into_iter().flatten().collect();
        if groups.is_empty() {
            NONE.to_owned()
        } else {
            groups.join(" · ")
        }
    }

    fn text(&self, out: &mut dyn Write) -> io::Result<()> {
        let profile = &self.profile;
        let home: Vec<&str> = profile.home.iter().map(Glob::as_str).collect();
        let (line, from) = self.line();
        let thresholds: Vec<String> = self
            .thresholds()
            .iter()
            .map(|(name, value, from)| format!("{name} {value} ({from})"))
            .collect();
        writeln!(out, "{}", profile.kind.as_str())?;
        writeln!(out, "  home        {}", home.join(LIST))?;
        writeln!(out, "  suffix      {}", profile.suffix.as_deref().unwrap_or(NONE))?;
        writeln!(out, "  base        {}", profile.base.as_deref().unwrap_or(NONE))?;
        writeln!(out, "  categories  {}", Self::grouped(&self.categories()))?;
        writeln!(out, "  companions  {}", Self::grouped(&self.companions()))?;
        writeln!(out, "  shared      {}", Self::grouped(&self.shared()))?;
        match line.as_slice() {
            [] => writeln!(out, "  line        {NONE}")?,
            _ => writeln!(out, "  line        {} ({from})", line.join(LIST))?,
        }
        match thresholds.as_slice() {
            [] => writeln!(out, "  thresholds  {NONE}"),
            _ => writeln!(out, "  thresholds  {}", thresholds.join(LIST)),
        }
    }
}

impl ProfileArgs {
    /// The profiles of the catalogues, the later layer's in place of an earlier one of the same kind, each with the
    /// project's overrides; only the kinds asked, when any is.
    fn effective<'a>(&self, opened: &'a Opened) -> Vec<Effective<'a>> {
        let overrides = &opened.loaded.project.config.profiles;
        let mut profiles: BTreeMap<&Kind, Cow<'a, Profile>> = opened
            .loaded
            .catalogues
            .iter()
            .flat_map(|catalogue| &catalogue.profiles)
            .map(|profile| (&profile.kind, Cow::Borrowed(profile)))
            .collect();
        // ### A kind the project declares: its lists are all the project's, so the bare kind stands as the default.
        let own: Vec<(&Kind, Cow<'a, Profile>)> = overrides
            .iter()
            .filter(|(kind, _)| !profiles.contains_key(kind))
            .map(|(kind, over)| {
                let bare = Overrides {
                    categories: Vec::new(),
                    companions: Vec::new(),
                    shared: Vec::new(),
                    ..over.clone()
                };
                (kind, Cow::Owned(bare.declared(kind.clone())))
            })
            .collect();
        profiles.extend(own);
        profiles
            .into_values()
            .filter(|profile| self.kinds.is_empty() || self.kinds.contains(&profile.kind))
            .map(|profile| Effective {
                overrides: overrides.get(&profile.kind),
                profile,
            })
            .collect()
    }

    fn shown(&self) -> Result<Exit, Exit> {
        let opened = self.project.open(&self.catalogues)?;
        let effective = self.effective(&opened);
        let unknown: Vec<String> = self
            .kinds
            .iter()
            .filter(|kind| !effective.iter().any(|one| &one.profile.kind == *kind))
            .map(|kind| format!("no profile declares kind `{}`", kind.as_str()))
            .collect();
        if !unknown.is_empty() {
            return Err(Exit::faults(unknown));
        }
        Exit::emit(|out| match self.output_format {
            Format::Text => effective.iter().enumerate().try_for_each(|(at, one)| {
                if at > 0 {
                    writeln!(out)?;
                }
                one.text(out)
            }),
            Format::Json => {
                let all: Vec<Value> = effective.iter().map(Effective::json).collect();
                serde_json::to_writer_pretty(&mut *out, &all)?;
                writeln!(out)
            }
        })?;
        Ok(Exit::Clean)
    }

    /// The effective profiles printed, each entry with whether it comes from the catalogue's default or the project.
    #[must_use]
    pub fn run(&self) -> Exit {
        self.shown().unwrap_or_else(|exit| exit)
    }
}
