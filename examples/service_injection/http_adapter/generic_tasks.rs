//! The generic resource over the native query port (arms G and H).
//!
//! One resource type serves both a concrete service (`S = TaskService<_>`) and
//! the erased object (`S = dyn DynTaskQueries`), and a native or erased
//! annotation port (`A`). Only the constructor arguments and type parameters
//! differ, so the two arms share every other decision.

use std::sync::Arc;

use async_trait::async_trait;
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

use super::{
    super::application::{TaskAnnotations, TaskQueries},
    application_context,
    parse_task_path,
    project,
};

/// A resource that owns one task-query service and one annotation port.
pub struct TasksResource<S: ?Sized, A: ?Sized> {
    /// The application service this resource owns.
    tasks: Arc<S>,
    /// The annotation port this resource owns.
    annotations: Arc<A>,
    /// A per-resource allocation used for observations.
    state: Arc<()>,
    /// The policy this resource declares.
    policy: Policy,
}

impl<S: ?Sized + TaskQueries + 'static, A: ?Sized + TaskAnnotations + 'static> TasksResource<S, A> {
    /// Creates a resource over one application service and one annotation port.
    #[must_use]
    pub const fn new(tasks: Arc<S>, annotations: Arc<A>, state: Arc<()>, policy: Policy) -> Self {
        Self {
            tasks,
            annotations,
            state,
            policy,
        }
    }
}

#[async_trait]
impl<S: ?Sized + TaskQueries + 'static, A: ?Sized + TaskAnnotations + 'static> Resource
    for TasksResource<S, A>
{
    /// Returns the policy captured when the resource was constructed.
    fn policy(&self, _method: Method) -> &Policy { &self.policy }

    /// Reports the resource's own state and its injected service.
    fn observation(&self) -> ResourceObservation {
        ResourceObservation {
            resource: AllocationId::of(&self.state),
            dependency: AllocationId::of(&self.tasks),
            label: "generic",
        }
    }

    /// Parses the request, asks the injected service, and projects the result.
    async fn get(
        &self,
        view: RequestView<'_>,
        _body: &mut ErasedBody,
    ) -> Result<ResponseDraft, ResourceError> {
        let context = match application_context(view) {
            Ok(context) => context,
            Err(rejection) => return Ok(rejection.response()),
        };
        let id = match parse_task_path(view.path()) {
            Ok(id) => id,
            Err(rejection) => return Ok(rejection.response()),
        };
        let result = self.tasks.view(&context, id).await;
        let count = self.annotations.count(&context, id).await;
        Ok(project(id, result, count))
    }
}
