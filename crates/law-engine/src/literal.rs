use std::ops::Range;
use std::path::{Path, PathBuf};

use ast_grep_language::{LanguageExt, SupportLang};

use crate::source::Syntax;

const STRING: &str = "string";
const START: &str = "string_start";
const CONTENT: &str = "string_content";
const END: &str = "string_end";
const STATEMENT: &str = "expression_statement";
const PAIR: &str = "pair";
const KEY: &str = "key";
const VALUE: &str = "value";
const QUOTES: [char; 2] = ['"', '\''];
const PREFIXES: &str = "rRuU";
const DOT: char = '.';
const SLASH: char = '/';
const PYTHON: &str = ".py";

/// A string literal that is nothing but a dotted name of identifiers, the way `mocker.patch("pkg.mod.X")` writes a
/// module: where its text sits, and what it says. Byte strings, f-strings, strings with an escape, docstrings and
/// bare string statements are not names, whatever they spell. When it is the value of a dictionary entry whose key is
/// a plain string, that key — the shape of a lazy-export table, `{"Name": "pkg.mod"}`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct Literal {
    pub(crate) path: PathBuf,
    pub(crate) bytes: Range<usize>,
    pub(crate) value: String,
    pub(crate) key: Option<String>,
}

impl Literal {
    fn identifier(segment: &str) -> bool {
        let mut letters = segment.chars();
        letters
            .next()
            .is_some_and(|first| first.is_alphabetic() || first == '_')
            && letters.all(|letter| letter.is_alphanumeric() || letter == '_')
    }

    fn dotted(value: &str) -> bool {
        value.contains(DOT) && value.split(DOT).all(Self::identifier)
    }

    fn plain(start: &Syntax<'_>) -> bool {
        let text = start.text();
        text.split(QUOTES)
            .next()
            .is_some_and(|prefix| prefix.chars().all(|letter| PREFIXES.contains(letter)))
    }

    /// The text of a plain string with no escape, no prefix other than the harmless ones and no interpolation.
    fn contents<'t>(node: &Syntax<'t>) -> Option<Syntax<'t>> {
        let mut content = None;
        for child in node.children() {
            match &*child.kind() {
                START if Self::plain(&child) => {}
                END => {}
                CONTENT if content.is_none() => content = Some(child),
                _ => return None,
            }
        }
        content
    }

    /// The key of the dictionary entry the node is the value of, when it is a plain string.
    fn keyed(node: &Syntax<'_>) -> Option<String> {
        let pair = node.parent().filter(|above| above.kind() == PAIR)?;
        pair.field(VALUE).filter(|value| value.range() == node.range())?;
        let key = pair.field(KEY).filter(|key| key.kind() == STRING)?;
        Self::contents(&key).map(|content| content.text().into_owned())
    }

    /// A module's path, slashed: segments of identifiers, the last a `.py` file, at least one folder before it.
    fn slashed(value: &str) -> bool {
        value.strip_suffix(PYTHON).is_some_and(|stem| {
            stem.contains(SLASH)
                && stem
                    .split(SLASH)
                    .all(|segment| segment.split(DOT).all(Self::identifier))
        })
    }

    fn of(path: &Path, node: &Syntax<'_>, shaped: fn(&str) -> bool) -> Option<Self> {
        if node.parent().is_some_and(|above| above.kind() == STATEMENT) {
            return None;
        }
        let content = Self::contents(node)?;
        let value = content.text().into_owned();
        shaped(&value).then(|| Self {
            path: path.to_owned(),
            bytes: content.range(),
            value,
            key: Self::keyed(node),
        })
    }

    fn shaped(path: &Path, text: &str, shaped: fn(&str) -> bool) -> Vec<Self> {
        let tree = SupportLang::Python.ast_grep(text);
        tree.root()
            .dfs()
            .filter(|node| node.kind() == STRING)
            .filter_map(|node| Self::of(path, &node, shaped))
            .collect()
    }

    /// The dotted-name literals of one Python file.
    pub(crate) fn all(path: &Path, text: &str) -> Vec<Self> {
        Self::shaped(path, text, Self::dotted)
    }

    /// The literals of one Python file that are a module's slashed path, `"pkg/a/b.py"`.
    pub(crate) fn paths(path: &Path, text: &str) -> Vec<Self> {
        Self::shaped(path, text, Self::slashed)
    }
}
