//! Acceptance and rejection cases for the shared tested-example loader.
//!
//! These cases pin the document rules the loader enforces on published
//! examples: both backtick and tilde fences are recognized, a closing fence
//! must use the opening delimiter with at least its width, and unmarked,
//! unterminated, missing-identifier, unclosed-marker, unpaired-marker, and
//! duplicate-identifier documents are refused.

use super::tested_examples::load_marked_examples;

/// The loader refuses every malformed document the style guide names.
#[test]
fn the_loader_rejects_unmarked_unterminated_missing_and_duplicate_markers() {
    let cases = [
        ("> ```sh\n> echo hello\n> ```\n", "no tested-example marker"),
        (">> ~~~sh\n>> hello\n>> ~~~\n", "no tested-example marker"),
        (
            "> <!-- tested-example: one -->\n> ~~~sh\n> hi\n~~~\n",
            "unterminated fenced code block",
        ),
        (
            "- > ~~~sh\n  > hello\n  > ~~~\n",
            "nested fenced code block",
        ),
        ("1. ```sh\n   hello\n   ```\n", "nested fenced code block"),
        ("```sh\necho hi\n```\n", "no tested-example marker"),
        ("~~~sh\necho hi\n~~~\n", "no tested-example marker"),
        (
            "<!-- tested-example: one -->\n```sh\necho hi\n",
            "unterminated fenced code block",
        ),
        (
            "<!-- tested-example: one -->\n````sh\necho hi\n```\n",
            "unterminated fenced code block",
        ),
        (
            "<!-- tested-example: one -->\n~~~sh\necho hi\n```\n",
            "unterminated fenced code block",
        ),
        (
            "<!-- tested-example: -->\n```sh\necho hi\n```\n",
            "missing its identifier",
        ),
        (
            "<!-- tested-example: one -->\n```sh\na\n```\n<!-- tested-example: one \
             -->\n```sh\nb\n```\n",
            "duplicate tested-example identifier",
        ),
        (
            "<!-- tested-example: one\n```sh\na\n```\n",
            "missing closing `-->`",
        ),
        (
            "<!-- tested-example: one -->\ntext\n",
            "followed immediately by a fenced",
        ),
    ];
    for (document, expected) in cases {
        let message =
            load_marked_examples(document).expect_err("malformed document must be rejected");
        assert!(
            message.contains(expected),
            "the loader must reject `{document:?}` with {expected:?}, got {message:?}"
        );
    }
    let loaded = load_marked_examples("<!-- tested-example: one -->\n```sh\necho hi\n```\n")
        .expect("a well-formed document loads");
    assert_eq!(loaded.len(), 1, "one marker yields one example");
    let first = loaded.first().expect("the loaded example must be present");
    assert_eq!(first.identifier, "one", "the identifier is retained");
    assert_eq!(first.language, "sh", "the language tag is retained");
    assert_eq!(first.body, "echo hi", "the fence body is loaded");
    assert_eq!(first.line, 2, "the opening fence line is recorded");
}

/// Tilde fences and closing runs at least as wide as the opener are accepted.
#[test]
fn the_loader_accepts_tilde_fences_and_matching_wider_closers() {
    for document in [
        "<!-- tested-example: one -->\n~~~sh\necho hi\n~~~\n",
        "<!-- tested-example: two -->\n````sh\necho hi\n````\n",
        "<!-- tested-example: three -->\n~~~sh\necho hi\n~~~~\n",
    ] {
        let loaded = load_marked_examples(document).expect("a valid marked fence loads");
        let example = loaded.first().expect("one marked fence yields one example");
        assert_eq!(
            example.language, "sh",
            "the delimiter is stripped from the language"
        );
        assert_eq!(
            example.body, "echo hi",
            "the fence body is loaded without the closer"
        );
    }
}

/// An indented delimiter remains literal content inside its container.
#[rstest::rstest]
#[case("")]
#[case("> ")]
#[case("> > ")]
fn indented_delimiters_are_body_lines(#[case] prefix: &str) {
    let source = [
        "<!-- tested-example: sample -->",
        "````sh",
        "    ````",
        "```",
        "> output",
        "   ````",
    ]
    .map(|line| format!("{prefix}{line}"))
    .join("\n");
    let examples = load_marked_examples(&source).expect("marked example must load");
    assert_eq!(examples.len(), 1, "the document contains one example");
    let example = examples.first().expect("one example must be present");
    assert_eq!(
        example.body, "    ````\n```\n> output",
        "only the final delimiter closes the example"
    );
    assert_eq!(
        example.language, "sh",
        "quote prefixes must not affect the language"
    );
}
