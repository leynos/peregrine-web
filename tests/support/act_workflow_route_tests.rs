//! Direct regressions for the composed hosted CI job contract.
//!
//! This support module is a `#[path]` child of
//! `tests/support/act_workflow_contract_tests.rs`, which is included by
//! `tests/act_workflow.rs`. It parses the committed `.github/workflows/ci.yml`
//! and asserts that the composed hosted job route accepts the committed steps
//! and rejects missing, reordered, or wrongly typed job fields and route
//! structures, including the cargo-deny installer and its check.

use std::error::Error;

use rstest::rstest;
use serde_json::{Map, Value};

use super::super::{
    super::{ACT_VALIDATION_WORKFLOW, CI_WORKFLOW},
    contracts_hold,
    document,
    valid_ci_route,
};

/// A malformed build-test field and the reason its route must reject it.
#[derive(Debug)]
struct JobFieldValueCase {
    field: &'static str,
    replacement: Value,
    reason: &'static str,
}

/// Missing and mistyped variants for one required hosted job field.
#[derive(Debug)]
struct RequiredJobFieldCase {
    field: &'static str,
    missing_reason: &'static str,
    wrong_types: Vec<JobFieldValueCase>,
}

/// The committed route must satisfy both its direct boundary and composition.
#[test]
fn committed_ci_route_satisfies_its_contract() {
    let ci = committed_ci().expect("parse committed CI workflow");
    assert!(
        valid_ci_route(&ci),
        "the committed hosted route must satisfy its direct policy boundary"
    );
    assert!(
        contracts_hold(CI_WORKFLOW, ACT_VALIDATION_WORKFLOW)
            .expect("committed workflows must parse before policy validation"),
        "the full hosted and manual workflow composition must remain valid"
    );
}

/// Missing and wrongly typed route structures fail before nested policy checks.
#[test]
fn route_rejects_missing_and_wrongly_typed_jobs() {
    let original = committed_ci().expect("parse committed CI workflow");

    let mut missing_jobs = original.clone();
    assert!(
        remove_mapping_key(&mut missing_jobs, "jobs").is_some(),
        "the jobs removal must alter the fixture"
    );
    rejects_changed_route(&original, &missing_jobs, "missing jobs");
    for (replacement, reason) in [
        (Value::Null, "null jobs"),
        (Value::String("build-test".to_owned()), "scalar jobs"),
        (Value::Array(Vec::new()), "sequence jobs"),
    ] {
        let mut changed = original.clone();
        assert!(
            replace_mapping_value(&mut changed, "jobs", replacement).is_some(),
            "the {reason} mutation must alter the fixture"
        );
        rejects_changed_route(&original, &changed, reason);
    }

    let mut missing_job = original.clone();
    assert!(
        remove_mapping_key(
            mapping_value_mut(&mut missing_job, "jobs")
                .expect("the committed jobs field must be a mapping"),
            "build-test",
        )
        .is_some(),
        "the build-test removal must alter the fixture"
    );
    rejects_changed_route(&original, &missing_job, "missing build-test job");
    rejects_job_value(&original, Value::Null, "null build-test job");

    let mut extra_job = original.clone();
    mapping_value_mut(&mut extra_job, "jobs")
        .and_then(Value::as_object_mut)
        .expect("the committed jobs field must be a mapping")
        .insert("unexpected-job".to_owned(), Value::Object(Map::new()));
    rejects_changed_route(&original, &extra_job, "extra job");
}

/// Missing and wrongly typed required job fields fail closed.
#[rstest]
#[case::steps(RequiredJobFieldCase {
    field: "steps",
    missing_reason: "missing steps",
    wrong_types: vec![
        JobFieldValueCase { field: "steps", replacement: Value::Null, reason: "null steps" },
        JobFieldValueCase { field: "steps", replacement: Value::String("not a sequence".to_owned()), reason: "scalar steps" },
        JobFieldValueCase { field: "steps", replacement: Value::Object(Map::new()), reason: "mapping steps" },
    ],
})]
#[case::environment(RequiredJobFieldCase {
    field: "env",
    missing_reason: "missing hosted environment",
    wrong_types: vec![
        JobFieldValueCase { field: "env", replacement: Value::Null, reason: "null hosted environment" },
        JobFieldValueCase { field: "env", replacement: Value::String("not a mapping".to_owned()), reason: "scalar hosted environment" },
        JobFieldValueCase { field: "env", replacement: Value::Array(Vec::new()), reason: "sequence hosted environment" },
    ],
})]
fn route_rejects_missing_and_wrongly_typed_job_fields(#[case] case: RequiredJobFieldCase) {
    let original = committed_ci().expect("parse committed CI workflow");
    let mut missing_field = original.clone();
    assert!(
        remove_mapping_key(
            build_test_mut(&mut missing_field)
                .expect("the committed build-test job must be a mapping"),
            case.field,
        )
        .is_some(),
        "the {} removal must alter the fixture",
        case.field
    );
    rejects_changed_route(&original, &missing_field, case.missing_reason);
    for mutation in case.wrong_types {
        rejects_job_field_value(&original, mutation);
    }
}

/// Exact environment values and cardinality remain fixed.
#[test]
fn route_rejects_environment_mutations() {
    let original = committed_ci().expect("parse committed CI workflow");
    for (name, replacement, reason) in [
        ("CARGO_TERM_COLOR", None, "missing CARGO_TERM_COLOR"),
        ("BUILD_PROFILE", None, "missing BUILD_PROFILE"),
        (
            "EXTRA",
            Some(Value::String("unexpected".to_owned())),
            "extra environment",
        ),
        (
            "CARGO_TERM_COLOR",
            Some(Value::Bool(true)),
            "wrong CARGO_TERM_COLOR",
        ),
        (
            "BUILD_PROFILE",
            Some(Value::Number(1.into())),
            "wrong BUILD_PROFILE",
        ),
    ] {
        let mut changed = original.clone();
        let environment = hosted_environment_mut(&mut changed)
            .expect("the committed hosted environment must be a mapping");
        if let Some(replacement_value) = replacement {
            environment.insert(name.to_owned(), replacement_value);
        } else {
            assert!(
                environment.remove(name).is_some(),
                "the {name} removal must alter the fixture"
            );
        }
        rejects_changed_route(&original, &changed, reason);
    }
}

/// Step count, known commands, and ordering remain fixed.
#[test]
fn route_rejects_step_mutations() {
    let original = committed_ci().expect("parse committed CI workflow");

    for (longer, reason) in [(false, "shorter steps"), (true, "longer steps")] {
        let mut changed = original.clone();
        let steps = route_steps_mut(&mut changed).expect("the committed steps must be a sequence");
        if longer {
            steps.push(Value::String("unexpected step".to_owned()));
        } else {
            steps.pop();
        }
        rejects_changed_route(&original, &changed, reason);
    }

    let mut unknown_step = original.clone();
    replace_mapping_value(
        named_step_mut(&mut unknown_step, "Lint")
            .expect("the committed workflow must contain the Lint step"),
        "run",
        Value::String("make unknown".to_owned()),
    )
    .expect("the Lint step must accept the unknown-command mutation");
    rejects_changed_route(&original, &unknown_step, "unknown step script");

    let mut changed_order = original.clone();
    route_steps_mut(&mut changed_order)
        .expect("the committed steps must be a sequence")
        .swap(0, 1);
    rejects_changed_route(&original, &changed_order, "changed step order");

    let mut changed_command = original.clone();
    replace_mapping_value(
        named_step_mut(&mut changed_command, "Lint")
            .expect("the committed workflow must contain the Lint step"),
        "run",
        Value::String("make typecheck".to_owned()),
    )
    .expect("the Lint step must accept the changed-command mutation");
    rejects_changed_route(&original, &changed_command, "changed lint command");
}

/// Dependent steps must keep their order and appear once each.
#[test]
fn route_rejects_broken_step_dependencies() {
    let original = committed_ci().expect("parse committed CI workflow");
    let position = |ci: &Value, name: &str| {
        let mut copy = ci.clone();
        let steps = route_steps_mut(&mut copy).expect("the committed steps must be a sequence");
        steps
            .iter()
            .position(|step| step.get("name").and_then(Value::as_str) == Some(name))
            .unwrap_or_else(|| panic!("the committed workflow must contain {name}"))
    };

    let mut format_first = original.clone();
    let format = position(&original, "Format");
    let mdtablefix = position(&original, "Install mdtablefix");
    route_steps_mut(&mut format_first)
        .expect("the committed steps must be a sequence")
        .swap(mdtablefix, format);
    rejects_changed_route(&original, &format_first, "Format before mdtablefix");

    let mut spelling_first = original.clone();
    let setup_uv = position(&original, "Setup uv");
    let spelling = position(&original, "Check spelling");
    route_steps_mut(&mut spelling_first)
        .expect("the committed steps must be a sequence")
        .swap(setup_uv, spelling);
    rejects_changed_route(&original, &spelling_first, "spelling before uv setup");

    let mut deny_before_install = original.clone();
    let deny_check = position(&original, "Check dependency licences and sources");
    let deny_installer = position(&original, "Install cargo-deny");
    route_steps_mut(&mut deny_before_install)
        .expect("the committed steps must be a sequence")
        .swap(deny_check, deny_installer);
    rejects_changed_route(
        &original,
        &deny_before_install,
        "dependency checks before the installer",
    );

    let mut missing_deny_check = original.clone();
    route_steps_mut(&mut missing_deny_check)
        .expect("the committed steps must be a sequence")
        .remove(deny_check);
    rejects_changed_route(&original, &missing_deny_check, "missing dependency check");

    let mut missing_deny_installer = original.clone();
    route_steps_mut(&mut missing_deny_installer)
        .expect("the committed steps must be a sequence")
        .remove(deny_installer);
    rejects_changed_route(
        &original,
        &missing_deny_installer,
        "missing cargo-deny installer",
    );

    let mut lint_twice = original.clone();
    let lint = position(&original, "Lint");
    let installer = position(&original, "Install the YAML lint tools");
    let steps = route_steps_mut(&mut lint_twice).expect("the committed steps must be a sequence");
    let duplicate = steps
        .get(lint)
        .cloned()
        .expect("the Lint step index must exist");
    steps.insert(installer, duplicate);
    rejects_changed_route(&original, &lint_twice, "a Lint step before the installer");
}

/// Disabled jobs, defaults, and suppressed failures remain rejected.
#[test]
fn route_rejects_execution_policy_mutations() {
    let original = committed_ci().expect("parse committed CI workflow");

    let mut disabled = original.clone();
    replace_mapping_value(
        build_test_mut(&mut disabled).expect("the committed build-test job must be a mapping"),
        "if",
        Value::String("false".into()),
    )
    .expect("the committed job must accept the condition mutation");
    rejects_changed_route(&original, &disabled, "disabled job");

    let mut defaults = original.clone();
    let defaults_value: Value = crate::workflow_yaml::parse_value("{run: {shell: sh}}")
        .expect("parse job defaults mutation");
    replace_mapping_value(&mut defaults, "defaults", defaults_value)
        .expect("the workflow root must accept a defaults mutation");
    rejects_changed_route(&original, &defaults, "job defaults");

    let mut suppressed = original.clone();
    replace_mapping_value(
        named_step_mut(&mut suppressed, "Lint")
            .expect("the committed workflow must contain the Lint step"),
        "continue-on-error",
        Value::Bool(true),
    )
    .expect("the Lint step must accept the failure-suppression mutation");
    rejects_changed_route(&original, &suppressed, "suppressed failure");
}

fn committed_ci() -> Result<Value, Box<dyn Error>> { document(CI_WORKFLOW) }

fn mapping_value_mut<'a>(value: &'a mut Value, key: &str) -> Option<&'a mut Value> {
    value.as_object_mut()?.get_mut(key)
}

fn build_test_mut(ci: &mut Value) -> Option<&mut Value> {
    mapping_value_mut(mapping_value_mut(ci, "jobs")?, "build-test")
}

fn hosted_environment_mut(ci: &mut Value) -> Option<&mut Map<String, Value>> {
    mapping_value_mut(build_test_mut(ci)?, "env")?.as_object_mut()
}

fn route_steps_mut(ci: &mut Value) -> Option<&mut Vec<Value>> {
    mapping_value_mut(build_test_mut(ci)?, "steps")?.as_array_mut()
}

fn named_step_mut<'a>(ci: &'a mut Value, name: &str) -> Option<&'a mut Value> {
    route_steps_mut(ci)?
        .iter_mut()
        .find(|step| step.get("name").and_then(Value::as_str) == Some(name))
}

fn remove_mapping_key(value: &mut Value, key: &str) -> Option<Value> {
    value.as_object_mut()?.remove(key)
}

fn replace_mapping_value(value: &mut Value, key: &str, replacement: Value) -> Option<()> {
    value.as_object_mut()?.insert(key.to_owned(), replacement);
    Some(())
}

fn rejects_job_value(original: &Value, replacement: Value, reason: &str) {
    let mut changed = original.clone();
    let jobs_field = mapping_value_mut(&mut changed, "jobs");
    assert!(
        jobs_field
            .and_then(|jobs_mapping| {
                replace_mapping_value(jobs_mapping, "build-test", replacement)
            })
            .is_some(),
        "the build-test replacement must alter the fixture"
    );
    rejects_changed_route(original, &changed, reason);
}

fn rejects_job_field_value(original: &Value, mutation: JobFieldValueCase) {
    let mut changed = original.clone();
    assert!(
        build_test_mut(&mut changed)
            .and_then(|job| { replace_mapping_value(job, mutation.field, mutation.replacement) })
            .is_some(),
        "the {} replacement must alter the fixture",
        mutation.field
    );
    rejects_changed_route(original, &changed, mutation.reason);
}

fn rejects_changed_route(original: &Value, changed: &Value, reason: &str) {
    assert_ne!(
        changed, original,
        "route mutation must change the parsed source: {reason}"
    );
    assert!(
        !valid_ci_route(changed),
        "hosted route must reject {reason}"
    );
}
