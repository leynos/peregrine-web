//! Runnable service-injection specimen.
//!
//! The example builds all three resource arms and invokes every named case. It
//! is silent on success: `demonstrate` returns the observed rows and an error
//! when the arms disagree. Run it with
//! `cargo run --example service_injection`.
//!
//! This is an experiment, not a framework API. See
//! `docs/service-injection-experiment.md`.

mod application;
mod composition;
mod http_adapter;
mod outbound;

use std::{collections::BTreeMap, error::Error};

/// Checks that no invocation recorded a failure.
fn check_no_failures(rows: &[composition::OutcomeRow]) -> Result<(), Box<dyn Error>> {
    let failed = rows
        .iter()
        .find(|row| matches!(row.outcome(), composition::ArmOutcome::Failed(_)));
    if let Some(row) = failed {
        return Err(format!(
            "the demonstration recorded a failed invocation: {}",
            row.render()
        )
        .into());
    }
    Ok(())
}

/// Checks that every case has one row per arm.
fn check_arm_counts(rows: &[composition::OutcomeRow]) -> Result<(), Box<dyn Error>> {
    let mut arms_per_case: BTreeMap<&'static str, Vec<&'static str>> = BTreeMap::new();
    for row in rows {
        arms_per_case.entry(row.case()).or_default().push(row.arm());
    }
    for (case, arms) in &arms_per_case {
        if arms.len() != 3 {
            return Err(format!("case {case} produced {} rows, expected 3", arms.len()).into());
        }
    }
    Ok(())
}

/// Checks that the demonstration produced a complete, successful outcome table.
///
/// Each case must have one row per arm, and no invocation may have failed. The
/// rendered row is used in the diagnostic so a failure names the case and arm
/// that produced it.
fn validate(rows: &[composition::OutcomeRow]) -> Result<(), Box<dyn Error>> {
    check_no_failures(rows)?;
    check_arm_counts(rows)
}

/// Runs the demonstration and turns a disagreement into a process error.
fn main() -> Result<(), Box<dyn Error>> {
    // Build the runtime explicitly so a construction failure propagates as an
    // error: `#[tokio::main]` panics from inside the generated `main`, which
    // the repository's lints treat as a production panic path.
    let runtime = tokio::runtime::Builder::new_current_thread()
        .enable_all()
        .build()?;
    let rows = runtime.block_on(composition::demonstrate())?;
    validate(&rows)
}
