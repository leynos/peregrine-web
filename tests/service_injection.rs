//! Runtime witnesses for the service-injection specimen.
//!
//! The named cases drive all three arms through the real runner. Counting ports
//! prove that rejected requests never reach the application, that each arm
//! answers through the service it was constructed with, and that a spawned
//! invocation runs on a worker thread.

#[path = "support/service_injection/fixtures.rs"]
mod service_injection_fixtures;
#[path = "support/service_injection/specimen.rs"]
mod service_injection_specimen;

use std::{collections::BTreeMap, sync::Arc, time::Duration};

use bytes::Bytes;
use http::HeaderMap;
use http_body_util::Empty;
use peregrine_web::spike::{
    AllocationId,
    DenialReason,
    Identity,
    InvocationOutcome,
    Method,
    RegisteredResource,
    RequestView,
    ResourceRunner,
    adapt_body,
};
use rstest::rstest;
use service_injection_fixtures::{
    CountingArm,
    CountingQueries,
    PermitAuthenticated,
    SAMPLE_TASK,
    SAMPLE_TITLE,
    counting_arms,
    counting_port,
    current_thread_runtime,
    generic_over_erased_resource,
    generic_resource,
    invoke_all,
    invoke_one,
    named_resource,
    register_get,
    sample_store,
    status_and_body,
    store_without_sample_task,
    test_annotations,
};
use service_injection_specimen::{
    application::{Task, TaskId, TenantId},
    composition::{OutcomeRow, demonstrate},
    outbound::MemoryTasks,
};

/// The observable shape a rejected request must take.
#[derive(Clone, Copy, Debug)]
enum Rejection {
    /// The runner denies the request before the responder runs.
    Denied,
    /// The adapter answers with this status.
    Status(u16),
}

/// The rejection cases that must never reach the injected port.
const REJECTIONS: [(&str, Option<&str>, &str, Rejection); 3] = [
    ("anonymous", None, "/tasks/7", Rejection::Denied),
    (
        "bad-principal",
        Some("acme-ada"),
        "/tasks/7",
        Rejection::Status(403),
    ),
    (
        "malformed",
        Some("acme:ada"),
        "/tasks/07",
        Rejection::Status(400),
    ),
];

/// Builds the runner every named case shares.
fn runner() -> ResourceRunner { ResourceRunner::with_enforcer(Arc::new(PermitAuthenticated)) }

/// Asserts that one rejection has the expected observable shape.
fn assert_rejection(case: &str, arm: &str, outcome: &InvocationOutcome, expected: Rejection) {
    match expected {
        Rejection::Denied => assert_eq!(
            outcome.denied(),
            Some(DenialReason::MissingIdentity),
            "case {case} on arm {arm} must be denied for a missing identity"
        ),
        Rejection::Status(status) => {
            let Some(draft) = outcome.responded() else {
                panic!("case {case} on arm {arm} must respond");
            };
            assert_eq!(
                draft.status().as_u16(),
                status,
                "case {case} on arm {arm} must answer {status}"
            );
        }
    }
}

/// Checks that every rejection is answered without calling the injected port.
#[tokio::test(flavor = "current_thread")]
async fn rejections_never_reach_the_injected_port() {
    let runner = runner();
    let arms = counting_arms(&runner, &sample_store());
    for (case, principal, path, expected) in REJECTIONS {
        let observed = invoke_all(&runner, &arms, principal, path).await;
        for (arm, outcome) in &observed {
            assert_rejection(case, arm, outcome, expected);
        }
        for arm in &arms {
            assert_eq!(
                arm.port.calls(),
                0,
                "case {case} on arm {} must not call the injected port",
                arm.name
            );
        }
    }
}

/// Checks that a permitted request reaches each arm's port exactly once.
#[tokio::test(flavor = "current_thread")]
async fn a_permitted_request_reaches_the_port_once() {
    let runner = runner();
    let arms = counting_arms(&runner, &sample_store());
    let observed = invoke_all(&runner, &arms, Some("acme:ada"), "/tasks/7").await;
    for (arm, outcome) in &observed {
        let Some((status, body)) = status_and_body(outcome) else {
            panic!("arm {arm} must respond");
        };
        assert_eq!(status, 200, "arm {arm} must answer 200");
        assert!(
            body.contains(&format!("task {SAMPLE_TASK}")),
            "arm {arm} must name the task, got {body}"
        );
        assert!(
            body.contains(SAMPLE_TITLE),
            "arm {arm} must include the stored title, got {body}"
        );
    }
    for arm in &arms {
        assert_eq!(
            arm.port.calls(),
            1,
            "arm {} must call its port exactly once",
            arm.name
        );
    }
}

/// One registered arm and the facts its assertions need.
struct OwnedArm<'a> {
    /// The arm's name for diagnostics.
    name: &'a str,
    /// The counting port the arm owns.
    port: &'a Arc<CountingQueries>,
    /// The registered resource.
    registration: RegisteredResource,
    /// The allocation the resource must keep reporting.
    dependency: AllocationId,
    /// The principal the request presents.
    principal: &'a str,
    /// The title only this arm's store contains.
    expected_title: &'a str,
}

/// Checks that one registered arm answers from its own service and port.
async fn assert_own_service(runner: &ResourceRunner, owned: &OwnedArm<'_>) {
    let OwnedArm {
        name,
        port,
        registration,
        dependency,
        principal,
        expected_title,
    } = owned;
    let outcome = invoke_one(runner, registration, Some(principal), "/tasks/7").await;
    let Some((status, body)) = status_and_body(&outcome) else {
        panic!("arm {name} must respond");
    };
    assert_eq!(
        status, 200,
        "arm {name} must answer from its own store, got {body}"
    );
    assert!(
        body.contains(expected_title),
        "arm {name} must answer from its own store, got {body}"
    );
    assert_eq!(port.calls(), 1, "arm {name} must call its own port once");
    assert_eq!(
        port.last_address(),
        Arc::as_ptr(*port).cast::<()>().addr(),
        "arm {name} must call the port it was constructed with"
    );
    assert_eq!(
        registration.resource().observation().dependency,
        *dependency,
        "arm {name} must still report its own dependency after the awaited invoke"
    );
}

/// Checks that each arm answers through the service it was constructed with.
///
/// Two instances of the same concrete service type, reading different stores,
/// are registered side by side, so a response that carried the wrong title
/// would expose type identity masquerading as object identity.
#[tokio::test(flavor = "current_thread")]
async fn each_arm_answers_through_its_own_injected_service() {
    let runner = runner();
    let acme_store = sample_store();
    let globex_store = Arc::new(MemoryTasks::new([Task::new(
        TaskId::new(SAMPLE_TASK),
        TenantId::new("globex"),
        "Globex plan",
    )]));
    let acme_port = counting_port(&acme_store);
    let globex_port = counting_port(&globex_store);
    let acme_dependency = AllocationId::of(&acme_port);
    let globex_dependency = AllocationId::of(&globex_port);
    let acme_annotations = test_annotations(&acme_store);
    let globex_annotations = test_annotations(&globex_store);
    let acme_resource = generic_resource(&acme_port, &acme_annotations);
    let globex_resource = generic_over_erased_resource(&globex_port, &globex_annotations);
    let before_acme = acme_resource.observation();
    let before_globex = globex_resource.observation();
    let owned = [
        OwnedArm {
            name: "G",
            port: &acme_port,
            registration: register_get(&runner, acme_resource),
            dependency: acme_dependency,
            principal: "acme:ada",
            expected_title: SAMPLE_TITLE,
        },
        OwnedArm {
            name: "H",
            port: &globex_port,
            registration: register_get(&runner, globex_resource),
            dependency: globex_dependency,
            principal: "globex:bob",
            expected_title: "Globex plan",
        },
    ];
    assert_eq!(
        before_acme.dependency, acme_dependency,
        "arm G must report its own dependency before registration"
    );
    assert_eq!(
        before_globex.dependency, globex_dependency,
        "arm H must report its own dependency before registration"
    );
    for arm in &owned {
        assert_own_service(&runner, arm).await;
    }
}

/// Checks that cross-tenant and missing responses are byte-identical.
#[rstest]
#[case("G")]
#[case("H")]
#[case("E")]
#[tokio::test(flavor = "current_thread")]
async fn cross_tenant_and_missing_are_byte_identical(#[case] arm: &str) {
    let runner = runner();
    let present_store = sample_store();
    let absent_store = store_without_sample_task();
    let present_port = counting_port(&present_store);
    let absent_port = counting_port(&absent_store);
    let present_annotations = test_annotations(&present_store);
    let absent_annotations = test_annotations(&absent_store);
    let cross_registration = register_get(
        &runner,
        named_resource(arm, &present_port, &present_annotations),
    );
    let missing_registration = register_get(
        &runner,
        named_resource(arm, &absent_port, &absent_annotations),
    );
    let cross = invoke_one(&runner, &cross_registration, Some("globex:bob"), "/tasks/7").await;
    let missing = invoke_one(
        &runner,
        &missing_registration,
        Some("globex:bob"),
        "/tasks/7",
    )
    .await;
    let Some(cross_parts) = status_and_body(&cross) else {
        panic!("arm {arm}'s cross-tenant request must respond");
    };
    let Some(missing_parts) = status_and_body(&missing) else {
        panic!("arm {arm}'s missing request must respond");
    };
    assert_eq!(
        cross_parts.0, 404,
        "arm {arm} must answer 404 for another tenant's task"
    );
    assert_eq!(
        cross_parts.1,
        format!("task {SAMPLE_TASK} not found"),
        "arm {arm}'s cross-tenant body must name only the requested identifier"
    );
    assert_eq!(
        cross_parts, missing_parts,
        "arm {arm} must not distinguish a cross-tenant task from a missing one"
    );
    assert_eq!(
        present_port.calls(),
        1,
        "arm {arm}'s cross-tenant request must reach the port"
    );
}

/// Checks that spawned invocations run on worker threads.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn invocations_run_on_worker_threads() {
    let runner = Arc::new(runner());
    let arms = counting_arms(&runner, &sample_store());
    let mut handles = Vec::new();
    for arm in arms {
        let task_runner = Arc::clone(&runner);
        let CountingArm {
            name, registration, ..
        } = arm;
        let shared_registration = Arc::new(registration);
        handles.push(tokio::spawn(async move {
            let headers = HeaderMap::new();
            let identity = Identity::new("acme:ada");
            let view = RequestView::new(Method::Get, "/tasks/7", &headers, Some(&identity));
            let mut body = adapt_body(Empty::<Bytes>::new());
            let outcome: InvocationOutcome = task_runner
                .invoke(shared_registration.as_ref(), view, &mut body)
                .await;
            (std::thread::current().id(), name, outcome)
        }));
    }
    let test_thread = std::thread::current().id();
    for handle in handles {
        let (thread_id, name, outcome) = tokio::time::timeout(Duration::from_secs(10), handle)
            .await
            .expect("an invocation must finish within ten seconds")
            .expect("the invocation task must not panic");
        assert_ne!(
            thread_id, test_thread,
            "arm {name} must run on a worker thread"
        );
        let Some((status, body)) = status_and_body(&outcome) else {
            panic!("arm {name} must respond");
        };
        assert_eq!(
            status, 200,
            "arm {name} must answer 200 on the worker thread"
        );
        assert!(
            body.contains(SAMPLE_TITLE),
            "arm {name} must name the task, got {body}"
        );
    }
}

/// Pins the example's rendered outcome table and checks the arms agree.
///
/// The snapshot is the reader-facing, multivariant artefact. The semantic
/// check beside it states the contract the table must keep: for each case, all
/// three arms produce the same status and body.
#[test]
fn example_outcomes_match_snapshot() {
    let runtime = current_thread_runtime();
    let rows = runtime
        .block_on(demonstrate())
        .expect("the demonstration must agree across arms");
    let rendered = rows
        .iter()
        .map(OutcomeRow::render)
        .collect::<Vec<String>>()
        .join("\n");
    insta::assert_snapshot!("service_injection_outcomes", rendered);
    let mut per_case: BTreeMap<&'static str, Vec<String>> = BTreeMap::new();
    for row in &rows {
        let (status, body) = row.outcome().cells();
        per_case
            .entry(row.case())
            .or_default()
            .push(format!("{status} {body}"));
    }
    for (case, outcomes) in per_case {
        let first = outcomes.first().expect("every case must have rows");
        for outcome in outcomes.iter().skip(1) {
            assert_eq!(outcome, first, "case {case} must agree across arms");
        }
    }
}
