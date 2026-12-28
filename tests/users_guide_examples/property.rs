//! Generated documents checked against the shared tested-example loader.
//!
//! The loader parses arbitrary Markdown, so a fixed table cannot cover its
//! input space. This property assembles documents from prose lines, valid
//! marked examples with backtick or tilde fences and opener widths of three to
//! five, and one optional malformed trailing block: an unmarked fence, an
//! unterminated fence, a duplicate identifier, or a marker without an
//! identifier. For every generated document it asserts that the loader either
//! returns exactly the expected identifiers, languages, bodies, and fence
//! lines, or reports the diagnostic its malformed block requires.

use proptest::prelude::*;

use super::tested_examples::load_marked_examples;

/// A fence delimiter a generated block can use.
#[derive(Clone, Copy, Debug)]
enum Delimiter {
    /// A backtick fence.
    Backtick,
    /// A tilde fence.
    Tilde,
}

impl Delimiter {
    /// Returns the delimiter character as text.
    const fn as_str(self) -> &'static str {
        match self {
            Self::Backtick => "`",
            Self::Tilde => "~",
        }
    }

    /// Returns the other delimiter.
    const fn other(self) -> Self {
        match self {
            Self::Backtick => Self::Tilde,
            Self::Tilde => Self::Backtick,
        }
    }
}

/// A generated marked example that must load.
#[derive(Clone, Debug)]
struct ValidBlock {
    /// Stable identifier the marker carries.
    identifier: String,
    /// Delimiter of the opening and closing fences.
    delimiter: Delimiter,
    /// Width of the opening fence.
    width: usize,
    /// Width of the closing fence, at least the opening width.
    closer_width: usize,
    /// Lines inside the fence.
    body: Vec<String>,
    /// Prose lines preceding the marker.
    prose: Vec<String>,
}

/// The shape of one valid block before its identifier is assigned.
#[derive(Clone, Debug)]
struct BlockSpec {
    /// Delimiter of the block's fences.
    delimiter: Delimiter,
    /// Width of the block's opening fence.
    width: usize,
    /// Extra delimiter characters in the closing fence.
    extra_closer: usize,
    /// Prose lines preceding the marker.
    prose: Vec<String>,
    /// Lines inside the fence.
    body: Vec<String>,
}

/// The malformed block that ends a generated document.
#[derive(Clone, Debug)]
enum Malformed {
    /// A fence with no preceding marker.
    Unmarked {
        /// Delimiter of the unmarked fence.
        delimiter: Delimiter,
        /// Width of the unmarked fence.
        width: usize,
    },
    /// A marked opener with no qualifying closing line.
    Unterminated {
        /// Delimiter of the opening fence.
        delimiter: Delimiter,
        /// Width of the opening fence.
        width: usize,
        /// Why the following line cannot close the opener.
        closer: Closer,
    },
    /// A marker repeating an identifier already loaded.
    Duplicate {
        /// The repeated identifier.
        identifier: String,
    },
    /// A marker whose identifier is missing.
    MissingIdentifier {
        /// Delimiter of the fence after the empty marker.
        delimiter: Delimiter,
        /// Width of the fence after the empty marker.
        width: usize,
    },
}

/// A closing line that cannot close the generated opener.
#[derive(Clone, Copy, Debug)]
enum Closer {
    /// Same delimiter, one character narrower than the opener.
    Narrower,
    /// The other delimiter at the opener's width.
    OtherDelimiter,
    /// No closing line at all.
    Absent,
}

/// One generated document and the blocks it contains.
#[derive(Clone, Debug)]
struct Scenario {
    /// Valid marked examples at the start of the document.
    blocks: Vec<ValidBlock>,
    /// Malformed block after the valid examples, when present.
    malformed: Option<Malformed>,
    /// Prose lines between the valid examples and the malformed block.
    trailing_prose: Vec<String>,
}

/// One example a generated document must load.
#[derive(Clone, Debug)]
struct ExpectedExample {
    /// The marker identifier.
    identifier: String,
    /// The language tag after the opening fence.
    language: String,
    /// The fence body.
    body: String,
    /// One-based line number of the opening fence.
    line: usize,
}

/// The outcome loading a generated document must produce.
enum Expected {
    /// The document loads these examples.
    Loaded(Vec<ExpectedExample>),
    /// The document is rejected with a message containing this text.
    Rejected(&'static str),
}

/// Generates a backtick or tilde delimiter.
fn delimiter() -> impl Strategy<Value = Delimiter> {
    prop_oneof![Just(Delimiter::Backtick), Just(Delimiter::Tilde)]
}

/// Generates one non-empty prose line.
fn prose_line() -> impl Strategy<Value = String> {
    "[a-z][a-z ]{0,12}".prop_map(|line| line.trim_end().to_owned())
}

/// Generates one fence body line, which may be blank.
fn body_line() -> impl Strategy<Value = String> {
    "[a-z ]{0,12}".prop_map(|line| line.trim_end().to_owned())
}

/// Generates the shape of one valid marked block.
fn block_spec() -> impl Strategy<Value = BlockSpec> {
    (
        delimiter(),
        3usize..=5,
        0usize..=2,
        prop::collection::vec(prose_line(), 0..=2),
        prop::collection::vec(body_line(), 0..=2),
    )
        .prop_map(|(delimiter, width, extra_closer, prose, body)| BlockSpec {
            delimiter,
            width,
            extra_closer,
            prose,
            body,
        })
}

/// Generates between `min` and `max` valid blocks with unique identifiers.
fn blocks(min: usize, max: usize) -> impl Strategy<Value = Vec<ValidBlock>> {
    prop::collection::vec(block_spec(), min..=max).prop_map(|specs| {
        specs
            .into_iter()
            .enumerate()
            .map(|(index, spec)| ValidBlock {
                identifier: format!("example-{index}"),
                delimiter: spec.delimiter,
                width: spec.width,
                closer_width: spec.width + spec.extra_closer,
                body: spec.body,
                prose: spec.prose,
            })
            .collect()
    })
}

/// Generates a closing line that cannot qualify for a three-to-five opener.
fn closer() -> impl Strategy<Value = Closer> {
    prop_oneof![
        Just(Closer::Narrower),
        Just(Closer::OtherDelimiter),
        Just(Closer::Absent),
    ]
}

/// Generates one malformed trailing block.
fn malformed() -> impl Strategy<Value = Malformed> {
    prop_oneof![
        (delimiter(), 3usize..=5)
            .prop_map(|(delimiter, width)| Malformed::Unmarked { delimiter, width }),
        (delimiter(), 3usize..=5, closer()).prop_map(|(delimiter, width, closer)| {
            Malformed::Unterminated {
                delimiter,
                width,
                closer,
            }
        }),
        Just(Malformed::Duplicate {
            identifier: "example-0".to_owned(),
        }),
        (delimiter(), 3usize..=5)
            .prop_map(|(delimiter, width)| { Malformed::MissingIdentifier { delimiter, width } }),
    ]
}

/// Generates a valid document or a document ending in one malformed block.
fn scenario() -> impl Strategy<Value = Scenario> {
    prop_oneof![
        (blocks(1, 4), prop::collection::vec(prose_line(), 0..=1)).prop_map(
            |(blocks, trailing_prose)| Scenario {
                blocks,
                malformed: None,
                trailing_prose,
            }
        ),
        (
            blocks(1, 3),
            malformed(),
            prop::collection::vec(prose_line(), 0..=1)
        )
            .prop_map(|(blocks, malformed, trailing_prose)| Scenario {
                blocks,
                malformed: Some(malformed),
                trailing_prose,
            }),
    ]
}

/// Renders a scenario as Markdown and computes the expected loader outcome.
fn render(scenario: &Scenario) -> (String, Expected) {
    let mut lines: Vec<String> = Vec::new();
    let mut expected = Vec::new();
    for block in &scenario.blocks {
        lines.extend(block.prose.iter().cloned());
        lines.push(format!("<!-- tested-example: {} -->", block.identifier));
        lines.push(format!(
            "{}sh",
            block.delimiter.as_str().repeat(block.width)
        ));
        let line = lines.len();
        lines.extend(block.body.iter().cloned());
        lines.push(block.delimiter.as_str().repeat(block.closer_width));
        expected.push(ExpectedExample {
            identifier: block.identifier.clone(),
            language: "sh".to_owned(),
            body: block.body.join("\n"),
            line,
        });
    }
    lines.extend(scenario.trailing_prose.iter().cloned());
    let outcome = render_malformed(scenario.malformed.as_ref(), &mut lines, expected);
    (lines.join("\n") + "\n", outcome)
}

/// Appends the malformed block, when present, and returns the expected outcome.
fn render_malformed(
    malformed: Option<&Malformed>,
    lines: &mut Vec<String>,
    expected: Vec<ExpectedExample>,
) -> Expected {
    let Some(trailing) = malformed else {
        return Expected::Loaded(expected);
    };
    match trailing {
        Malformed::Unmarked { delimiter, width } => {
            lines.push(delimiter.as_str().repeat(*width));
            lines.push("prose".to_owned());
            lines.push(delimiter.as_str().repeat(*width));
            Expected::Rejected("fenced code block has no tested-example marker")
        }
        Malformed::Unterminated {
            delimiter,
            width,
            closer,
        } => {
            lines.push("<!-- tested-example: trailing -->".to_owned());
            lines.push(format!("{}sh", delimiter.as_str().repeat(*width)));
            lines.push("prose".to_owned());
            match closer {
                Closer::Narrower => {
                    lines.push(delimiter.as_str().repeat(width.saturating_sub(1)));
                }
                Closer::OtherDelimiter => lines.push(delimiter.other().as_str().repeat(*width)),
                Closer::Absent => {}
            }
            Expected::Rejected("unterminated fenced code block")
        }
        Malformed::Duplicate { identifier } => {
            lines.push(format!("<!-- tested-example: {identifier} -->"));
            lines.push("```sh".to_owned());
            lines.push("prose".to_owned());
            lines.push("```".to_owned());
            Expected::Rejected("duplicate tested-example identifier")
        }
        Malformed::MissingIdentifier { delimiter, width } => {
            lines.push("<!-- tested-example: -->".to_owned());
            lines.push(format!("{}sh", delimiter.as_str().repeat(*width)));
            lines.push("```".to_owned());
            Expected::Rejected("tested-example marker is missing its identifier")
        }
    }
}

proptest! {
    #![proptest_config(ProptestConfig { cases: 256, ..ProptestConfig::default() })]

    /// Loading a generated document yields exactly the expected outcome.
    #[test]
    fn generated_documents_load_or_fail_as_their_blocks_require(scenario in scenario(), quoted in any::<bool>()) {
        let (rendered, outcome) = render(&scenario);
        let document = if quoted {
            rendered.lines().map(|line| format!("> {line}")).collect::<Vec<_>>().join("\n")
        } else {
            rendered
        };
        match outcome {
            Expected::Loaded(examples) => {
                let loaded = load_marked_examples(&document).map_err(|message| {
                    TestCaseError::fail(format!(
                        "document must load, got {message:?}:\n{document}"
                    ))
                })?;
                prop_assert_eq!(
                    loaded.len(),
                    examples.len(),
                    "example count for document:\n{}",
                    document
                );
                for (actual, wanted) in loaded.iter().zip(examples.iter()) {
                    prop_assert_eq!(
                        &actual.identifier,
                        &wanted.identifier,
                        "identifier for document:\n{}",
                        document
                    );
                    prop_assert_eq!(
                        &actual.language,
                        &wanted.language,
                        "language for document:\n{}",
                        document
                    );
                    prop_assert_eq!(
                        &actual.body,
                        &wanted.body,
                        "body for document:\n{}",
                        document
                    );
                    prop_assert_eq!(
                        actual.line,
                        wanted.line,
                        "fence line for document:\n{}",
                        document
                    );
                }
            }
            Expected::Rejected(needle) => {
                let Err(message) = load_marked_examples(&document) else {
                    return Err(TestCaseError::fail(format!(
                        "document must be rejected with {needle:?}:\n{document}"
                    )));
                };
                prop_assert!(
                    message.contains(needle),
                    "expected {needle:?}, got {message:?} for document:\n{}",
                    document
                );
            }
        }
    }
}
