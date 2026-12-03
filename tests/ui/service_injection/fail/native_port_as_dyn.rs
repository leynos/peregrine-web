//! A native async port cannot be used as a trait object.
//!
//! This fixture is `erased_only_port` with the native port named as
//! `Arc<dyn TaskQueries>`. A method returning `impl Future` has no single
//! vtable entry, so the type is rejected with `E0038`.

use std::{future::Future, sync::Arc};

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

/// Tries to hold the native port behind a trait object.
fn holds_native_port(_port: Arc<dyn TaskQueries>) {}

fn main() { let _ = holds_native_port; }