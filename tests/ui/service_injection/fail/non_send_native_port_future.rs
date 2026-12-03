//! The native port's future must be `Send` for a spawned invocation.
//!
//! This fixture is `generic_only_native_port` minus the `+ Send` bound on
//! `TaskQueries::view`. The resource's responder future is boxed as `Send` by
//! `async_trait`, so awaiting the unconstrained port future is rejected in
//! `TasksResource::get`.

use std::{future::Future, sync::Arc};

use async_trait::async_trait;
use bytes::Bytes;
use peregrine_web::spike::{
    AllocationId,
    ErasedBody,
    Method,
    Policy,
    RequestView,
    Resource,
    ResourceError,
    ResourceObservation,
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

/// The application-owned native driving port without a `Send` future bound.
trait TaskQueries: Send + Sync {
    /// Returns one task view for the supplied context.
    fn view<'a>(
        &'a self,
        context: &'a RequestContext,
        id: TaskId,
    ) -> impl Future<Output = Result<TaskView, TaskError>> + 'a;
}

/// The concrete task use case.
struct TaskService;

impl TaskQueries for TaskService {
    fn view<'a>(
        &'a self,
        _context: &'a RequestContext,
        id: TaskId,
    ) -> impl Future<Output = Result<TaskView, TaskError>> + 'a {
        async move {
            Ok(TaskView {
                id,
                title: String::from("native"),
            })
        }
    }
}

/// The generic resource over the native port.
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
        _view: RequestView<'_>,
        _body: &mut ErasedBody,
    ) -> Result<ResponseDraft, ResourceError> {
        let context = RequestContext {
            tenant: TenantId(String::from("acme")),
            user: UserId(String::from("ada")),
        };
        let task = self
            .tasks
            .view(&context, TaskId(7))
            .await
            .map_err(|error| ResourceError::Failed {
                message: error.to_string(),
            })?;
        Ok(ResponseDraft::ok(Bytes::from(task.title)))
    }
}

fn main() {
    let resources: Vec<Arc<dyn Resource>> = vec![Arc::new(TasksResource::new(
        Arc::new(TaskService),
        Arc::new(()),
        Policy::Authenticated,
    ))];
    let _ = resources;
}