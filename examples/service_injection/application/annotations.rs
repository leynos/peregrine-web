//! The driving annotation-count port and its use case.
//!
//! [`AnnotationService`] re-applies the task use case's tenant rule instead of
//! trusting its caller: it reads the task through the same driven repository,
//! and only counts annotations when the caller's tenant owns the task. A
//! non-HTTP caller therefore cannot obtain a count for another tenant's task by
//! skipping the resource. Read failures stay explicit in both driven ports.

use std::{future::Future, sync::Arc};

use super::{
    context::RequestContext,
    store::StoreError,
    tasks::{TaskId, TaskRepository},
};

/// The driven port for annotation counts.
pub trait AnnotationStore: Send + Sync {
    /// Counts the annotations on one task.
    ///
    /// A store that cannot answer reports [`StoreError`] rather than returning
    /// a misleading zero.
    fn count(&self, id: TaskId) -> impl Future<Output = Result<u32, StoreError>> + Send;
}

/// A failure reported by the annotation use case.
#[derive(Clone, Copy, Debug, Eq, PartialEq, thiserror::Error)]
pub enum AnnotationError {
    /// No task with that identifier is visible to the caller's tenant.
    #[error("the task is not visible to the caller")]
    NotFound,
    /// Task or annotation storage could not be read.
    #[error("storage is unavailable")]
    Unavailable,
}

/// The driving port for annotation counts.
pub trait TaskAnnotations: Send + Sync {
    /// Counts the annotations on one task for the supplied context.
    fn count<'a>(
        &'a self,
        context: &'a RequestContext,
        id: TaskId,
    ) -> impl Future<Output = Result<u32, AnnotationError>> + Send + 'a;
}

/// The concrete annotation-count use case.
pub struct AnnotationService<R: AnnotationStore, T: TaskRepository> {
    /// The store this service counts through.
    store: Arc<R>,
    /// The repository this service authorizes against.
    tasks: Arc<T>,
}

impl<R: AnnotationStore, T: TaskRepository> AnnotationService<R, T> {
    /// Creates the use case over one annotation store and one task repository.
    #[must_use]
    pub const fn new(store: Arc<R>, tasks: Arc<T>) -> Self { Self { store, tasks } }
}

impl<R: AnnotationStore, T: TaskRepository> TaskAnnotations for AnnotationService<R, T> {
    /// Returns the count when the caller's tenant owns the task.
    fn count<'a>(
        &'a self,
        context: &'a RequestContext,
        id: TaskId,
    ) -> impl Future<Output = Result<u32, AnnotationError>> + Send + 'a {
        let store = &self.store;
        let tasks = &self.tasks;
        async move {
            match tasks.find(id).await {
                Ok(Some(task)) if task.tenant() == context.tenant() => store
                    .count(id)
                    .await
                    .map_err(|StoreError| AnnotationError::Unavailable),
                Ok(Some(_) | None) => Err(AnnotationError::NotFound),
                Err(StoreError) => Err(AnnotationError::Unavailable),
            }
        }
    }
}
