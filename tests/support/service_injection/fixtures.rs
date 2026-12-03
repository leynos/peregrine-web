//! Counting ports and a non-suspending enforcer for the service-injection
//! suites.
//!
//! Each counting port delegates to a real [`TaskService`], so a suite observes
//! the genuine use case while still counting calls and recording the allocation
//! that answered. The enforcer never suspends: unlike the spike's rendezvous
//! fixture, admission here completes immediately.
//!
//! # Lint scope
//!
//! Several integration binaries include this module through `#[path]`, and each
//! compiles its own copy, so an item that only a sibling binary uses looks
//! unused here. The allowance is confined to this fixture module rather than the
//! whole test crate. Splitting the fixtures per consumer would duplicate them,
//! and per-item allowances would scatter the same suppression through ordinary
//! fixture code.

#![allow(
    dead_code,
    reason = "each integration binary includes a different subset of these fixtures"
)]

#[path = "counting.rs"]
mod counting;

use std::{future::Future, sync::Arc};

use async_trait::async_trait;
use bytes::Bytes;
use http::HeaderMap;
use http_body_util::Empty;
use peregrine_web::spike::{
    AdmissionRequest,
    Decision,
    Identity,
    InvocationOutcome,
    Method,
    PolicyEnforcer,
    RegisteredResource,
    RequestView,
    Resource,
    ResourceRunner,
    adapt_body,
};

pub use self::counting::{
    CountingAnnotations,
    CountingQueries,
    counting_annotations,
    counting_port,
};
use crate::service_injection_specimen::{
    application::{
        AnnotationService,
        AnnotationStore,
        DynTaskAnnotations,
        DynTaskQueries,
        StoreError,
        Task,
        TaskId,
        TaskRepository,
        TenantId,
        Timestamp,
    },
    http_adapter::{ErasedTasksResource, TasksResource, resource_policy},
    outbound::{MemoryAnnotations, MemoryTasks},
};

/// The tenant that owns the suite's sample task.
pub const SAMPLE_TENANT: &str = "acme";

/// The identifier of the suite's sample task.
pub const SAMPLE_TASK: u64 = 7;

/// The title of the suite's sample task.
pub const SAMPLE_TITLE: &str = "Write the plan";

/// The fixed instant the suite's clock reports.
pub const TEST_NOW: Timestamp = Timestamp::new(1_700_000_000);

/// The annotation count the property's store reports for every task.
pub const ANNOTATION_COUNT: u32 = 2;

/// Builds the suite's sample store, where task 7 belongs to `acme`.
#[must_use]
pub fn sample_store() -> Arc<MemoryTasks> {
    Arc::new(MemoryTasks::new([
        Task::new(
            TaskId::new(SAMPLE_TASK),
            TenantId::new(SAMPLE_TENANT),
            SAMPLE_TITLE,
        ),
        Task::new(TaskId::new(12), TenantId::new("globex"), "Foreign task"),
    ]))
}

/// Builds a one-task store for another tenant.
#[must_use]
pub fn scoped_store(tenant: &'static str, title: &'static str) -> Arc<MemoryTasks> {
    Arc::new(MemoryTasks::new([Task::new(
        TaskId::new(SAMPLE_TASK),
        TenantId::new(tenant),
        title,
    )]))
}

/// Builds a store that does not contain the sample task.
#[must_use]
pub fn store_without_sample_task() -> Arc<MemoryTasks> {
    Arc::new(MemoryTasks::new([Task::new(
        TaskId::new(12),
        TenantId::new("globex"),
        "Foreign task",
    )]))
}

/// Builds the annotation service the named suites inject.
///
/// The service authorizes against the same task store the arm reads, so a
/// resource's annotation count follows the arm's own tasks.
#[must_use]
pub fn test_annotations(
    store: &Arc<MemoryTasks>,
) -> Arc<AnnotationService<MemoryAnnotations, MemoryTasks>> {
    Arc::new(AnnotationService::new(
        Arc::new(MemoryAnnotations::new([])),
        Arc::clone(store),
    ))
}

/// Builds the generic arm (G) over a counting port.
#[must_use]
pub fn generic_resource(
    port: &Arc<CountingQueries>,
    annotations: &Arc<CountingAnnotations>,
) -> Arc<dyn Resource> {
    Arc::new(TasksResource::new(
        Arc::clone(port),
        Arc::clone(annotations),
        Arc::new(()),
        resource_policy(),
    ))
}

/// Builds the generic-over-erased arm (H) over a counting port.
#[must_use]
pub fn generic_over_erased_resource(
    port: &Arc<CountingQueries>,
    annotations: &Arc<CountingAnnotations>,
) -> Arc<dyn Resource> {
    // Bind the concrete clones first so the unsizing coercion applies to the
    // value rather than being pushed into `Arc::clone`'s type parameter.
    let concrete: Arc<CountingQueries> = Arc::clone(port);
    let erased: Arc<dyn DynTaskQueries> = concrete;
    let concrete_annotations: Arc<CountingAnnotations> = Arc::clone(annotations);
    let erased_annotations: Arc<dyn DynTaskAnnotations> = concrete_annotations;
    Arc::new(TasksResource::new(
        erased,
        erased_annotations,
        Arc::new(()),
        resource_policy(),
    ))
}

/// Builds the erased arm (E) over a counting port.
#[must_use]
pub fn erased_resource(
    port: &Arc<CountingQueries>,
    annotations: &Arc<CountingAnnotations>,
) -> Arc<dyn Resource> {
    let concrete: Arc<CountingQueries> = Arc::clone(port);
    let erased: Arc<dyn DynTaskQueries> = concrete;
    Arc::new(ErasedTasksResource::new(
        erased,
        Arc::clone(annotations) as Arc<dyn DynTaskAnnotations>,
        Arc::new(()),
        resource_policy(),
    ))
}

/// Builds the arm a named case selects.
///
/// # Panics
///
/// Panics when `name` is not one of `G`, `H`, or `E`.
#[must_use]
pub fn named_resource(
    name: &str,
    port: &Arc<CountingQueries>,
    annotations: &Arc<CountingAnnotations>,
) -> Arc<dyn Resource> {
    match name {
        "G" => generic_resource(port, annotations),
        "H" => generic_over_erased_resource(port, annotations),
        "E" => erased_resource(port, annotations),
        other => panic!("unknown arm {other}"),
    }
}

/// An enforcer that permits every request without suspending.
pub struct PermitAuthenticated;

#[async_trait]
impl PolicyEnforcer for PermitAuthenticated {
    async fn admit(&self, _request: AdmissionRequest<'_>) -> Decision { Decision::Permit }
}

/// Registers one resource for `GET`.
///
/// # Panics
///
/// Panics when the specimen resource does not register, which can only mean the
/// fixture lost its enforcer or its policy changed.
#[must_use]
pub fn register_get(runner: &ResourceRunner, resource: Arc<dyn Resource>) -> RegisteredResource {
    match runner.register(resource, Method::Get) {
        Ok(registration) => registration,
        Err(error) => panic!("the specimen resource must register: {error}"),
    }
}

/// One counting arm under test.
pub struct CountingArm {
    /// The arm's name for diagnostics.
    pub name: &'static str,
    /// The counting task port the arm owns.
    pub port: Arc<CountingQueries>,
    /// The counting annotation port the arm owns.
    pub annotations: Arc<CountingAnnotations>,
    /// The resource registered for `GET`.
    pub registration: RegisteredResource,
}

/// Builds the three arms over their own counting ports.
#[must_use]
pub fn counting_arms(runner: &ResourceRunner, store: &Arc<MemoryTasks>) -> Vec<CountingArm> {
    let [generic, over_erased, erased] = [
        counting_port(store),
        counting_port(store),
        counting_port(store),
    ];
    let annotations = counting_annotations(store);
    let resources: [(&'static str, Arc<dyn Resource>, &Arc<CountingQueries>); 3] = [
        ("G", generic_resource(&generic, &annotations), &generic),
        (
            "H",
            generic_over_erased_resource(&over_erased, &annotations),
            &over_erased,
        ),
        ("E", erased_resource(&erased, &annotations), &erased),
    ];
    resources
        .into_iter()
        .map(|(name, resource, port)| CountingArm {
            name,
            port: Arc::clone(port),
            annotations: Arc::clone(&annotations),
            registration: register_get(runner, resource),
        })
        .collect()
}

/// Invokes one request on one registration.
pub async fn invoke_one(
    runner: &ResourceRunner,
    registration: &RegisteredResource,
    principal: Option<&str>,
    path: &str,
) -> InvocationOutcome {
    let headers = HeaderMap::new();
    let identity = principal.map(Identity::new);
    let view = RequestView::new(Method::Get, path, &headers, identity.as_ref());
    let mut body = adapt_body(Empty::<Bytes>::new());
    runner.invoke(registration, view, &mut body).await
}

/// Invokes one request on every counting arm.
pub async fn invoke_all(
    runner: &ResourceRunner,
    arms: &[CountingArm],
    principal: Option<&str>,
    path: &str,
) -> Vec<(&'static str, InvocationOutcome)> {
    let mut observed = Vec::new();
    for arm in arms {
        let outcome = invoke_one(runner, &arm.registration, principal, path).await;
        observed.push((arm.name, outcome));
    }
    observed
}

/// Builds a current-thread runtime for a synchronous test body.
///
/// # Panics
///
/// Panics when the runtime cannot be built, which would mean the test host is
/// unusable.
#[must_use]
pub fn current_thread_runtime() -> tokio::runtime::Runtime {
    match tokio::runtime::Builder::new_current_thread()
        .enable_all()
        .build()
    {
        Ok(runtime) => runtime,
        Err(error) => panic!("a current-thread runtime must build: {error}"),
    }
}

/// Returns the status and body of a responding outcome.
#[must_use]
pub fn status_and_body(outcome: &InvocationOutcome) -> Option<(u16, String)> {
    outcome.responded().map(|draft| {
        (
            draft.status().as_u16(),
            String::from_utf8_lossy(draft.body()).into_owned(),
        )
    })
}

/// Returns the body of a responding outcome.
#[must_use]
pub fn body_of(outcome: &InvocationOutcome) -> Option<String> {
    outcome
        .responded()
        .map(|draft| String::from_utf8_lossy(draft.body()).into_owned())
}

/// Compile-time witness that a resource type meets the router's bounds.
pub const fn assert_send_sync_static<T: Send + Sync + 'static>() {}

/// A task repository whose reads always fail.
pub struct FailingTasks;

impl TaskRepository for FailingTasks {
    /// Reports a storage outage for every read.
    fn find(&self, _id: TaskId) -> impl Future<Output = Result<Option<Task>, StoreError>> + Send {
        std::future::ready(Err(StoreError))
    }
}

/// An annotation store whose reads always fail.
pub struct FailingAnnotationStore;

impl AnnotationStore for FailingAnnotationStore {
    /// Reports a storage outage for every read.
    fn count(&self, _id: TaskId) -> impl Future<Output = Result<u32, StoreError>> + Send {
        std::future::ready(Err(StoreError))
    }
}
