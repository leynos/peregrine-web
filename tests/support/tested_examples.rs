//! Shared loader for the marked fenced examples in published documents.
//!
//! The documentation style guide requires every fenced example in a
//! user-facing document to be preceded immediately by a
//! `<!-- tested-example: <identifier> -->` marker comment and exercised by the
//! test suite from the shipped document text. This loader reads that shipped
//! text directly, so tests check the published examples rather than a copied
//! fixture. It recognizes backtick and tilde fences, requires a closing fence
//! to use the opening delimiter at least as wide as the opener, and rejects an
//! unmarked fence, an unterminated fence, a marker with no identifier, a
//! duplicate identifier, and a marker that is not followed immediately by a
//! fence.

use std::collections::BTreeSet;

/// The comment prefix that opens a tested-example marker.
const MARKER_PREFIX: &str = "<!-- tested-example:";

/// The comment suffix that closes a tested-example marker.
const MARKER_SUFFIX: &str = "-->";

/// One fenced example loaded from a user-facing document.
#[derive(Clone, Debug)]
pub(crate) struct TestedExample {
    /// The stable identifier carried by the marker comment.
    pub(crate) identifier: String,
    /// The language tag following the opening fence.
    pub(crate) language: String,
    /// The example's lines joined with newlines, without the closing fence.
    pub(crate) body: String,
    /// The one-based line number of the opening fence.
    pub(crate) line: usize,
}

/// A stable identifier parsed from a tested-example marker.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
struct DocumentIdentifier(String);

impl DocumentIdentifier {
    /// Returns the identifier text.
    const fn as_str(&self) -> &str { self.0.as_str() }

    /// Consumes the identifier and returns its text.
    fn into_string(self) -> String { self.0 }
}

/// A published document split into lines for parsing.
struct Document<'a> {
    /// The document's lines without their line terminators.
    lines: Vec<&'a str>,
}

impl<'a> Document<'a> {
    /// Splits a document into lines.
    fn new(source: &'a str) -> Self {
        Self {
            lines: source.lines().collect(),
        }
    }

    /// Returns the line at `index` with its leading whitespace trimmed.
    fn line(&self, index: usize) -> Option<Line<'a>> {
        self.lines.get(index).map(|raw| Line {
            raw,
            trimmed: raw.trim_start(),
        })
    }
}

/// One document line with leading whitespace trimmed for marker checks.
#[derive(Clone, Copy)]
struct Line<'a> {
    /// The line as written in the document.
    raw: &'a str,
    /// The line without leading whitespace.
    trimmed: &'a str,
}

/// A fence delimiter run at the start of a line.
#[derive(Clone, Copy)]
struct FenceMarker {
    /// The delimiter character: a backtick or a tilde.
    delimiter: char,
    /// The number of delimiter characters in the run.
    width: usize,
    /// Number of quotation prefixes outside the opener.
    depth: usize,
}

impl Line<'_> {
    /// Strip exactly one quote marker, preserving indentation in code.
    fn unquote(self) -> Option<Self> {
        let rest = self.trimmed.strip_prefix('>')?;
        let raw = rest.strip_prefix([' ', '\t']).unwrap_or(rest);
        Some(Self {
            raw,
            trimmed: raw.trim_start(),
        })
    }

    /// Find a marker or fence inside consecutive block quotes.
    fn quoted_content(mut self) -> (Self, usize) {
        let mut depth = 0;
        while let Some(inner) = self.unquote() {
            self = inner;
            depth += 1;
        }
        (self, depth)
    }

    /// Remove only the surrounding quote, keeping body text such as `> out`.
    fn within_quote(self, depth: usize) -> Option<Self> {
        (0..depth).try_fold(self, |line, _| line.unquote())
    }

    /// Parses a leading backtick or tilde run of at least three characters.
    fn fence_marker(self) -> Option<FenceMarker> {
        let delimiter = self.trimmed.chars().next()?;
        if delimiter != '`' && delimiter != '~' {
            return None;
        }
        let width = self
            .trimmed
            .chars()
            .take_while(|value| *value == delimiter)
            .count();
        (width >= 3).then_some(FenceMarker {
            delimiter,
            width,
            depth: 0,
        })
    }

    /// Returns whether the line opens a fenced code block.
    fn is_fence(self) -> bool { self.fence_marker().is_some() }

    /// Reject containers outside examples, without treating quoted shell
    /// output inside an example as a closing fence.
    fn has_nested_fence(self) -> bool {
        let mut text = self.trimmed;
        while let Some(rest) = container_content(text) {
            text = rest.trim_start();
            if (Self {
                trimmed: text,
                ..self
            })
            .is_fence()
            {
                return true;
            }
        }
        false
    }

    /// Returns whether the line closes the fence opened by `opening`.
    fn is_closing_fence(self, opening: FenceMarker) -> bool {
        let indent = self.raw.len() - self.trimmed.len();
        if indent > 3 || self.raw.trim_start_matches(' ') != self.trimmed {
            return false;
        }
        self.fence_marker().is_some_and(|marker| {
            marker.delimiter == opening.delimiter
                && marker.width >= opening.width
                && self
                    .trimmed
                    .trim_start_matches(opening.delimiter)
                    .trim()
                    .is_empty()
        })
    }

    /// Returns whether the line is a tested-example marker comment.
    fn is_marker(self) -> bool { self.trimmed.starts_with(MARKER_PREFIX) }

    /// Parses the marker line into its stable identifier.
    fn marker_identifier(self) -> Result<DocumentIdentifier, &'static str> {
        let Some(rest) = self.trimmed.strip_prefix(MARKER_PREFIX) else {
            return Err("line is not a tested-example marker");
        };
        let Some(inner) = rest.strip_suffix(MARKER_SUFFIX) else {
            return Err("malformed tested-example marker: missing closing `-->`");
        };
        let identifier = inner.trim();
        if identifier.is_empty() {
            return Err("tested-example marker is missing its identifier");
        }
        if identifier.chars().any(char::is_whitespace) {
            return Err("tested-example identifier must not contain whitespace");
        }
        Ok(DocumentIdentifier(identifier.to_owned()))
    }

    /// Returns the language tag written after an opening fence.
    fn language(self, opening: FenceMarker) -> String {
        self.trimmed
            .trim_start_matches(opening.delimiter)
            .trim()
            .to_owned()
    }
}

/// Removes one quotation or list marker from a potential fence line.
fn container_content(text: &str) -> Option<&str> {
    if let Some(content) = text.strip_prefix('>') {
        return Some(content);
    }
    let rest = text.trim_start_matches(|c: char| c.is_ascii_digit());
    let content = if rest.len() == text.len() {
        rest.strip_prefix(['-', '+', '*'])?
    } else {
        rest.strip_prefix(['.', ')'])?
    };
    content.strip_prefix([' ', '\t'])
}

/// The lines between an opening fence at `fence_index` and its closing fence.
fn fence_body(
    document: &Document<'_>,
    fence_index: usize,
    opening: FenceMarker,
    identifier: &DocumentIdentifier,
) -> Result<(String, usize), String> {
    let mut body = Vec::new();
    let mut cursor = fence_index + 1;
    let closing = loop {
        let Some(line) = document
            .line(cursor)
            .and_then(|line| line.within_quote(opening.depth))
        else {
            return Err(format!(
                "line {}: unterminated fenced code block for `{}`",
                fence_index + 1,
                identifier.as_str()
            ));
        };
        if line.is_closing_fence(opening) {
            break cursor;
        }
        body.push(line.raw);
        cursor += 1;
    };
    Ok((body.join("\n"), closing))
}

/// Reads the fence that follows the marker at `marker_index`.
fn marked_example(
    document: &Document<'_>,
    marker_index: usize,
    depth: usize,
    identifier: DocumentIdentifier,
) -> Result<(TestedExample, usize), String> {
    let fence_index = marker_index + 1;
    let Some(line) = document
        .line(fence_index)
        .and_then(|line| line.within_quote(depth))
    else {
        return Err(format!(
            "line {}: marker `{}` is not followed by a fenced code block",
            marker_index + 1,
            identifier.as_str()
        ));
    };
    let Some(delimiter) = line.fence_marker() else {
        return Err(format!(
            "line {}: marker `{}` must be followed immediately by a fenced code block",
            marker_index + 1,
            identifier.as_str()
        ));
    };
    let opening = FenceMarker { depth, ..delimiter };
    let (body, closing) = fence_body(document, fence_index, opening, &identifier)?;
    let example = TestedExample {
        identifier: identifier.into_string(),
        language: line.language(opening),
        body,
        line: fence_index + 1,
    };
    Ok((example, closing))
}

/// Loads every marked fenced example from a published document.
///
/// # Errors
///
/// Returns a message naming the line and the violated rule when the document
/// contains an unmarked fence, an unterminated fence, a marker without an
/// identifier, a duplicate identifier, or a marker not followed immediately by
/// a fence.
pub(crate) fn load_marked_examples(document: &str) -> Result<Vec<TestedExample>, String> {
    let source = Document::new(document);
    let mut examples = Vec::new();
    let mut seen = BTreeSet::new();
    let mut index = 0;
    while let Some(raw_line) = source.line(index) {
        let (line, depth) = raw_line.quoted_content();
        if line.has_nested_fence() {
            return Err(format!(
                "line {}: nested fenced code block is unsupported",
                index + 1
            ));
        }
        if line.is_fence() {
            return Err(format!(
                "line {}: fenced code block has no tested-example marker",
                index + 1
            ));
        }
        if !line.is_marker() {
            index += 1;
            continue;
        }
        let identifier = line
            .marker_identifier()
            .map_err(|reason| format!("line {}: {reason}", index + 1))?;
        if !seen.insert(identifier.clone()) {
            return Err(format!(
                "line {}: duplicate tested-example identifier `{}`",
                index + 1,
                identifier.as_str()
            ));
        }
        let (example, closing) = marked_example(&source, index, depth, identifier)?;
        examples.push(example);
        index = closing + 1;
    }
    Ok(examples)
}
