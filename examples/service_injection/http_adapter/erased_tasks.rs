//! The non-generic resource over the erased query port (arm E).
//!
//! The constructor names the port trait and the resource has no type
//! parameters. It exists to measure whether that boundary is clearer than the
//! generic alternative once one more dependency is added.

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
    super::application::{DynTaskAnnotations, DynTaskQueries},
    application_context,
    parse_task_path,
    project,
};

/// A resource that owns one erased task-query port and one annotation port.
pub struct ErasedTasksResource {
    /// The erased application port this resource owns.
    tasks: Arc<dyn DynTaskQueries>,
    /// The erased annotation port this resource owns.
    annotations: Arc<dyn DynTaskAnnotations>,
    /// A per-resource allocation used for observations.
    state: Arc<()>,
    /// The policy this resource declares.
    policy: Policy,
}

impl ErasedTasksResource {
    /// Creates an erased resource over one application and annotation port.
    #[must_use]
    pub const fn new(
        tasks: Arc<dyn DynTaskQueries>,
        annotations: Arc<dyn DynTaskAnnotations>,
        state: Arc<()>,
        policy: Policy,
    ) -> Self {
        Self {
            tasks,
            annotations,
            state,
            policy,
        }
    }
}

#[async_trait]
impl Resource for ErasedTasksResource {
    /// Returns the policy captured when the resource was constructed.
    fn policy(&self, _method: Method) -> &Policy { &self.policy }

    /// Reports the resource's own state and its erased port.
    fn observation(&self) -> ResourceObservation {
        ResourceObservation {
            resource: AllocationId::of(&self.state),
            dependency: AllocationId::of(&self.tasks),
            label: "erased",
        }
    }

    /// Parses the request, asks the erased port, and projects the result.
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
