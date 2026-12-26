//! Shared loader for the marked fenced examples in published documents.
//!
//! The documentation style guide requires every fenced example in a
//! user-facing document to be preceded immediately by a
//! `<!-- tested-example: <identifier> -->` marker comment and exercised by the
//! test suite from the shipped document text. This loader reads that shipped
//! text directly, so tests check the published examples rather than a copied
//! fixture. It rejects an unmarked fence, an unterminated fence, a marker with
//! no identifier, a duplicate identifier, and a marker that is not followed
//! immediately by a fence.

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

/// Returns whether a line opens or closes a fenced code block.
fn is_fence(trimmed: &str) -> bool { trimmed.starts_with("```") }

/// Returns whether a trimmed line is a closing fence of only backticks.
fn is_closing_fence(trimmed: &str) -> bool {
    trimmed.len() >= 3 && trimmed.bytes().all(|byte| byte == b'`')
}

/// Returns whether a trimmed line is a tested-example marker comment.
fn is_marker(trimmed: &str) -> bool { trimmed.starts_with(MARKER_PREFIX) }

/// Parses a marker line into its stable identifier.
fn marker_identifier(trimmed: &str) -> Result<String, &'static str> {
    let Some(rest) = trimmed.strip_prefix(MARKER_PREFIX) else {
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
    Ok(identifier.to_owned())
}

/// The lines between an opening fence at `fence_index` and its closing fence.
fn fence_body(
    lines: &[&str],
    fence_index: usize,
    identifier: &str,
) -> Result<(String, usize), String> {
    let mut body = Vec::new();
    let mut cursor = fence_index + 1;
    let closing = loop {
        let Some(line) = lines.get(cursor) else {
            return Err(format!(
                "line {}: unterminated fenced code block for `{identifier}`",
                fence_index + 1
            ));
        };
        if is_closing_fence(line.trim_start()) {
            break cursor;
        }
        body.push(*line);
        cursor += 1;
    };
    Ok((body.join("\n"), closing))
}

/// Reads the fence that follows the marker at `marker_index`.
fn marked_example(
    lines: &[&str],
    marker_index: usize,
    identifier: String,
) -> Result<(TestedExample, usize), String> {
    let fence_index = marker_index + 1;
    let Some(fence_line) = lines.get(fence_index).map(|line| line.trim_start()) else {
        return Err(format!(
            "line {}: marker `{identifier}` is not followed by a fenced code block",
            marker_index + 1
        ));
    };
    if !is_fence(fence_line) {
        return Err(format!(
            "line {}: marker `{identifier}` must be followed immediately by a fenced code block",
            marker_index + 1
        ));
    }
    let (body, closing) = fence_body(lines, fence_index, &identifier)?;
    let example = TestedExample {
        identifier,
        language: fence_line.trim_start_matches('`').trim().to_owned(),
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
    let lines: Vec<&str> = document.lines().collect();
    let mut examples = Vec::new();
    let mut seen = BTreeSet::new();
    let mut index = 0;
    while let Some(line) = lines.get(index) {
        let trimmed = line.trim_start();
        if is_fence(trimmed) {
            return Err(format!(
                "line {}: fenced code block has no tested-example marker",
                index + 1
            ));
        }
        if !is_marker(trimmed) {
            index += 1;
            continue;
        }
        let identifier =
            marker_identifier(trimmed).map_err(|reason| format!("line {}: {reason}", index + 1))?;
        if !seen.insert(identifier.clone()) {
            return Err(format!(
                "line {}: duplicate tested-example identifier `{identifier}`",
                index + 1
            ));
        }
        let (example, closing) = marked_example(&lines, index, identifier)?;
        examples.push(example);
        index = closing + 1;
    }
    Ok(examples)
}
