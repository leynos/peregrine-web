//! Post-conditions for the demonstration's outcome table.
//!
//! The composition root builds the table; this module owns the checks that
//! decide whether the table is trustworthy. Keeping them separate keeps the
//! root's wiring readable and lets the integration tests exercise each failing
//! path against the same production functions the executable uses.

use std::collections::BTreeMap;

use super::{ArmOutcome, DemonstrationError, OutcomeRow};

/// Checks that every arm produced the same outcome for one case.
pub(crate) fn check_agreement(
    case: &'static str,
    observed: &[(&'static str, ArmOutcome)],
) -> Result<(), DemonstrationError> {
    let mut arms = observed.iter();
    let Some((first, expected)) = arms.next() else {
        return Ok(());
    };
    for (arm, outcome) in arms {
        if outcome != expected {
            let (expected_status, expected_body) = expected.cells();
            let (observed_status, observed_body) = outcome.cells();
            return Err(DemonstrationError::Disagreement {
                case,
                first,
                expected: format!("{expected_status} {expected_body}"),
                second: arm,
                observed: format!("{observed_status} {observed_body}"),
            });
        }
    }
    Ok(())
}

/// Checks that the demonstration produced a complete, successful outcome table.
///
/// Each case must have one row per arm, and no invocation may have failed. The
/// rendered row is used in the diagnostic so a failure names the case and arm
/// that produced it.
pub(crate) fn validate_rows(rows: &[OutcomeRow]) -> Result<(), DemonstrationError> {
    check_no_failures(rows)?;
    check_arm_counts(rows)
}

/// Checks that no invocation recorded a failure.
fn check_no_failures(rows: &[OutcomeRow]) -> Result<(), DemonstrationError> {
    let failed = rows
        .iter()
        .find(|row| matches!(row.outcome(), ArmOutcome::Failed(_)));
    if let Some(row) = failed {
        return Err(DemonstrationError::InvalidTable {
            message: format!(
                "the demonstration recorded a failed invocation: {}",
                row.render()
            ),
        });
    }
    Ok(())
}

/// Checks that every case has one row per arm.
fn check_arm_counts(rows: &[OutcomeRow]) -> Result<(), DemonstrationError> {
    let mut arms_per_case: BTreeMap<&'static str, Vec<&'static str>> = BTreeMap::new();
    for row in rows {
        arms_per_case.entry(row.case()).or_default().push(row.arm());
    }
    for (case, arms) in &arms_per_case {
        if arms.len() != 3 {
            return Err(DemonstrationError::InvalidTable {
                message: format!("case {case} produced {} rows, expected 3", arms.len()),
            });
        }
    }
    Ok(())
}
