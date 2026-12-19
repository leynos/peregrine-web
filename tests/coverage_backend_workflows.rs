//! Contracts for the hosted coverage backend and Act's development defaults.

use serde_json::Value;

/// Strict YAML parsing shared by the workflow contract tests.
#[path = "support/workflow_yaml.rs"]
mod workflow_yaml;

const CI: &str = include_str!("../.github/workflows/ci.yml");
const MAIN: &str = include_str!("../.github/workflows/coverage-main.yml");
const ACT: &str = include_str!("../.github/workflows/act-validation.yml");

fn path<'a>(value: &'a Value, keys: &[&str]) -> Option<&'a Value> {
    keys.iter().try_fold(value, |parent, key| parent.get(*key))
}

fn string<'a>(value: &'a Value, keys: &[&str]) -> Option<&'a str> {
    path(value, keys).and_then(Value::as_str)
}

fn parse_workflow(source: &str) -> Result<Value, serde_saphyr::Error> {
    serde_saphyr::from_str_with_options::<serde_json::Map<String, serde_json::Value>>(
        source,
        workflow_yaml::options(),
    )?;
    workflow_yaml::parse_value(source)
}

/// Measured coverage needs lld without the development-only linker or frontend.
fn coverage_flags_are_isolated(flags: &str) -> bool {
    flags.contains("-fuse-ld=lld")
        && !flags.contains("-Zthreads=8")
        && !flags.contains("-fuse-ld=mold")
}

fn coverage_step_is_safe(step: &Value) -> bool {
    string(step, &["env", "CARGO_PROFILE_DEV_CODEGEN_BACKEND"]) == Some("llvm")
        && string(step, &["env", "RUSTFLAGS"]).is_some_and(coverage_flags_are_isolated)
}

fn setup_problem(steps: &[Value]) -> Option<&'static str> {
    let setup = steps
        .iter()
        .filter(|step| string(step, &["name"]) == Some("Setup Rust"));
    if setup.count() != 1 {
        return Some("expected one Rust setup step");
    }
    if !steps.iter().any(|step| {
        string(step, &["name"]) == Some("Setup Rust")
            && string(step, &["with", "rustflags"]) == Some("")
    }) {
        return Some("Rust setup must preserve Cargo defaults");
    }
    None
}

fn measured_coverage_problem(steps: &[Value]) -> Option<&'static str> {
    let coverage = steps.iter().filter(|step| {
        string(step, &["uses"]).is_some_and(|action| action.contains("/generate-coverage@"))
    });
    if coverage.count() != 1 {
        return Some("expected one measured coverage step");
    }
    if !steps.iter().any(|step| {
        string(step, &["uses"]).is_some_and(|action| action.contains("/generate-coverage@"))
            && coverage_step_is_safe(step)
    }) {
        return Some("coverage must use LLVM and lld without development flags");
    }
    if steps.iter().any(|step| {
        string(step, &["run"]) == Some("make test")
            && path(step, &["env", "CARGO_PROFILE_DEV_CODEGEN_BACKEND"]).is_some()
    }) {
        return Some("ordinary tests must not override the development backend");
    }
    None
}

/// Explain a hosted job's first missing backend or setup requirement.
fn hosted_job_problem(job: &Value) -> Option<&'static str> {
    let Some(steps) = path(job, &["steps"]).and_then(Value::as_array) else {
        return Some("missing hosted job steps");
    };
    setup_problem(steps).or_else(|| measured_coverage_problem(steps))
}

#[test]
fn hosted_coverage_selects_llvm_and_excludes_development_flags() {
    for (file, source) in [("ci.yml", CI), ("coverage-main.yml", MAIN)] {
        let document = parse_workflow(source).expect("parse hosted workflow with unique keys");
        let jobs = path(&document, &["jobs"])
            .and_then(Value::as_object)
            .expect("read hosted workflow jobs");
        assert!(
            !jobs.is_empty(),
            "{file} must contain a hosted coverage job"
        );
        for job in jobs.values() {
            let problem = hosted_job_problem(job);
            assert!(
                problem.is_none(),
                "{file} backend route failed: {problem:?}"
            );
        }
    }
}

#[test]
fn hosted_coverage_rejects_inherited_dev_flags() {
    let document = parse_workflow(CI).expect("parse the hosted coverage fixture");
    let steps = path(&document, &["jobs", "build-test", "steps"])
        .and_then(Value::as_array)
        .expect("read CI's coverage route");
    let coverage = steps
        .iter()
        .find(|step| {
            string(step, &["uses"]).is_some_and(|action| action.contains("/generate-coverage@"))
        })
        .expect("find CI's coverage action");
    for flags in [
        "-D warnings -Zthreads=8 -C link-arg=-fuse-ld=lld",
        "-D warnings -C link-arg=-fuse-ld=mold",
        "-D warnings",
    ] {
        let mut mutated = coverage.clone();
        mutated
            .get_mut("env")
            .and_then(Value::as_object_mut)
            .expect("edit a coverage environment")
            .insert("RUSTFLAGS".to_owned(), Value::String(flags.to_owned()));
        assert!(
            !coverage_step_is_safe(&mutated),
            "a mutated hosted coverage flag set must fail isolation: {flags}"
        );
    }
}

#[test]
fn act_setup_preserves_cargo_defaults() {
    let document = parse_workflow(ACT).expect("parse Act workflow with unique keys");
    let steps = path(&document, &["jobs", "act-validation", "steps"])
        .and_then(Value::as_array)
        .expect("read Act job steps");
    let setup = steps
        .iter()
        .find(|step| string(step, &["name"]) == Some("Setup Rust"))
        .expect("find Act's Rust setup");
    assert!(
        string(setup, &["uses"])
            .is_some_and(|action| action.ends_with("@47b337e4f230b591891656534d4ffad868131740")),
        "Act must use the setup action that supports rustflags passthrough"
    );
    assert_eq!(
        string(setup, &["with", "rustflags"]),
        Some(""),
        "Act Rust setup must leave Cargo's defaults active"
    );
}
