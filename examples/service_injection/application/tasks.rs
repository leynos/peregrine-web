//! The task use case, its ports, and its view.
//!
//! [`TaskService`] owns the tenant check, so a non-HTTP caller cannot bypass it
//! by avoiding HTTP middleware. The driven [`TaskRepository`] port is internal
//! to the application; the driving [`TaskQueries`] port declares an explicit
//! `Send` future, because a resource holds the context across that await.

use std::{fmt, future::Future, sync::Arc};

use super::context::{RequestContext, TenantId, UserId};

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
}

impl TaskView {
    /// Creates a per-caller view of one task.
    #[must_use]
    pub fn new(id: TaskId, title: impl Into<String>, viewed_by: UserId) -> Self {
        Self {
            id,
            title: title.into(),
            viewed_by,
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
}

/// The driven port for task storage.
///
/// The repository applies no tenant policy: the use case compares the stored
/// task's tenant with the caller's context, so every entrypoint shares one
/// authorization rule.
pub trait TaskRepository: Send + Sync {
    /// Finds one stored task by identifier.
    fn find(&self, id: TaskId) -> impl Future<Output = Option<Task>> + Send;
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
pub struct TaskService<R: TaskRepository> {
    /// The repository this service reads through.
    repository: Arc<R>,
}

impl<R: TaskRepository> TaskService<R> {
    /// Creates the use case over one repository.
    #[must_use]
    pub const fn new(repository: Arc<R>) -> Self { Self { repository } }
}

impl<R: TaskRepository> TaskQueries for TaskService<R> {
    /// Returns the task when the caller's tenant owns it.
    fn view<'a>(
        &'a self,
        context: &'a RequestContext,
        id: TaskId,
    ) -> impl Future<Output = Result<TaskView, TaskError>> + Send + 'a {
        let repository = &self.repository;
        async move {
            match repository.find(id).await {
                Some(task) if task.tenant() == context.tenant() => Ok(TaskView::new(
                    task.id(),
                    task.title(),
                    context.user().clone(),
                )),
                Some(_) | None => Err(TaskError::NotFound { id }),
            }
        }
    }
}
