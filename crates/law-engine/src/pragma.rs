use std::collections::{BTreeMap, BTreeSet};
use std::ops::Range;
use std::path::{Path, PathBuf};

use law_model::{Catalogue, Check, RuffSpec, Span, TySpec};

use crate::directive::Directive;
use crate::engine::{FileEngine, Sink};
use crate::ignore::Ignore;
use crate::noqa::Noqa;
use crate::source::{Source, Syntax};

const COMMENT: &str = "comment";
const IGNORE: &str = "ast-grep-ignore";
const LAW: &str = "law:";
const LAW_IGNORE: &str = "ignore";

/// The grammar a pragma is written in.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Form {
    /// `# law: ignore[a.b, c.d]`: e-law's own.
    Law,
    /// `# ast-grep-ignore: a.b, c.d`: the former form, still read, respelled by `--fix`.
    Grep,
    /// An external tool's own: `noqa`, `ty: ignore`, `tach-ignore`.
    Tool,
}

type Listed = Vec<(String, Range<usize>)>;

/// What one comment says, before it is placed.
struct Written {
    ids: BTreeSet<String>,
    any: bool,
    form: Form,
    listed: Listed,
    legacy: Option<Range<usize>>,
}

/// An inline pragma: where it sits and the rule ids it names.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Pragma {
    /// The file, from the project root.
    pub path: PathBuf,
    /// The comment.
    pub span: Span,
    /// The comment's text.
    pub text: String,
    /// The ids it names: as written in a `law: ignore` or `ast-grep-ignore`, the catalogue's rules for the codes of a `noqa` or the
    /// names of a `ty: ignore`, every tach rule for a `tach-ignore`; empty when it names none and so silences
    /// everything, as a bare `noqa` or `ty: ignore`.
    pub ids: BTreeSet<String>,
    /// Whether one licensed id licenses it whole: a `tach-ignore`, which names modules, never a rule.
    pub any: bool,
    /// The grammar it is written in.
    pub form: Form,
    /// The ids of a `law: ignore` or `ast-grep-ignore`, in the order written, each with its bytes of the file.
    pub listed: Vec<(String, Range<usize>)>,
    /// What an `ast-grep-ignore` respells: its bytes of the file, from the keyword to the end of its last id.
    pub legacy: Option<Range<usize>>,
    /// The line it silences, from 1: that of the statement it trails, else the next.
    pub anchor: u32,
    /// Whether it stands alone on the first line of the file, so it also covers what a whole file reports, at line 1.
    pub top: bool,
}

impl Pragma {
    /// Where an id is written, as bytes of the file: the whole id, never part of a longer one.
    #[must_use]
    pub fn locate(&self, id: &str) -> Option<Range<usize>> {
        self.listed
            .iter()
            .find(|(written, _)| written == id)
            .map(|(_, bytes)| bytes.clone())
    }

    /// Whether it silences findings at a line.
    #[must_use]
    pub fn covers(&self, line: u32) -> bool {
        line == self.anchor || (self.top && line == 1)
    }

    /// What respells an `ast-grep-ignore` as a `law: ignore`: the bytes to replace and the text, the ids as written.
    #[must_use]
    pub fn respelled(&self) -> Option<(Range<usize>, String)> {
        let ids: Vec<&str> = self.listed.iter().map(|(id, _)| id.as_str()).collect();
        self.legacy
            .clone()
            .filter(|_| self.form == Form::Grep && !ids.is_empty())
            .map(|bytes| (bytes, format!("{LAW} {LAW_IGNORE}[{}]", ids.join(", "))))
    }
}

/// The engine that finds every inline pragma, in every file, for the exceptions registry to license, report or honour:
/// `law: ignore` and the former `ast-grep-ignore` always, ruff's `noqa` when a ruff rule is loaded, ty's `ignore` when a ty rule is, tach's
/// `tach-ignore` when a tach rule is.
#[derive(Debug, Clone)]
pub struct PragmaEngine {
    codes: BTreeMap<String, BTreeSet<String>>,
    ruff: bool,
    ty: Vec<(Option<String>, String)>,
    tach: BTreeSet<String>,
}

impl PragmaEngine {
    fn first(text: &str) -> Option<&str> {
        text.find(char::is_alphabetic).map(|start| &text[start..])
    }

    /// The ids written in a run of text, each cut at a comma or a blank, with its offset in `base`.
    fn names(text: &str, base: usize, close: Option<char>) -> Listed {
        let end = close.and_then(|close| text.find(close)).unwrap_or(text.len());
        let mut at = 0;
        text[..end]
            .split(',')
            .filter_map(|part| {
                let start = at + part.len() - part.trim_start().len();
                at += part.len() + 1;
                part.split_whitespace()
                    .next()
                    .map(|id| (id.to_owned(), base + start..base + start + id.len()))
            })
            .collect()
    }

    /// An `ast-grep-ignore: a, b`: its ids, and the bytes from the keyword to the end of the last.
    fn grep(text: &str) -> Option<(Listed, Option<Range<usize>>)> {
        let rest = Self::first(text)?.strip_prefix(IGNORE)?;
        let keyword = text.len() - rest.len() - IGNORE.len();
        let after = rest.trim_start().strip_prefix(':');
        let base = after.map_or(0, |after| text.len() - after.len());
        let listed = after.map(|after| Self::names(after, base, None)).unwrap_or_default();
        let end = listed.last().map(|(_, bytes)| keyword..bytes.end);
        Some((listed, end))
    }

    /// A `law: ignore[a, b]`: its ids; none when it has no brackets, no id, or is prose (`ignored`).
    fn law(text: &str) -> Option<Listed> {
        let rest = Self::first(text)?
            .strip_prefix(LAW)?
            .trim_start()
            .strip_prefix(LAW_IGNORE)?;
        let named = rest.strip_prefix('[');
        let boundary = named.is_some()
            || rest
                .chars()
                .next()
                .is_none_or(|c| !(c.is_alphanumeric() || matches!(c, '_' | '-')));
        boundary.then(|| {
            named
                .map(|inner| Self::names(inner, text.len() - inner.len(), Some(']')))
                .unwrap_or_default()
        })
    }

    fn written(text: &str) -> Option<(Form, Listed, Option<Range<usize>>)> {
        Self::law(text)
            .map(|listed| (Form::Law, listed, None))
            .or_else(|| Self::grep(text).map(|(listed, legacy)| (Form::Grep, listed, legacy)))
    }

    fn noqa(&self, noqa: Noqa) -> Option<BTreeSet<String>> {
        match noqa {
            Noqa::All => self.ruff.then(BTreeSet::new),
            Noqa::Codes(codes) => {
                let ids: BTreeSet<String> = codes
                    .iter()
                    .filter_map(|code| self.codes.get(code))
                    .flatten()
                    .cloned()
                    .collect();
                (!ids.is_empty()).then_some(ids)
            }
        }
    }

    fn named(&self, name: &str) -> BTreeSet<String> {
        let own: BTreeSet<String> = self
            .ty
            .iter()
            .filter(|(rule, _)| rule.as_deref() == Some(name))
            .map(|(_, id)| id.clone())
            .collect();
        if own.is_empty() {
            self.ty
                .iter()
                .filter(|(rule, _)| rule.is_none())
                .map(|(_, id)| id.clone())
                .collect()
        } else {
            own
        }
    }

    fn ignore(&self, ignore: Ignore) -> Option<BTreeSet<String>> {
        match ignore {
            Ignore::All => (!self.ty.is_empty()).then(BTreeSet::new),
            Ignore::Names(names) => {
                let ids: BTreeSet<String> = names.iter().flat_map(|name| self.named(name)).collect();
                (!ids.is_empty()).then_some(ids)
            }
        }
    }

    fn pragmas(&self, text: &str) -> Vec<Written> {
        let own = Self::written(text).map(|(form, listed, legacy)| Written {
            ids: listed.iter().map(|(id, _)| id.clone()).collect(),
            any: false,
            form,
            listed,
            legacy,
        });
        let tool = |ids: BTreeSet<String>, any: bool| Written {
            ids,
            any,
            form: Form::Tool,
            listed: Vec::new(),
            legacy: None,
        };
        let noqa = Noqa::parse(text).into_iter().filter_map(|noqa| self.noqa(noqa));
        let ignore = Ignore::parse(text).into_iter().filter_map(|ignore| self.ignore(ignore));
        let named = noqa.chain(ignore).map(|ids| tool(ids, false));
        let tach = Directive::parse(text)
            .filter(|_| !self.tach.is_empty())
            .map(|_| tool(self.tach.clone(), true));
        own.into_iter().chain(named).chain(tach).collect()
    }

    /// The engine over the loaded catalogues: which rules each ruff code and each ty name belongs to, and the tach
    /// rules.
    #[must_use]
    pub fn new(catalogues: &[Catalogue]) -> Self {
        let rules = || catalogues.iter().flat_map(|catalogue| &catalogue.rules);
        let codes = rules().fold(BTreeMap::<String, BTreeSet<String>>::new(), |mut codes, rule| {
            if let Check::Ruff(RuffSpec { code, .. }) = &rule.check {
                codes
                    .entry(code.as_str().to_owned())
                    .or_default()
                    .insert(rule.id.as_str().to_owned());
            }
            codes
        });
        let ty = rules()
            .filter_map(|rule| match &rule.check {
                Check::Ty(TySpec { rule: name }) => Some((name.clone(), rule.id.as_str().to_owned())),
                _ => None,
            })
            .collect();
        let tach = rules()
            .filter(|rule| matches!(rule.check, Check::Tach(_)))
            .map(|rule| rule.id.as_str().to_owned())
            .collect();
        Self {
            ruff: !codes.is_empty(),
            codes,
            ty,
            tach,
        }
    }
}

impl FileEngine for PragmaEngine {
    fn admits(&self, _: &Path) -> bool {
        true
    }

    fn check(&self, source: &Source<'_>, sink: &mut Sink) {
        let root = source.root.root();
        let pragmas = root
            .dfs()
            .filter(|node: &Syntax<'_>| node.kind().contains(COMMENT))
            .flat_map(|node| {
                let span = Source::span(&node);
                let text = node.text().into_owned();
                let line = span.start.line;
                let trailed = node
                    .prev()
                    .filter(|prev| u32::try_from(prev.end_pos().line() + 1).is_ok_and(|end| end == line))
                    .and_then(|prev| u32::try_from(prev.start_pos().line() + 1).ok());
                let (anchor, top) = (trailed.unwrap_or(line + 1), trailed.is_none() && line == 1);
                let base = span.bytes.start;
                let shift = move |bytes: Range<usize>| base + bytes.start..base + bytes.end;
                self.pragmas(&text).into_iter().map(move |written| Pragma {
                    path: source.path.to_owned(),
                    span: span.clone(),
                    text: text.clone(),
                    ids: written.ids,
                    any: written.any,
                    form: written.form,
                    listed: written
                        .listed
                        .into_iter()
                        .map(|(id, bytes)| (id, shift(bytes)))
                        .collect(),
                    legacy: written.legacy.map(shift),
                    anchor,
                    top,
                })
            });
        sink.pragmas.extend(pragmas);
    }
}
