//! A service cannot implement both port styles while the forward bridge exists.
//!
//! This fixture is `heterogeneous_service_storage` with one service that
//! implements `TaskQueries` and `DynTaskQueries` directly. The forward bridge
//! already supplies `DynTaskQueries` for every sized `TaskQueries`
//! implementation, so the explicit implementation conflicts (`E0119`). That
//! conflict is the forward bridge's real cost.

use std::{future::Future, pin::Pin, sync::Arc};

use async_trait::async_trait;
use bytes::Bytes;
use peregrine_web::spike::{
    AdmissionRequest,
    AllocationId,
    Decision,
    ErasedBody,
    Identity,
    Method,
    Policy,
    PolicyEnforcer,
    RegisteredResource,
    RequestView,
    Resource,
    ResourceError,
    ResourceObservation,
    ResourceRunner,
    ResponseDraft,
};

/// An application tenant identifier.
#[derive(Clone, Debug, Eq, PartialEq)]
struct TenantId(String);

/// An application user identifier.
#[derive(Clone, Debug, Eq, PartialEq)]
struct UserId(String);

/// The application-owned request context.
#[derive(Clone, Debug, Eq, PartialEq)]
struct RequestContext {
    /// The tenant the caller acts for.
    tenant: TenantId,
    /// The authenticated user.
    user: UserId,
}

/// A task identifier.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
struct TaskId(u64);

/// A task rendered as the application sees it.
#[derive(Clone, Debug, Eq, PartialEq)]
struct TaskView {
    /// The task identifier.
    id: TaskId,
    /// The task title.
    title: String,
}

/// A failure reported by the task use case.
#[derive(Clone, Debug, Eq, PartialEq, thiserror::Error)]
enum TaskError {
    /// The task does not exist for this tenant.
    #[error("task {id:?} was not found")]
    NotFound {
        /// The identifier the caller asked for.
        id: TaskId,
    },
}

/// The application-owned native driving port.
trait TaskQueries: Send + Sync {
    /// Returns one task view for the supplied context.
    fn view<'a>(
        &'a self,
        context: &'a RequestContext,
        id: TaskId,
    ) -> impl Future<Output = Result<TaskView, TaskError>> + Send + 'a;
}

/// A boxed application-owned port future.
type PortFuture<'a, T> = Pin<Box<dyn Future<Output = T> + Send + 'a>>;

/// The dyn-compatible form of [`TaskQueries`].
trait DynTaskQueries: Send + Sync {
    /// Returns one task view for the supplied context.
    fn view<'a>(
        &'a self,
        context: &'a RequestContext,
        id: TaskId,
    ) -> PortFuture<'a, Result<TaskView, TaskError>>;
}

/// The forward bridge: every sized native implementation is an erased port.
impl<T: TaskQueries> DynTaskQueries for T {
    fn view<'a>(
        &'a self,
        context: &'a RequestContext,
        id: TaskId,
    ) -> PortFuture<'a, Result<TaskView, TaskError>> {
        Box::pin(TaskQueries::view(self, context, id))
    }
}

/// The reverse bridge: the erased object satisfies the native port.
impl TaskQueries for dyn DynTaskQueries {
    fn view<'a>(
        &'a self,
        context: &'a RequestContext,
        id: TaskId,
    ) -> impl Future<Output = Result<TaskView, TaskError>> + Send + 'a {
        DynTaskQueries::view(self, context, id)
    }
}

/// The concrete task use case (arms G and H).
struct TaskService;

impl TaskQueries for TaskService {
    fn view<'a>(
        &'a self,
        _context: &'a RequestContext,
        id: TaskId,
    ) -> impl Future<Output = Result<TaskView, TaskError>> + Send + 'a {
        async move {
            Ok(TaskView {
                id,
                title: String::from("native"),
            })
        }
    }
}

/// A service implementing the erased port directly (arm E's best case).
struct ErasedService;

impl DynTaskQueries for ErasedService {
    fn view<'a>(
        &'a self,
        _context: &'a RequestContext,
        id: TaskId,
    ) -> PortFuture<'a, Result<TaskView, TaskError>> {
        Box::pin(async move {
            Ok(TaskView {
                id,
                title: String::from("erased"),
            })
        })
    }
}

/// A service that tries to implement both port styles at once.
struct DualService;

impl TaskQueries for DualService {
    fn view<'a>(
        &'a self,
        _context: &'a RequestContext,
        id: TaskId,
    ) -> impl Future<Output = Result<TaskView, TaskError>> + Send + 'a {
        async move {
            Ok(TaskView {
                id,
                title: String::from("dual"),
            })
        }
    }
}

impl DynTaskQueries for DualService {
    fn view<'a>(
        &'a self,
        _context: &'a RequestContext,
        id: TaskId,
    ) -> PortFuture<'a, Result<TaskView, TaskError>> {
        Box::pin(async move {
            Ok(TaskView {
                id,
                title: String::from("dual"),
            })
        })
    }
}

/// Builds the application context one request acts for.
fn context_for(_view: RequestView<'_>) -> RequestContext {
    RequestContext {
        tenant: TenantId(String::from("acme")),
        user: UserId(String::from("ada")),
    }
}

/// Projects a use-case result into an HTTP response.
fn project(result: Result<TaskView, TaskError>) -> Result<ResponseDraft, ResourceError> {
    result
        .map(|task| ResponseDraft::ok(Bytes::from(task.title)))
        .map_err(|error| ResourceError::Failed {
            message: error.to_string(),
        })
}

/// The generic resource over either storage option (arms G and H).
struct TasksResource<S: ?Sized> {
    /// The application service this resource owns.
    tasks: Arc<S>,
    /// A per-resource allocation used for observations.
    state: Arc<()>,
    /// The policy this resource declares.
    policy: Policy,
}

impl<S: ?Sized + TaskQueries + 'static> TasksResource<S> {
    /// Creates a resource over one application service.
    fn new(tasks: Arc<S>, state: Arc<()>, policy: Policy) -> Self {
        Self {
            tasks,
            state,
            policy,
        }
    }
}

#[async_trait]
impl<S: ?Sized + TaskQueries + 'static> Resource for TasksResource<S> {
    fn policy(&self, _method: Method) -> &Policy { &self.policy }

    fn observation(&self) -> ResourceObservation {
        ResourceObservation {
            resource: AllocationId::of(&self.state),
            dependency: AllocationId::of(&self.tasks),
            label: "generic",
        }
    }

    async fn get(
        &self,
        view: RequestView<'_>,
        _body: &mut ErasedBody,
    ) -> Result<ResponseDraft, ResourceError> {
        let context = context_for(view);
        let id = TaskId(7);
        project(self.tasks.view(&context, id).await)
    }
}

/// The non-generic resource over the erased port (arm E).
struct ErasedTasksResource {
    /// The erased application port this resource owns.
    tasks: Arc<dyn DynTaskQueries>,
    /// A per-resource allocation used for observations.
    state: Arc<()>,
    /// The policy this resource declares.
    policy: Policy,
}

impl ErasedTasksResource {
    /// Creates an erased resource over one application port.
    fn new(tasks: Arc<dyn DynTaskQueries>, state: Arc<()>, policy: Policy) -> Self {
        Self {
            tasks,
            state,
            policy,
        }
    }
}

#[async_trait]
impl Resource for ErasedTasksResource {
    fn policy(&self, _method: Method) -> &Policy { &self.policy }

    fn observation(&self) -> ResourceObservation {
        ResourceObservation {
            resource: AllocationId::of(&self.state),
            dependency: AllocationId::of(&self.tasks),
            label: "erased",
        }
    }

    async fn get(
        &self,
        view: RequestView<'_>,
        _body: &mut ErasedBody,
    ) -> Result<ResponseDraft, ResourceError> {
        let context = context_for(view);
        let id = TaskId(7);
        project(self.tasks.view(&context, id).await)
    }
}

/// An enforcer that permits every authenticated principal.
struct PermitAll;

#[async_trait]
impl PolicyEnforcer for PermitAll {
    async fn admit(&self, _request: AdmissionRequest<'_>) -> Decision { Decision::Permit }
}

/// Forces its argument to be `Send`, proving the future's bound.
fn require_send<T: Send>(value: T) -> T { value }

/// Witnesses that a native port future is `Send` in generic code.
fn witness_native<S: TaskQueries>(service: &S, context: &RequestContext) {
    let _future = require_send(service.view(context, TaskId(7)));
}

/// Witnesses that an erased port future is `Send` behind the trait object.
fn witness_erased(port: &dyn DynTaskQueries, context: &RequestContext) {
    let _future = require_send(port.view(context, TaskId(7)));
}

/// Witnesses that an invocation future over any arm is `Send`.
async fn witness_invoke(
    runner: &ResourceRunner,
    registered: &RegisteredResource,
    body: &mut ErasedBody,
) {
    let headers = http::HeaderMap::new();
    let identity = Identity::new("acme:ada");
    let view = RequestView::new(Method::Get, "/tasks/7", &headers, Some(&identity));
    let outcome = require_send(runner.invoke(registered, view, body)).await;
    let _observed = outcome.responded().is_some();
}

fn main() {
    let resources: Vec<Arc<dyn Resource>> = vec![
        Arc::new(TasksResource::new(
            Arc::new(TaskService),
            Arc::new(()),
            Policy::Authenticated,
        )),
        Arc::new(TasksResource::new(
            Arc::new(TaskService) as Arc<dyn DynTaskQueries>,
            Arc::new(()),
            Policy::Authenticated,
        )),
        Arc::new(ErasedTasksResource::new(
            Arc::new(ErasedService),
            Arc::new(()),
            Policy::Authenticated,
        )),
    ];
    let runner = ResourceRunner::with_enforcer(Arc::new(PermitAll));
    let registered: Vec<RegisteredResource> = resources
        .into_iter()
        .filter_map(|resource| runner.register(resource, Method::Get).ok())
        .collect();
    let _kept = (runner, registered);
}
