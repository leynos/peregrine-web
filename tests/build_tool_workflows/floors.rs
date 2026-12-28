//! Shape assertions for the dependency-floor workflow.
//!
//! The workflow must trigger on the D8 paths (never the discarded lockfile),
//! copy `ci.yml`'s concurrency settings, provision the pinned build tools the
//! same way CI does, and run `make check-dependency-floors`. Action revisions
//! are deliberately not asserted: Dependabot owns those pins.

use serde_json::Value;

use super::support::{committed_workflow, workflow};

/// The dependency-floor workflow file name.
const FLOORS_WORKFLOW: &str = "dependency-floors.yml";

/// The committed hosted CI workflow used as the provisioning shape reference.
const CI_WORKFLOW: &str = include_str!("../../.github/workflows/ci.yml");

/// Follows object keys in a parsed workflow value.
fn at<'a>(value: &'a Value, keys: &[&str]) -> Option<&'a Value> {
    keys.iter().try_fold(value, |node, key| node.get(*key))
}

/// Returns the steps of the workflow's only job.
fn workflow_steps(document: &Value) -> &[Value] {
    let jobs = document
        .get("jobs")
        .and_then(Value::as_object)
        .expect("the workflow must have a jobs mapping");
    let job = jobs
        .values()
        .next()
        .expect("the workflow must have one job");
    job.get("steps")
        .and_then(Value::as_array)
        .map(Vec::as_slice)
        .expect("the job must have a steps sequence")
}

/// Finds the step with an exact display name and its position.
fn named_step<'a>(steps: &'a [Value], name: &str) -> Option<(usize, &'a Value)> {
    steps
        .iter()
        .enumerate()
        .find(|(_, step)| at(step, &["name"]).and_then(Value::as_str) == Some(name))
}

/// Reads the committed dependency-floor workflow.
fn floors_document() -> Value {
    committed_workflow(FLOORS_WORKFLOW).expect("read the dependency-floor workflow")
}

/// The dependency-floor workflow runs on the D8 paths, weekly, and on dispatch.
#[test]
fn dependency_floor_workflow_has_the_configured_triggers() {
    let floors = floors_document();
    let on = floors
        .get("on")
        .and_then(Value::as_object)
        .expect("the workflow must declare triggers");
    let mut keys: Vec<_> = on.keys().map(String::as_str).collect();
    keys.sort_unstable();
    assert_eq!(
        keys,
        ["pull_request", "schedule", "workflow_dispatch"],
        "the workflow must trigger only on pull requests, a schedule, and dispatch"
    );
    let raw_paths = at(&floors, &["on", "pull_request", "paths"])
        .and_then(Value::as_array)
        .expect("the pull request trigger must list paths");
    let paths: Vec<_> = raw_paths.iter().filter_map(Value::as_str).collect();
    for required in [
        "src/**",
        "tests/**",
        "examples/**",
        "Cargo.toml",
        "rust-toolchain.toml",
        ".cargo/**",
        "scripts/check-dependency-floors.sh",
        ".github/workflows/dependency-floors.yml",
    ] {
        assert!(
            paths.contains(&required),
            "the workflow must trigger on {required}: {paths:?}"
        );
    }
    assert!(
        !paths.contains(&"Cargo.lock"),
        "the workflow must not trigger on the lockfile it discards: {paths:?}"
    );
    assert!(
        at(&floors, &["on", "schedule"])
            .and_then(Value::as_array)
            .is_some_and(|schedule| !schedule.is_empty()),
        "the workflow must carry a schedule"
    );
    assert!(
        at(&floors, &["on", "workflow_dispatch"]).is_some(),
        "the workflow must allow manual dispatch"
    );
    let ci = workflow(CI_WORKFLOW).expect("parse the committed CI workflow");
    for key in ["group", "cancel-in-progress"] {
        assert_eq!(
            at(&floors, &["concurrency", key]),
            at(&ci, &["concurrency", key]),
            "the workflow must copy CI's concurrency {key}"
        );
    }
}

/// The dependency-floor workflow provisions tools like CI then runs the check.
#[test]
fn dependency_floor_workflow_provisions_tools_and_runs_the_check() {
    let floors = floors_document();
    let ci = workflow(CI_WORKFLOW).expect("parse the committed CI workflow");
    let steps = workflow_steps(&floors);
    let ci_steps = workflow_steps(&ci);
    let setup = named_step(steps, "Setup Rust").expect("the workflow must set up Rust");
    let linker = named_step(steps, "Install linker prerequisites")
        .expect("the workflow must install linker prerequisites");
    let standard = named_step(steps, "Install the build standard")
        .expect("the workflow must install the build standard");
    let check = named_step(steps, "Check dependency floors")
        .expect("the workflow must run the dependency-floor check");
    assert!(
        setup.0 < linker.0 && linker.0 < standard.0 && standard.0 < check.0,
        "the provisioning steps must precede the check in order"
    );
    let setup_uses = at(setup.1, &["uses"])
        .and_then(Value::as_str)
        .unwrap_or_default();
    assert!(
        setup_uses.starts_with("leynos/shared-actions/.github/actions/setup-rust@"),
        "Setup Rust must use the shared setup-rust action: {setup_uses}"
    );
    assert_eq!(
        at(setup.1, &["with", "rustflags"]).and_then(Value::as_str),
        Some(""),
        "Setup Rust must leave Cargo's configured development flags active"
    );
    let ci_linker = named_step(ci_steps, "Install linker prerequisites")
        .expect("CI must install linker prerequisites")
        .1;
    assert_eq!(
        at(linker.1, &["run"]),
        at(ci_linker, &["run"]),
        "the workflow must install linker prerequisites the same way CI does"
    );
    let linker_run = at(linker.1, &["run"])
        .and_then(Value::as_str)
        .unwrap_or_default();
    for package in ["clang", "lld", "mold"] {
        assert!(
            linker_run.contains(package),
            "the linker step must install {package}: {linker_run}"
        );
    }
    assert_eq!(
        at(standard.1, &["run"]).and_then(Value::as_str),
        Some("make install-build-tools"),
        "the workflow must install the pinned build tools"
    );
    assert_eq!(
        at(check.1, &["run"]).and_then(Value::as_str),
        Some("make check-dependency-floors"),
        "the workflow must run the dependency-floor check"
    );
}
