//! The driving annotation-count port and its use case.
//!
//! The task view is authorized by the task use case before this port is called,
//! so the count is only ever requested for a task the caller's tenant can see.
//! The port still receives the context so a later implementation can apply its
//! own policy.

#![expect(
    dead_code,
    reason = "the arm commits that follow are this module's first consumers"
)]

use std::{future::Future, sync::Arc};

use super::{context::RequestContext, tasks::TaskId};

/// The driven port for annotation counts.
pub trait AnnotationStore: Send + Sync {
    /// Counts the annotations on one task.
    fn count(&self, id: TaskId) -> impl Future<Output = u32> + Send;
}

/// The driving port for annotation counts.
pub trait TaskAnnotations: Send + Sync {
    /// Counts the annotations on one task for the supplied context.
    fn count<'a>(
        &'a self,
        context: &'a RequestContext,
        id: TaskId,
    ) -> impl Future<Output = u32> + Send + 'a;
}

/// The concrete annotation-count use case.
pub struct AnnotationService<R: AnnotationStore> {
    /// The store this service counts through.
    store: Arc<R>,
}

impl<R: AnnotationStore> AnnotationService<R> {
    /// Creates the use case over one store.
    #[must_use]
    pub const fn new(store: Arc<R>) -> Self { Self { store } }
}

impl<R: AnnotationStore> TaskAnnotations for AnnotationService<R> {
    /// Returns the count for one task.
    fn count<'a>(
        &'a self,
        _context: &'a RequestContext,
        id: TaskId,
    ) -> impl Future<Output = u32> + Send + 'a {
        self.store.count(id)
    }
}
