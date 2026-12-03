//! A service backed by `Rc` cannot satisfy the port's `Send + Sync` bounds.
//!
//! This fixture is `generic_only_native_port` with an `Rc` field in the
//! service. The error lands on the `TaskQueries` implementation, whose
//! supertraits require `Send + Sync`.

use std::{future::Future, rc::Rc, sync::Arc};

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

/// A service that shares its state with `Rc`.
struct RcService {
    /// Shared state that is neither `Send` nor `Sync`.
    shared: Rc<String>,
}

impl TaskQueries for RcService {
    fn view<'a>(
        &'a self,
        _context: &'a RequestContext,
        id: TaskId,
    ) -> impl Future<Output = Result<TaskView, TaskError>> + Send + 'a {
        async move {
            Ok(TaskView {
                id,
                title: String::from("rc"),
            })
        }
    }
}

fn main() {
    let service = Arc::new(RcService {
        shared: Rc::new(String::from("shared")),
    });
    let _ = service;
}