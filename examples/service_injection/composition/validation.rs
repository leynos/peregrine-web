//! Post-conditions for the demonstration's outcome table.
//!
//! The composition root builds the table; this module owns the checks that
//! decide whether the table is trustworthy. Keeping them separate keeps the
//! root's wiring readable and lets the integration tests exercise each failing
//! path against the same production functions the executable uses.

use std::collections::BTreeMap;

use super::{ArmOutcome, CASES, DemonstrationError, OutcomeRow};

/// The arms every demonstrated case must have exactly one row for.
const ARMS: [&str; 3] = ["G", "H", "E"];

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
    check_case_coverage(rows)?;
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

/// Checks that every case has exactly one row for each expected arm.
fn check_arm_counts(rows: &[OutcomeRow]) -> Result<(), DemonstrationError> {
    for case in CASES {
        let seen = count_arms(rows, case.name);
        check_expected_arms(case.name, &seen)?;
        check_no_unknown_arms(case.name, &seen)?;
    }
    Ok(())
}

/// Counts the rows each arm contributes for one case.
fn count_arms(rows: &[OutcomeRow], case: &'static str) -> BTreeMap<&'static str, usize> {
    let mut seen = BTreeMap::new();
    for row in rows.iter().filter(|row| row.case() == case) {
        *seen.entry(row.arm()).or_insert(0) += 1;
    }
    seen
}

/// Checks that every expected arm has exactly one row.
fn check_expected_arms(
    case: &'static str,
    seen: &BTreeMap<&'static str, usize>,
) -> Result<(), DemonstrationError> {
    for arm in ARMS {
        let count = seen.get(arm).copied().unwrap_or(0);
        if count != 1 {
            return Err(DemonstrationError::InvalidTable {
                message: arm_count_message(case, arm, count),
            });
        }
    }
    Ok(())
}

/// Describes a wrong row count for one arm.
fn arm_count_message(case: &str, arm: &str, count: usize) -> String {
    if count == 0 {
        format!("case {case} is missing the {arm} arm")
    } else {
        format!("case {case} has {count} rows for arm {arm}, expected 1")
    }
}

/// Checks that no row names an arm outside the demonstrated set.
fn check_no_unknown_arms(
    case: &'static str,
    seen: &BTreeMap<&'static str, usize>,
) -> Result<(), DemonstrationError> {
    let Some(arm) = seen.keys().find(|arm| !ARMS.contains(arm)) else {
        return Ok(());
    };
    Err(DemonstrationError::InvalidTable {
        message: format!("case {case} has a row for unknown arm {arm}"),
    })
}

/// Checks that the table covers exactly the demonstrated cases.
fn check_case_coverage(rows: &[OutcomeRow]) -> Result<(), DemonstrationError> {
    check_no_missing_cases(rows)?;
    check_no_unknown_cases(rows)
}

/// Checks that every demonstrated case has at least one row.
fn check_no_missing_cases(rows: &[OutcomeRow]) -> Result<(), DemonstrationError> {
    for case in CASES {
        if !rows.iter().any(|row| row.case() == case.name) {
            return Err(DemonstrationError::InvalidTable {
                message: format!("case {} is missing from the table", case.name),
            });
        }
    }
    Ok(())
}

/// Checks that no row names a case outside the demonstrated set.
fn check_no_unknown_cases(rows: &[OutcomeRow]) -> Result<(), DemonstrationError> {
    let Some(row) = rows
        .iter()
        .find(|row| !CASES.iter().any(|case| case.name == row.case()))
    else {
        return Ok(());
    };
    Err(DemonstrationError::InvalidTable {
        message: format!("case {} is not part of the demonstration", row.case()),
    })
}
