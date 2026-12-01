use std::iter;

use crate::source::Syntax;

const NEWLINE: char = '\n';
const COMMENT: &str = "comment";

/// A text read by rows, 0-based as the parse counts them: where each starts and ends, and what it holds.
pub(crate) struct Lines<'a> {
    text: &'a str,
    starts: Vec<usize>,
}

impl<'a> Lines<'a> {
    /// The rows of a text.
    pub(crate) fn new(text: &'a str) -> Self {
        let starts = iter::once(0)
            .chain(text.match_indices(NEWLINE).map(|(at, _)| at + 1))
            .collect();
        Self { text, starts }
    }

    /// The byte a row starts at.
    pub(crate) fn start(&self, row: usize) -> usize {
        self.starts.get(row).copied().unwrap_or(self.text.len())
    }

    /// The byte a row ends at: its newline, or the end of the text.
    pub(crate) fn end(&self, row: usize) -> usize {
        self.starts.get(row + 1).map_or(self.text.len(), |next| next - 1)
    }

    /// A row's text, its newline left out.
    pub(crate) fn row(&self, row: usize) -> &'a str {
        self.text.get(self.start(row)..self.end(row)).unwrap_or_default()
    }

    /// The rows from one to another, both included, each kept by a test: the blank ones at either end dropped, a run
    /// of blank ones inside made one.
    pub(crate) fn block(&self, from: usize, to: usize, kept: impl Fn(&str) -> bool) -> String {
        let rows: Vec<&str> = (from..=to).map(|row| self.row(row)).filter(|text| kept(text)).collect();
        let blank = |text: &&str| text.trim().is_empty();
        let first = rows.iter().position(|text| !blank(text)).unwrap_or(rows.len());
        let last = rows.iter().rposition(|text| !blank(text)).map_or(first, |at| at + 1);
        rows[first..last.max(first)]
            .iter()
            .enumerate()
            .filter(|(at, text)| !blank(text) || !rows.get(first + at + 1).is_some_and(blank))
            .map(|(_, text)| *text)
            .collect::<Vec<_>>()
            .join("\n")
    }

    /// The row a node's last token that is no comment sits on: a comment the parse tucks at the end of a body belongs
    /// to what follows it.
    pub(crate) fn last(node: &Syntax<'_>) -> usize {
        node.dfs()
            .filter(|leaf| leaf.is_leaf() && leaf.kind() != COMMENT && !leaf.text().trim().is_empty())
            .map(|leaf| leaf.end_pos().line())
            .max()
            .unwrap_or_else(|| node.end_pos().line())
    }

    /// The row a node starts on, its decorators included.
    pub(crate) fn first(node: &Syntax<'_>) -> usize {
        node.start_pos().line()
    }
}
