//! Dependency-table cases for `scripts/check-dependency-floors.sh`.
//!
//! Cargo metadata reports a `[dev-dependencies]` entry with `kind = "dev"`,
//! which the script maps to the `dev-dependencies` table name in its
//! verified-floor lines. These cases prove the mapping rather than only the
//! normal-dependency path.

use super::{
    run_all,
    support::{DirectDependency, Resolution},
};

/// A development dependency's floor is reported under `dev-dependencies` and
/// reaches the locked type check alongside a normal dependency.
#[test]
fn dev_dependency_floor_is_reported_under_its_table() {
    let outcome = run_all(&[
        DirectDependency::dev("rstest", "^0.27.0", Resolution::Resolved("0.27.0")),
        DirectDependency::new("bytes", "^1.12.1", Resolution::Resolved("1.12.1")),
    ]);
    assert!(
        outcome.succeeded,
        "a development dependency at its floor must pass: {}",
        outcome.stderr
    );
    assert!(
        outcome
            .stdout
            .contains("dependency-floors: dev-dependencies rstest 0.27.0"),
        "the verified-floor line must name the dev-dependencies table: {}",
        outcome.stdout
    );
    assert!(
        outcome
            .stdout
            .contains("dependency-floors: dependencies bytes 1.12.1"),
        "the normal dependency line must still be reported: {}",
        outcome.stdout
    );
    assert!(
        outcome
            .trace
            .contains("cargo:check --all-targets --all-features --locked"),
        "a verified development floor must reach the type-check stage: {}",
        outcome.trace
    );
}

/// A development dependency resolving above its floor fails naming the table
/// and crate rather than being skipped as an optional dependency.
#[test]
fn lifted_dev_dependency_floor_fails() {
    let outcome = run_all(&[DirectDependency::dev(
        "insta",
        "^1.49.0",
        Resolution::Resolved("1.50.0"),
    )]);
    assert!(
        !outcome.succeeded,
        "a lifted development floor must fail the check"
    );
    assert!(
        outcome
            .stderr
            .contains("insta: requirement ^1.49.0 resolves to 1.50.0, above its floor 1.49.0"),
        "the diagnostic must name the crate and both versions: {}",
        outcome.stderr
    );
    assert!(
        !outcome.stdout.contains("dependency-floors:"),
        "a failed comparison must not report the dev-dependency floor: {}",
        outcome.stdout
    );
}
