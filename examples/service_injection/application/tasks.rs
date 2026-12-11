//! The task use case, its ports, and its view.
//!
//! [`TaskService`] owns the tenant check, so a non-HTTP caller cannot bypass it
//! by avoiding HTTP middleware. The driven [`TaskRepository`] port is internal
//! to the application; the driving [`TaskQueries`] port declares an explicit
//! `Send` future, because a resource holds the context across that await.

use std::{fmt, future::Future, sync::Arc};

use super::{
    clock::{Clock, Timestamp},
    context::{RequestContext, TenantId, UserId},
};

/// A driven read store could not answer.
///
/// Both driven ports report this one failure shape: the store could not be
/// read. The type deliberately carries no backend details; an adapter keeps
/// its own diagnostics in logs rather than widening this contract.
#[derive(Clone, Copy, Debug, Eq, PartialEq, thiserror::Error)]
#[error("storage is unavailable")]
pub struct StoreError;

/// A task identifier.
#[derive(Clone, Copy, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
pub struct TaskId(u64);

impl TaskId {
    /// Creates a task identifier from its numeric value.
    #[must_use]
    pub const fn new(value: u64) -> Self { Self(value) }
}

impl fmt::Display for TaskId {
    /// Formats the identifier as its decimal digits.
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(formatter, "{}", self.0)
    }
}

/// A task owned by exactly one tenant.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Task {
    /// The durable task identifier.
    id: TaskId,
    /// The tenant that owns the task.
    tenant: TenantId,
    /// The task title as stored.
    title: String,
}

impl Task {
    /// Creates a stored task.
    #[must_use]
    pub fn new(id: TaskId, tenant: TenantId, title: impl Into<String>) -> Self {
        Self {
            id,
            tenant,
            title: title.into(),
        }
    }

    /// Returns the task identifier.
    #[must_use]
    pub const fn id(&self) -> TaskId { self.id }

    /// Returns the tenant that owns the task.
    #[must_use]
    pub const fn tenant(&self) -> &TenantId { &self.tenant }

    /// Returns the stored title.
    #[must_use]
    pub fn title(&self) -> &str { &self.title }
}

/// The application view of one task for one caller.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct TaskView {
    /// The task identifier.
    id: TaskId,
    /// The task title.
    title: String,
    /// The caller the view was produced for.
    viewed_by: UserId,
    /// The instant the view was produced.
    as_of: Timestamp,
}

impl TaskView {
    /// Creates a per-caller view of one task.
    #[must_use]
    pub fn new(id: TaskId, title: impl Into<String>, viewed_by: UserId, as_of: Timestamp) -> Self {
        Self {
            id,
            title: title.into(),
            viewed_by,
            as_of,
        }
    }

    /// Returns the task identifier.
    #[must_use]
    pub const fn id(&self) -> TaskId { self.id }

    /// Returns the task title.
    #[must_use]
    pub fn title(&self) -> &str { &self.title }

    /// Returns the caller the view was produced for.
    #[must_use]
    pub const fn viewed_by(&self) -> &UserId { &self.viewed_by }

    /// Returns the instant the view was produced.
    #[must_use]
    pub const fn as_of(&self) -> Timestamp { self.as_of }
}

/// A failure reported by the task use case.
#[derive(Clone, Debug, Eq, PartialEq, thiserror::Error)]
pub enum TaskError {
    /// No task with that identifier is visible to the caller's tenant.
    #[error("task {id} was not found")]
    NotFound {
        /// The identifier the caller asked for.
        id: TaskId,
    },
    /// The task store could not be read.
    #[error("storage is unavailable")]
    Unavailable,
}

/// The driven port for task storage.
///
/// The repository applies no tenant policy: the use case compares the stored
/// task's tenant with the caller's context, so every entrypoint shares one
/// authorization rule.
pub trait TaskRepository: Send + Sync {
    /// Finds one stored task by identifier.
    ///
    /// Absence is `Ok(None)`. A store that cannot answer reports
    /// [`StoreError`] rather than disguising the failure as absence.
    fn find(&self, id: TaskId) -> impl Future<Output = Result<Option<Task>, StoreError>> + Send;
}

/// The native driving port for task queries.
pub trait TaskQueries: Send + Sync {
    /// Returns one task view for the supplied application context.
    fn view<'a>(
        &'a self,
        context: &'a RequestContext,
        id: TaskId,
    ) -> impl Future<Output = Result<TaskView, TaskError>> + Send + 'a;
}

/// The concrete task use case.
pub struct TaskService<R: TaskRepository, C: Clock> {
    /// The repository this service reads through.
    repository: Arc<R>,
    /// The clock this service reads the instant from.
    clock: Arc<C>,
}

impl<R: TaskRepository, C: Clock> TaskService<R, C> {
    /// Creates the use case over one repository and clock.
    #[must_use]
    pub const fn new(repository: Arc<R>, clock: Arc<C>) -> Self { Self { repository, clock } }
}

impl<R: TaskRepository, C: Clock> TaskQueries for TaskService<R, C> {
    /// Returns the task when the caller's tenant owns it.
    fn view<'a>(
        &'a self,
        context: &'a RequestContext,
        id: TaskId,
    ) -> impl Future<Output = Result<TaskView, TaskError>> + Send + 'a {
        let repository = &self.repository;
        let clock = &self.clock;
        async move {
            let as_of = clock.now().await;
            match repository.find(id).await {
                Ok(Some(task)) if task.tenant() == context.tenant() => Ok(TaskView::new(
                    task.id(),
                    task.title(),
                    context.user().clone(),
                    as_of,
                )),
                Ok(Some(_) | None) => Err(TaskError::NotFound { id }),
                Err(StoreError) => Err(TaskError::Unavailable),
            }
        }
    }
}
