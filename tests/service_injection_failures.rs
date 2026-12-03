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
    TEST_NOW,
    assert_send_sync_static,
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
        TaskId,
        TaskRepository,
        TaskService,
        TenantId,
        UserId,
    },
    composition::{
        ArmOutcome,
        DemonstrationError,
        OutcomeRow,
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
                Arc::clone(annotations),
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
        let registration = register_get(runner, resource);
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
    let rows = [OutcomeRow::new(
        "found",
        "G",
        ArmOutcome::Failed(String::from("boom")),
    )];
    let error = validate_rows(&rows).expect_err("a failed invocation must be rejected");
    assert!(
        matches!(error, DemonstrationError::InvalidTable { .. }),
        "expected an invalid-table error, got {error:?}"
    );
}

/// Builds the three rows one case may contribute.
fn complete_case(case: &'static str) -> [OutcomeRow; 3] {
    ["G", "H", "E"].map(|arm| OutcomeRow::new(case, arm, ArmOutcome::Responded(200, Vec::new())))
}

/// Checks that the composition root rejects a case with a missing arm row.
#[test]
fn incomplete_cases_are_rejected() {
    let rows = [
        OutcomeRow::new("found", "G", ArmOutcome::Responded(200, Vec::new())),
        OutcomeRow::new("found", "H", ArmOutcome::Responded(200, Vec::new())),
    ];
    let error = validate_rows(&rows).expect_err("a case with two rows must be rejected");
    assert!(
        matches!(error, DemonstrationError::InvalidTable { .. }),
        "expected an invalid-table error, got {error:?}"
    );
}

/// Checks that empty, short, duplicated, and unknown tables are rejected.
#[test]
fn malformed_tables_are_rejected() {
    let mut unknown = complete_case("found").to_vec();
    unknown.extend(complete_case("bogus"));
    let scenarios: [(&str, Vec<OutcomeRow>); 4] = [
        ("an empty table", Vec::new()),
        ("a table missing cases", complete_case("found").to_vec()),
        (
            "a duplicated arm",
            vec![
                OutcomeRow::new("found", "G", ArmOutcome::Responded(200, Vec::new())),
                OutcomeRow::new("found", "G", ArmOutcome::Responded(200, Vec::new())),
                OutcomeRow::new("found", "H", ArmOutcome::Responded(200, Vec::new())),
            ],
        ),
        ("an unknown case", unknown),
    ];
    for (label, rows) in scenarios {
        let error = validate_rows(&rows).expect_err("every malformed table must be rejected");
        assert!(
            matches!(error, DemonstrationError::InvalidTable { .. }),
            "{label} must produce an invalid-table error, got {error:?}"
        );
    }
}
