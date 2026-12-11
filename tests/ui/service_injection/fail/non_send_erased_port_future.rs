//! The erased port's boxed future must be `Send`.
//!
//! This fixture is `erased_only_port` minus the `+ Send` bound on `PortFuture`,
//! plus an explicit `require_send` call. The error lands on that call, so the
//! diagnostic names the missing bound rather than an `async_trait` expansion.

use std::{future::Future, pin::Pin};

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

/// A boxed application-owned port future without a `Send` bound.
type PortFuture<'a, T> = Pin<Box<dyn Future<Output = T> + 'a>>;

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

/// Forces its argument to be `Send`, proving the future's bound.
fn require_send<T: Send>(value: T) -> T { value }

fn main() {
    let context = RequestContext {
        tenant: TenantId(String::from("acme")),
        user: UserId(String::from("ada")),
    };
    let service = ErasedService;
    let _future = require_send(service.view(&context, TaskId(7)));
}