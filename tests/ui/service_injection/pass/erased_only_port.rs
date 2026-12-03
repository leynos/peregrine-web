//! Arm E's best case: a service implements the erased port directly.
//!
//! No native trait and no bridge exist, so the resource's constructor names the
//! port trait and the resource has no type parameter. This is also the shape a
//! test double for the erased port takes.

use std::{future::Future, pin::Pin, sync::Arc};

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

/// A boxed application-owned port future.
type PortFuture<'a, T> = Pin<Box<dyn Future<Output = T> + Send + 'a>>;

/// The dyn-compatible application port.
trait DynTaskQueries: Send + Sync {
    /// Returns one task view for the supplied context.
    fn view<'a>(
        &'a self,
        context: &'a RequestContext,
        id: TaskId,
    ) -> PortFuture<'a, Result<TaskView, TaskError>>;
}

/// A service implementing the erased port directly.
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

/// The non-generic resource over the erased port.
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
    let resource: Arc<dyn Resource> = Arc::new(ErasedTasksResource::new(
        Arc::new(ErasedService),
        Arc::new(()),
        Policy::Authenticated,
    ));
    let _ = resource;
}