//! Behavioural checks for `scripts/check-dependency-floors.sh`.
//!
//! The script's floor comparison is repository logic, not third-party
//! behaviour, so each case drives the real script against a stub Cargo that
//! reports chosen metadata. The fixture records every Cargo call so a test can
//! also prove the check stage ran only when the comparison accepted the
//! resolution.

#[path = "support/dependency_floors.rs"]
mod support;

use std::process::Output;

use rstest::rstest;
use support::{DirectDependency, FloorsFixture, Resolution, RunOptions};

/// The result of running the floor script over a fixture.
struct Outcome {
    /// Whether the script exited successfully.
    succeeded: bool,
    /// The script's standard output text.
    stdout: String,
    /// The script's standard error text.
    stderr: String,
    /// The recorded stub Cargo invocations.
    trace: String,
}

/// Collects the fixture's outcome from one completed script run.
fn collect(fixture: &FloorsFixture, output: &Output) -> Outcome {
    Outcome {
        succeeded: output.status.success(),
        stdout: String::from_utf8_lossy(&output.stdout).into_owned(),
        stderr: String::from_utf8_lossy(&output.stderr).into_owned(),
        trace: fixture.trace().expect("read the Cargo invocation trace"),
    }
}

/// Runs the script over a set of dependencies and collects its outcome.
fn run_all(dependencies: &[DirectDependency]) -> Outcome {
    let fixture = FloorsFixture::new().expect("create a dependency-floor fixture");
    let output = fixture
        .run(dependencies)
        .expect("run the dependency-floor script");
    collect(&fixture, &output)
}

/// Runs the script with explicit run options and collects its outcome.
fn run_with(dependencies: &[DirectDependency], options: RunOptions) -> Outcome {
    let fixture = FloorsFixture::new().expect("create a dependency-floor fixture");
    let output = fixture
        .run_with(dependencies, options)
        .expect("run the dependency-floor script");
    collect(&fixture, &output)
}

/// Runs the script over one dependency and collects its outcome.
fn run_one(dependency: DirectDependency) -> Outcome { run_all(&[dependency]) }

/// A caret requirement resolving at its floor passes and reaches the check.
#[test]
fn caret_requirement_at_its_floor_passes_and_type_checks() {
    let outcome = run_one(DirectDependency::new(
        "bytes",
        "^1.12.1",
        Resolution::Resolved("1.12.1"),
    ));
    assert!(
        outcome.succeeded,
        "a caret requirement at its floor must pass: {}",
        outcome.stderr
    );
    assert!(
        outcome
            .trace
            .contains("cargo:check --all-targets --all-features --locked"),
        "an accepted floor must reach the type-check stage: {}",
        outcome.trace
    );
    assert!(
        outcome
            .trace
            .contains("cargo:generate-lockfile -Zdirect-minimal-versions"),
        "the script must resolve with direct-minimal-versions: {}",
        outcome.trace
    );
    assert!(
        outcome
            .stdout
            .contains("dependency-floors: dependencies bytes 1.12.1"),
        "the script must report each verified floor: {}",
        outcome.stdout
    );
}

/// A resolution above the declared floor fails and names crate and version.
#[test]
fn resolution_above_the_floor_fails_and_names_the_resolved_version() {
    let outcome = run_one(DirectDependency::new(
        "http",
        "^1.5.0",
        Resolution::Resolved("1.7.2"),
    ));
    assert!(!outcome.succeeded, "a resolution above the floor must fail");
    assert!(
        outcome
            .stderr
            .contains("http: requirement ^1.5.0 resolves to 1.7.2, above its floor 1.5.0"),
        "the diagnostic must name the crate, requirement, resolution, and floor: {}",
        outcome.stderr
    );
    assert!(
        !outcome.trace.contains("cargo:check"),
        "a failed comparison must stop before the type-check stage: {}",
        outcome.trace
    );
}

/// A rejected dependency reports the diagnostic and stops before the check.
#[rstest]
#[case::non_caret(
    "http",
    "~1.5.0",
    Resolution::Resolved("1.5.0"),
    "http: requirement '~1.5.0' is not a caret requirement"
)]
#[case::pre_release_resolution(
    "bytes",
    "^1.12.1",
    Resolution::Resolved("1.12.1-alpha.1"),
    "bytes: resolved 1.12.1-alpha.1 is a pre-release, not a floor"
)]
#[case::pre_release_requirement(
    "bytes",
    "^1.12.1-beta.1",
    Resolution::Resolved("1.12.1"),
    "bytes: requirement '^1.12.1-beta.1' carries a pre-release"
)]
#[case::greater_than(
    "bytes",
    ">=1.0.0",
    Resolution::Resolved("1.2.0"),
    "bytes: requirement '>=1.0.0' is not a caret requirement"
)]
#[case::incomplete(
    "bytes",
    "^1.2",
    Resolution::Resolved("1.2.0"),
    "is not a full version"
)]
#[case::bare_major("bytes", "^1", Resolution::Resolved("1.2.0"), "is not a full version")]
#[case::absent_required(
    "bytes",
    "^1.12.1",
    Resolution::Absent,
    "bytes: no resolved package for ^1.12.1"
)]
fn rejected_requirement_fails_naming_the_reason(
    #[case] name: &'static str,
    #[case] requirement: &'static str,
    #[case] resolution: Resolution,
    #[case] expected: &str,
) {
    let outcome = run_one(DirectDependency::new(name, requirement, resolution));
    assert!(
        !outcome.succeeded,
        "a rejected requirement must fail the floor check"
    );
    assert!(
        outcome.stderr.contains(expected),
        "the diagnostic must contain {expected:?}: {}",
        outcome.stderr
    );
    assert!(
        !outcome.trace.contains("cargo:check"),
        "a rejected requirement must stop before the type-check stage: {}",
        outcome.trace
    );
}

/// An absent optional dependency is skipped rather than reported.
#[test]
fn absent_optional_dependency_is_skipped() {
    let fixture = FloorsFixture::new().expect("create a dependency-floor fixture");
    let output = fixture
        .run(&[
            DirectDependency::optional("extra", "^1.0.0", Resolution::Absent),
            DirectDependency::new("bytes", "^1.12.1", Resolution::Resolved("1.12.1")),
        ])
        .expect("run the dependency-floor script");
    let stderr = String::from_utf8_lossy(&output.stderr).into_owned();
    assert!(
        output.status.success(),
        "an absent optional dependency must not fail the check: {stderr}"
    );
    assert!(
        !stderr.contains("extra"),
        "an absent optional dependency must not be reported: {stderr}"
    );
}

/// Every matched dependency is reported once, in a stable order, and a
/// skipped optional dependency is not reported.
#[test]
fn matched_dependencies_are_reported_in_a_stable_order() {
    let outcome = run_all(&[
        DirectDependency::new("proptest", "^1.9.0", Resolution::Resolved("1.9.0")),
        DirectDependency::optional("extra", "^1.0.0", Resolution::Absent),
        DirectDependency::new("camino", "^1.2.0", Resolution::Resolved("1.2.0")),
    ]);
    assert!(
        outcome.succeeded,
        "every matched dependency must pass the check: {}",
        outcome.stderr
    );
    let reported: Vec<_> = outcome
        .stdout
        .lines()
        .filter(|line| line.starts_with("dependency-floors: "))
        .collect();
    assert_eq!(
        reported,
        vec![
            "dependency-floors: dependencies camino 1.2.0",
            "dependency-floors: dependencies proptest 1.9.0",
        ],
        "the verified floors must be reported in sorted order without the absent optional \
         dependency"
    );
}

/// A failed comparison prints no verified-floor lines.
#[test]
fn failed_comparison_prints_no_verified_floors() {
    let outcome = run_all(&[
        DirectDependency::new("bytes", "^1.12.1", Resolution::Resolved("1.12.1")),
        DirectDependency::new("http", "^1.5.0", Resolution::Resolved("1.7.2")),
    ]);
    assert!(!outcome.succeeded, "a lifted floor must fail the check");
    assert!(
        !outcome.stdout.contains("dependency-floors: dependencies"),
        "a failed comparison must not report verified floors: {}",
        outcome.stdout
    );
}

/// Explicitly disabled offline mode still resolves against the live index.
#[test]
fn explicit_offline_false_is_allowed() {
    let outcome = run_with(
        &[DirectDependency::new(
            "bytes",
            "^1.12.1",
            Resolution::Resolved("1.12.1"),
        )],
        RunOptions {
            net_offline: Some("false"),
            ..RunOptions::default()
        },
    );
    assert!(
        outcome.succeeded,
        "an explicit offline=false must be allowed: {}",
        outcome.stderr
    );
    assert!(
        outcome
            .trace
            .contains("cargo:generate-lockfile -Zdirect-minimal-versions"),
        "an allowed run must still resolve: {}",
        outcome.trace
    );
}

/// An effective offline setting is refused before resolution.
#[test]
fn effective_offline_rejects_the_run_before_resolution() {
    let outcome = run_with(
        &[DirectDependency::new(
            "bytes",
            "^1.12.1",
            Resolution::Resolved("1.12.1"),
        )],
        RunOptions {
            net_offline: Some("true"),
            ..RunOptions::default()
        },
    );
    assert!(
        !outcome.succeeded,
        "Cargo net.offline = true must fail the check"
    );
    assert!(
        outcome.stderr.contains("Cargo net.offline is enabled"),
        "the diagnostic must name the offline setting: {}",
        outcome.stderr
    );
    assert!(
        !outcome.trace.contains("cargo:generate-lockfile"),
        "an offline refusal must stop before resolution: {}",
        outcome.trace
    );
}

/// A Cargo configuration failure is reported rather than treated as unset.
#[test]
fn unreadable_configuration_fails_with_the_cargo_error() {
    let outcome = run_with(
        &[DirectDependency::new(
            "bytes",
            "^1.12.1",
            Resolution::Resolved("1.12.1"),
        )],
        RunOptions {
            net_offline: Some("error"),
            ..RunOptions::default()
        },
    );
    assert!(!outcome.succeeded, "an unreadable configuration must fail");
    assert!(
        outcome
            .stderr
            .contains("cannot determine Cargo net.offline"),
        "the diagnostic must name the failed query: {}",
        outcome.stderr
    );
    assert!(
        outcome.stderr.contains("configuration is unreadable"),
        "Cargo's own error must be preserved: {}",
        outcome.stderr
    );
    assert!(
        !outcome.trace.contains("cargo:generate-lockfile"),
        "a failed query must stop before resolution: {}",
        outcome.trace
    );
}

/// Tracked paths deleted from the worktree are skipped while symlinks are
/// copied into the scratch tree.
#[cfg(unix)]
#[test]
fn deleted_tracked_paths_are_skipped_and_symlinks_are_copied() {
    let fixture = FloorsFixture::new().expect("create a dependency-floor fixture");
    fixture
        .write_file("kept.txt", "kept\n")
        .expect("write a tracked file");
    fixture
        .symlink("kept.txt", "link.txt")
        .expect("create a tracked symlink");
    let output = fixture
        .run_with(
            &[DirectDependency::new(
                "bytes",
                "^1.12.1",
                Resolution::Resolved("1.12.1"),
            )],
            RunOptions {
                extra_tracked: "kept.txt link.txt deleted.txt",
                ..RunOptions::default()
            },
        )
        .expect("run the dependency-floor script");
    let outcome = collect(&fixture, &output);
    assert!(
        outcome.succeeded,
        "a deleted tracked path must not fail the copy: {}",
        outcome.stderr
    );
    assert!(
        fixture
            .tree_path_exists("kept.txt")
            .expect("inspect the scratch tree"),
        "existing tracked files must be copied"
    );
    assert!(
        fixture
            .tree_path_is_symlink("link.txt")
            .expect("inspect the scratch tree"),
        "tracked symlinks must be copied as symlinks"
    );
    assert!(
        !fixture
            .tree_path_exists("deleted.txt")
            .expect("inspect the scratch tree"),
        "absent tracked paths must not appear in the scratch tree"
    );
}
