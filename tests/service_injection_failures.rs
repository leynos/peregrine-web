//! Failure-path witnesses for the service-injection specimen.
//!
//! Two classes of failure are exercised through production code: a driven
//! store outage must answer 503 on every arm instead of disguising the failure
//! as 404 or a zero count, and the composition root must reject an outcome
//! table whose arms disagree, whose invocation failed, or whose case is
//! missing an arm. The tests call the same functions the executable uses.

#[path = "support/service_injection/fixtures.rs"]
mod service_injection_fixtures;
#[path = "support/service_injection/specimen.rs"]
mod service_injection_specimen;

use std::sync::Arc;

use peregrine_web::spike::{Resource, ResourceRunner};
use service_injection_fixtures::{
    FailingAnnotationStore,
    FailingTasks,
    PermitAuthenticated,
    SAMPLE_TITLE,
    TEST_NOW,
    assert_send_sync_static,
    current_thread_runtime,
    invoke_one,
    register_get,
    sample_store,
    status_and_body,
    test_annotations,
};
use service_injection_specimen::{
    application::{
        AnnotationError,
        AnnotationService,
        AnnotationStore,
        DynTaskAnnotations,
        DynTaskQueries,
        RequestContext,
        TaskAnnotations,
        TaskError,
        TaskId,
        TaskQueries,
        TaskRepository,
        TaskService,
        TenantId,
        UserId,
    },
    composition::{
        ArmOutcome,
        DemonstrationError,
        OutcomeRow,
        demonstrate,
        validation::{check_agreement, validate_rows},
    },
    http_adapter::{ErasedTasksResource, TasksResource, resource_policy},
    outbound::{FixedClock, MemoryAnnotations, MemoryTasks},
};

/// Asserts at compile time that every resource shape meets the router's bounds.
#[test]
fn every_resource_shape_is_send_sync_static() {
    assert_send_sync_static::<
        TasksResource<
            TaskService<MemoryTasks, FixedClock>,
            AnnotationService<MemoryAnnotations, MemoryTasks>,
        >,
    >();
    assert_send_sync_static::<
        TasksResource<dyn DynTaskQueries, AnnotationService<MemoryAnnotations, MemoryTasks>>,
    >();
    assert_send_sync_static::<TasksResource<dyn DynTaskQueries, dyn DynTaskAnnotations>>();
    assert_send_sync_static::<ErasedTasksResource>();
}

/// Builds the runner every case shares.
fn runner() -> ResourceRunner { ResourceRunner::with_enforcer(Arc::new(PermitAuthenticated)) }

/// Builds the three resource shapes over the supplied ports.
fn three_arms<R, S>(
    service: Arc<TaskService<R, FixedClock>>,
    annotations: &Arc<AnnotationService<S, MemoryTasks>>,
) -> Vec<(&'static str, Arc<dyn Resource>)>
where
    R: TaskRepository + 'static,
    S: AnnotationStore + 'static,
{
    let concrete_service = Arc::clone(&service);
    let erased_service: Arc<dyn DynTaskQueries> = concrete_service;
    let erased_for_h: Arc<dyn DynTaskQueries> = Arc::clone(&erased_service);
    let concrete_annotations = Arc::clone(annotations);
    let erased_annotations: Arc<dyn DynTaskAnnotations> = concrete_annotations;
    vec![
        (
            "G",
            Arc::new(TasksResource::new(
                service,
                Arc::clone(annotations),
                Arc::new(()),
                resource_policy(),
            )),
        ),
        (
            "H",
            Arc::new(TasksResource::new(
                erased_for_h,
                Arc::clone(&erased_annotations),
                Arc::new(()),
                resource_policy(),
            )),
        ),
        (
            "E",
            Arc::new(ErasedTasksResource::new(
                erased_service,
                erased_annotations,
                Arc::new(()),
                resource_policy(),
            )),
        ),
    ]
}

/// Checks that each arm answers 503 with the fixed body for an outage.
async fn assert_outage_answers(
    runner: &ResourceRunner,
    resources: Vec<(&'static str, Arc<dyn Resource>)>,
    outage: &str,
) {
    for (name, resource) in resources {
        let registration =
            register_get(runner, resource).expect("the specimen resource must register");
        let outcome = invoke_one(runner, &registration, Some("acme:ada"), "/tasks/7").await;
        let Some((status, body)) = status_and_body(&outcome) else {
            panic!("arm {name} must respond");
        };
        assert_eq!(status, 503, "arm {name} must answer 503 for a {outage}");
        assert_eq!(
            body, "storage is unavailable",
            "arm {name} must report the {outage}"
        );
    }
}

/// Checks that a task-store outage answers 503 on every arm, not 404.
#[tokio::test(flavor = "current_thread")]
async fn task_store_outages_answer_503_on_every_arm() {
    let runner = runner();
    let clock = Arc::new(FixedClock::new(TEST_NOW));
    let service = Arc::new(TaskService::new(Arc::new(FailingTasks), clock));
    let annotations = test_annotations(&sample_store());
    assert_outage_answers(
        &runner,
        three_arms(service, &annotations),
        "task-store outage",
    )
    .await;
}

/// Checks that an annotation-store outage answers 503 on every arm.
#[tokio::test(flavor = "current_thread")]
async fn annotation_store_outages_answer_503_on_every_arm() {
    let runner = runner();
    let store = sample_store();
    let clock = Arc::new(FixedClock::new(TEST_NOW));
    let service = Arc::new(TaskService::new(Arc::clone(&store), clock));
    let annotations = Arc::new(AnnotationService::new(
        Arc::new(FailingAnnotationStore),
        store,
    ));
    assert_outage_answers(
        &runner,
        three_arms(service, &annotations),
        "annotation-store outage",
    )
    .await;
}

/// Checks that the task port itself enforces the tenant rule.
///
/// The HTTP property cannot see a missing task-side check because the
/// annotation use case independently checks the tenant, so this test calls the
/// task port directly for both the owning and a different tenant.
#[tokio::test(flavor = "current_thread")]
async fn task_port_is_tenant_scoped() {
    let store = sample_store();
    let clock = Arc::new(FixedClock::new(TEST_NOW));
    let service = TaskService::new(Arc::clone(&store), clock);
    let owner = RequestContext::new(TenantId::new("acme"), UserId::new("ada"));
    let other = RequestContext::new(TenantId::new("globex"), UserId::new("bob"));
    let permitted = TaskQueries::view(&service, &owner, TaskId::new(7)).await;
    let Ok(view) = permitted else {
        panic!("the owning tenant must obtain the task view");
    };
    assert_eq!(
        view.title(),
        SAMPLE_TITLE,
        "the owning tenant must obtain the stored title"
    );
    assert_eq!(
        TaskQueries::view(&service, &other, TaskId::new(7)).await,
        Err(TaskError::NotFound { id: TaskId::new(7) }),
        "another tenant must not obtain a view through the task port"
    );
}

/// Checks that the annotation use case enforces the tenant rule itself.
#[tokio::test(flavor = "current_thread")]
async fn annotation_counts_are_tenant_scoped() {
    let store = sample_store();
    let annotations = Arc::new(AnnotationService::new(
        Arc::new(MemoryAnnotations::new([(TaskId::new(7), 3)])),
        Arc::clone(&store),
    ));
    let other_tenant = RequestContext::new(TenantId::new("globex"), UserId::new("bob"));
    assert_eq!(
        TaskAnnotations::count(annotations.as_ref(), &other_tenant, TaskId::new(7)).await,
        Err(AnnotationError::NotFound),
        "another tenant must not obtain a count for task 7"
    );
    let owner = RequestContext::new(TenantId::new("acme"), UserId::new("ada"));
    assert_eq!(
        TaskAnnotations::count(annotations.as_ref(), &owner, TaskId::new(7)).await,
        Ok(3),
        "the owning tenant must obtain the stored count"
    );
}

/// Checks that the composition root rejects arms that disagree.
#[test]
fn disagreeing_arms_are_rejected() {
    let observed = [
        ("G", ArmOutcome::Responded(200, b"task 7".to_vec())),
        ("H", ArmOutcome::Responded(200, b"task 8".to_vec())),
    ];
    let error = check_agreement("found", &observed)
        .expect_err("arms with different bodies must be rejected");
    match error {
        DemonstrationError::Disagreement {
            case,
            first,
            second,
            ..
        } => {
            assert_eq!(case, "found", "the error must name the disagreeing case");
            assert_eq!(first, "G", "the error must name the first arm");
            assert_eq!(second, "H", "the error must name the second arm");
        }
        other => panic!("expected a disagreement, got {other:?}"),
    }
}

/// Checks that the composition root rejects a table with a failed invocation.
#[test]
fn failed_rows_are_rejected() {
    let runtime = current_thread_runtime().expect("a current-thread runtime must build");
    let mut rows = runtime
        .block_on(demonstrate())
        .expect("the demonstration must agree");
    let failed = rows.first_mut().expect("the table must have rows");
    *failed = OutcomeRow::new(
        failed.case(),
        failed.arm(),
        ArmOutcome::Failed(String::from("boom")),
    );
    let error = validate_rows(&rows).expect_err("a failed invocation must be rejected");
    let DemonstrationError::InvalidTable { message } = error else {
        panic!("expected an invalid-table error");
    };
    assert!(
        message.contains("failed invocation"),
        "the error must name the failed invocation, got {message}"
    );
}

/// Checks that the composition root rejects a case with a missing arm row.
#[test]
fn incomplete_cases_are_rejected() {
    let runtime = current_thread_runtime().expect("a current-thread runtime must build");
    let mut rows = runtime
        .block_on(demonstrate())
        .expect("the demonstration must agree");
    rows.retain(|row| !(row.case() == "found" && row.arm() == "E"));
    let error = validate_rows(&rows).expect_err("a case with two arms must be rejected");
    let DemonstrationError::InvalidTable { message } = error else {
        panic!("expected an invalid-table error");
    };
    assert!(
        message.contains("missing the E arm"),
        "the error must name the missing arm, got {message}"
    );
}

/// Checks that each malformed table fails on its intended defect.
///
/// Every scenario starts from the complete demonstrated table and introduces
/// exactly one defect, so a failure cannot be caused by an earlier check.
#[test]
fn malformed_tables_are_rejected() {
    let runtime = current_thread_runtime().expect("a current-thread runtime must build");
    let complete = runtime
        .block_on(demonstrate())
        .expect("the demonstration must agree");
    let first_case = complete.first().expect("the table must have rows").case();
    let missing_case: Vec<OutcomeRow> = complete
        .iter()
        .filter(|row| row.case() != first_case)
        .cloned()
        .collect();
    let mut duplicate = complete.clone();
    let repeated = duplicate.first().expect("the table must have rows").clone();
    duplicate.push(repeated);
    let mut unknown_case = complete.clone();
    unknown_case.push(OutcomeRow::new(
        "bogus",
        "G",
        ArmOutcome::Responded(200, Vec::new()),
    ));
    let mut unknown_arm = complete.clone();
    unknown_arm.push(OutcomeRow::new(
        first_case,
        "Z",
        ArmOutcome::Responded(200, Vec::new()),
    ));
    let scenarios: [(&str, Vec<OutcomeRow>, &str); 5] = [
        ("an empty table", Vec::new(), "is missing from the table"),
        (
            "a table missing a case",
            missing_case,
            "is missing from the table",
        ),
        ("a duplicated arm", duplicate, "has 2 rows for arm"),
        (
            "an unknown case",
            unknown_case,
            "is not part of the demonstration",
        ),
        ("an unknown arm", unknown_arm, "unknown arm Z"),
    ];
    for (label, rows, expected) in scenarios {
        let error = validate_rows(&rows).expect_err("every malformed table must be rejected");
        let DemonstrationError::InvalidTable { message } = error else {
            panic!("{label} must produce an invalid-table error");
        };
        assert!(
            message.contains(expected),
            "{label} must report `{expected}`, got `{message}`"
        );
    }
}
