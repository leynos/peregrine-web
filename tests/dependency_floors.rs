//! Behavioural checks for `scripts/check-dependency-floors.sh`.
//!
//! The script's floor comparison is repository logic, not third-party
//! behaviour, so each case drives the real script against a stub Cargo that
//! reports chosen metadata. The fixture records every Cargo call so a test can
//! also prove the check stage ran only when the comparison accepted the
//! resolution.
//!
//! Child modules keep the floor-comparison cases, the offline guard, and the
//! worktree copy separate so each file covers one behaviour.

#[path = "support/dependency_floors.rs"]
mod support;

#[path = "dependency_floors/cases.rs"]
mod cases;
#[path = "dependency_floors/kinds.rs"]
mod kinds;
#[path = "dependency_floors/offline.rs"]
mod offline;
#[path = "dependency_floors/worktree.rs"]
mod worktree;

use std::process::Output;

use support::{DirectDependency, FloorsFixture, RunOptions};

/// The result of running the floor script over a fixture.
pub(crate) struct Outcome {
    /// Whether the script exited successfully.
    pub(crate) succeeded: bool,
    /// The script's standard output text.
    pub(crate) stdout: String,
    /// The script's standard error text.
    pub(crate) stderr: String,
    /// The recorded stub Cargo invocations, each `cargo:<args>@<dir>`.
    pub(crate) trace: String,
}

/// Collects the fixture's outcome from one completed script run.
pub(crate) fn collect(fixture: &FloorsFixture, output: &Output) -> Outcome {
    Outcome {
        succeeded: output.status.success(),
        stdout: String::from_utf8_lossy(&output.stdout).into_owned(),
        stderr: String::from_utf8_lossy(&output.stderr).into_owned(),
        trace: fixture.trace().expect("read the Cargo invocation trace"),
    }
}

/// Runs the script over a set of dependencies and collects its outcome.
pub(crate) fn run_all(dependencies: &[DirectDependency]) -> Outcome {
    let fixture = FloorsFixture::new().expect("create a dependency-floor fixture");
    let output = fixture
        .run(dependencies)
        .expect("run the dependency-floor script");
    collect(&fixture, &output)
}

/// Runs the script with explicit run options and collects its outcome.
pub(crate) fn run_with(dependencies: &[DirectDependency], options: RunOptions) -> Outcome {
    let fixture = FloorsFixture::new().expect("create a dependency-floor fixture");
    let output = fixture
        .run_with(dependencies, options)
        .expect("run the dependency-floor script");
    collect(&fixture, &output)
}

/// Runs the script over one dependency and collects its outcome.
pub(crate) fn run_one(dependency: DirectDependency) -> Outcome { run_all(&[dependency]) }
