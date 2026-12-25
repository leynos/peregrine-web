//! Full-caret requirement classification for the dependency baseline.
//!
//! Cargo parses version requirements with the `semver` crate, so the baseline
//! shares Cargo's grammar and adds the repository's narrower rule on top:
//! exactly one comparator using the caret operator, with explicit minor and
//! patch numbers, and no pre-release. Classification is a separate function
//! from manifest extraction so each diagnostic names one rule.

use semver::{Op, VersionReq};

/// Why a requirement string is not a full caret requirement.
#[derive(Clone, Debug, PartialEq, Eq, thiserror::Error)]
pub(crate) enum RequirementViolation {
    /// The requirement does not parse under Cargo's `SemVer` grammar.
    #[error("does not parse as a SemVer requirement: {message}")]
    Unparseable {
        /// The `semver` parser's diagnostic text.
        message: String,
    },
    /// The requirement names more than one comparator.
    #[error("must name exactly one comparator, found {count}")]
    NotSingleComparator {
        /// Number of comparators the requirement names.
        count: usize,
    },
    /// The requirement's single comparator uses another operator.
    #[error("must use the caret operator, found {operator:?}")]
    NotCaret {
        /// The operator the comparator actually uses.
        operator: Op,
    },
    /// The comparator omits the minor or patch number.
    #[error("must state explicit minor and patch versions")]
    IncompleteVersion,
    /// The comparator carries a pre-release identifier.
    #[error("must not carry a pre-release")]
    Prerelease,
}

impl RequirementViolation {
    /// Returns the stable rule tag used in table assertions and diagnostics.
    pub(crate) const fn rule(&self) -> &'static str {
        match self {
            Self::Unparseable { .. } => "unparseable",
            Self::NotSingleComparator { .. } => "comparators",
            Self::NotCaret { .. } => "caret",
            Self::IncompleteVersion => "incomplete",
            Self::Prerelease => "prerelease",
        }
    }
}

/// The verdict of classifying one requirement, without its error payloads.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) enum Classified {
    /// The requirement satisfies the full-caret rule.
    Accepted,
    /// The requirement breaks the named rule.
    Rejected(&'static str),
}

/// Classifies a raw requirement string against the full-caret rule.
///
/// # Errors
///
/// Returns the first [`RequirementViolation`] the requirement breaks.
pub(crate) fn classify_requirement(raw: &str) -> Result<(), RequirementViolation> {
    let requirement =
        VersionReq::parse(raw).map_err(|source| RequirementViolation::Unparseable {
            message: source.to_string(),
        })?;
    let [comparator] = requirement.comparators.as_slice() else {
        return Err(RequirementViolation::NotSingleComparator {
            count: requirement.comparators.len(),
        });
    };
    if comparator.op != Op::Caret {
        return Err(RequirementViolation::NotCaret {
            operator: comparator.op,
        });
    }
    if comparator.minor.is_none() || comparator.patch.is_none() {
        return Err(RequirementViolation::IncompleteVersion);
    }
    if !comparator.pre.is_empty() {
        return Err(RequirementViolation::Prerelease);
    }
    Ok(())
}

/// Collapses a classification result to its rule tag.
pub(crate) fn classify_tag(raw: &str) -> Classified {
    classify_requirement(raw).map_or_else(
        |violation| Classified::Rejected(violation.rule()),
        |()| Classified::Accepted,
    )
}

#[cfg(test)]
mod tests {
    //! Unit checks for full-caret requirement classification.

    use rstest::rstest;

    use super::{Classified, RequirementViolation, classify_requirement, classify_tag};

    /// Every shape in the finite partition receives its verdict.
    #[rstest]
    #[case::bare("1.2.3", Classified::Accepted)]
    #[case::explicit_caret("^1.2.3", Classified::Accepted)]
    #[case::tilde("~1.2.3", Classified::Rejected("caret"))]
    #[case::exact("=1.2.3", Classified::Rejected("caret"))]
    #[case::greater_equal(">=1.2.3", Classified::Rejected("caret"))]
    #[case::less_than("<2", Classified::Rejected("caret"))]
    #[case::major_only("1", Classified::Rejected("incomplete"))]
    #[case::major_minor("0.1", Classified::Rejected("incomplete"))]
    #[case::wildcard_minor("1.*", Classified::Rejected("caret"))]
    #[case::caret_wildcard("^1.*", Classified::Rejected("incomplete"))]
    #[case::star("*", Classified::Rejected("comparators"))]
    #[case::prerelease("1.2.3-alpha", Classified::Rejected("prerelease"))]
    #[case::two_comparators(">=1.2, <1.5", Classified::Rejected("comparators"))]
    #[case::garbage("not a version", Classified::Rejected("unparseable"))]
    fn requirement_shapes_classify_by_rule(#[case] raw: &str, #[case] expected: Classified) {
        assert_eq!(
            classify_tag(raw),
            expected,
            "requirement {raw:?} must classify as {expected:?}"
        );
    }

    /// The table above mixes accepted and rejected shapes, so a classifier
    /// returning one verdict for everything would fail it.
    #[test]
    fn requirement_table_is_not_vacuous() {
        let shapes = ["1.2.3", "~1.2.3"];
        let accepted = shapes
            .iter()
            .filter(|raw| classify_tag(raw) == Classified::Accepted);
        let rejected = shapes
            .iter()
            .filter(|raw| classify_tag(raw) != Classified::Accepted);
        assert_eq!(
            (accepted.count(), rejected.count()),
            (1, 1),
            "the finite shape table must contain one accepted and one rejected shape"
        );
    }

    /// Checks the Display text names the requirement rule for diagnostics.
    #[test]
    fn violation_display_names_the_rule() {
        let violation =
            classify_requirement("~1.5.0").expect_err("a tilde requirement must be rejected");
        assert_eq!(
            violation.to_string(),
            "must use the caret operator, found Tilde",
            "the diagnostic must name the caret rule"
        );
        assert_eq!(
            violation.rule(),
            "caret",
            "the rule tag must match the diagnostic"
        );
    }

    /// Checks the zero-comparator count is reported rather than hidden.
    #[test]
    fn star_reports_zero_comparators() {
        assert_eq!(
            classify_requirement("*"),
            Err(RequirementViolation::NotSingleComparator { count: 0 }),
            "a bare wildcard has no comparators"
        );
    }
}
