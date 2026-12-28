//! Offline-guard cases for `scripts/check-dependency-floors.sh`.
//!
//! Cargo discovers configuration from the directory a command runs in and its
//! ancestors, with nearer files taking precedence and `CARGO_NET_OFFLINE`
//! overriding both. The script must query Cargo's effective `net.offline` from
//! the scratch tree where resolution runs, so a deeper configuration under
//! `target/` is refused as well as a repository-root one.

use rstest::rstest;

use super::{
    Outcome,
    run_with,
    support::{DirectDependency, Resolution, RunOptions},
};

/// Runs the offline guard over one dependency resolving at its floor.
fn run_offline(options: RunOptions) -> Outcome {
    run_with(
        &[DirectDependency::new(
            "bytes",
            "^1.12.1",
            Resolution::Resolved("1.12.1"),
        )],
        options,
    )
}

/// Returns the trace lines for Cargo's `net.offline` configuration query.
fn offline_query_lines(outcome: &Outcome) -> Vec<&str> {
    outcome
        .trace
        .lines()
        .filter(|line| line.contains("config get --format json-value net.offline"))
        .collect()
}

/// Asserts the run failed for the enabled offline setting before resolution.
fn assert_refused_offline(outcome: &Outcome) {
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

/// Asserts the run succeeded and reached the resolution step.
fn assert_resolves(outcome: &Outcome) {
    assert!(
        outcome.succeeded,
        "an effective offline setting of false must be allowed: {}",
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

/// Explicitly disabled offline mode still resolves against the live index.
#[test]
fn explicit_offline_false_is_allowed() {
    let outcome = run_offline(RunOptions {
        tree_net_offline: Some("false"),
        ..RunOptions::default()
    });
    assert_resolves(&outcome);
}

/// A repository-root offline setting is refused before resolution.
#[test]
fn effective_offline_rejects_the_run_before_resolution() {
    let outcome = run_offline(RunOptions {
        root_net_offline: Some("true"),
        ..RunOptions::default()
    });
    assert_refused_offline(&outcome);
}

/// A Cargo configuration failure is reported rather than treated as unset.
#[test]
fn unreadable_configuration_fails_with_the_cargo_error() {
    let outcome = run_offline(RunOptions {
        root_net_offline: Some("error"),
        ..RunOptions::default()
    });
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

/// The offline query runs from the scratch tree where resolution runs.
#[test]
fn offline_query_runs_from_the_scratch_tree() {
    let outcome = run_offline(RunOptions::default());
    assert!(
        outcome.succeeded,
        "an unset offline setting must be allowed: {}",
        outcome.stderr
    );
    let queries = offline_query_lines(&outcome);
    assert_eq!(
        queries.len(),
        1,
        "the script must query net.offline once: {}",
        outcome.trace
    );
    let query = queries.first().expect("the query line was just counted");
    assert!(
        query.ends_with("/target/dependency-floors/tree"),
        "the query must run from the scratch tree: {query}"
    );
}

/// A deeper configuration under `target/` is refused even when the repository
/// root reports the setting unset or false.
#[rstest]
#[case::root_unset(None)]
#[case::root_false(Some("false"))]
fn deeper_tree_offline_configuration_is_refused(#[case] root: Option<&'static str>) {
    let outcome = run_offline(RunOptions {
        root_net_offline: root,
        tree_net_offline: Some("true"),
        ..RunOptions::default()
    });
    assert_refused_offline(&outcome);
}

/// A deeper configuration reporting false overrides an inherited root true.
#[test]
fn deeper_tree_offline_false_overrides_root_true() {
    let outcome = run_offline(RunOptions {
        root_net_offline: Some("true"),
        tree_net_offline: Some("false"),
        ..RunOptions::default()
    });
    assert_resolves(&outcome);
}

/// `CARGO_NET_OFFLINE` overrides the configuration files, as Cargo does.
///
/// Each case sets configuration that would give the opposite answer on its
/// own, so the result isolates the environment override.
#[rstest]
#[case::env_false_overrides_tree_true("false", Some("false"), Some("true"), true)]
#[case::env_true_overrides_root_false("true", Some("false"), None, false)]
fn environment_offline_overrides_configuration(
    #[case] env_value: &'static str,
    #[case] root: Option<&'static str>,
    #[case] tree: Option<&'static str>,
    #[case] should_succeed: bool,
) {
    let outcome = run_offline(RunOptions {
        root_net_offline: root,
        tree_net_offline: tree,
        cargo_net_offline: Some(env_value),
        ..RunOptions::default()
    });
    assert_eq!(
        outcome.succeeded, should_succeed,
        "CARGO_NET_OFFLINE={env_value} must produce success={should_succeed}: {}",
        outcome.stderr
    );
    if should_succeed {
        assert_resolves(&outcome);
    } else {
        assert_refused_offline(&outcome);
    }
}
