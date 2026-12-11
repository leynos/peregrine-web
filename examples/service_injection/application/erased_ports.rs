//! Typed erasure for the native task-query port.
//!
//! A method returning `impl Future` has no single vtable entry, so the native
//! port is not dyn-compatible. This module gives the application one boxed
//! future alias with an explicit `Send` bound, a dyn-compatible port, and the
//! two bridges that translate between the forms.
//!
//! The forward bridge keeps its implicit `Sized` bound on purpose: removing it
//! would overlap the compiler's built-in implementation of a trait for its own
//! trait object, and the reverse bridge relies on that built-in implementation
//! to make `dyn DynTaskQueries` usable where the native port is required.

use std::{future::Future, pin::Pin};

use super::{
    annotations::{AnnotationError, TaskAnnotations},
    context::RequestContext,
    tasks::{TaskError, TaskId, TaskQueries, TaskView},
};

/// A boxed application-owned port future with an explicit `Send` bound.
pub type PortFuture<'a, T> = Pin<Box<dyn Future<Output = T> + Send + 'a>>;

/// The dyn-compatible form of [`TaskQueries`].
pub trait DynTaskQueries: Send + Sync {
    /// Returns one task view for the supplied application context.
    fn view<'a>(
        &'a self,
        context: &'a RequestContext,
        id: TaskId,
    ) -> PortFuture<'a, Result<TaskView, TaskError>>;
}

/// The forward bridge: every sized native implementation is an erased port.
impl<T: TaskQueries> DynTaskQueries for T {
    /// Boxes the native implementation's future behind the erased port.
    fn view<'a>(
        &'a self,
        context: &'a RequestContext,
        id: TaskId,
    ) -> PortFuture<'a, Result<TaskView, TaskError>> {
        Box::pin(TaskQueries::view(self, context, id))
    }
}

/// The dyn-compatible form of [`TaskAnnotations`].
pub trait DynTaskAnnotations: Send + Sync {
    /// Counts the annotations on one task for the supplied context.
    fn count<'a>(
        &'a self,
        context: &'a RequestContext,
        id: TaskId,
    ) -> PortFuture<'a, Result<u32, AnnotationError>>;
}

/// The forward bridge: every sized native annotation port is erased.
impl<T: TaskAnnotations> DynTaskAnnotations for T {
    /// Boxes the native implementation's future behind the erased port.
    fn count<'a>(
        &'a self,
        context: &'a RequestContext,
        id: TaskId,
    ) -> PortFuture<'a, Result<u32, AnnotationError>> {
        Box::pin(TaskAnnotations::count(self, context, id))
    }
}

/// The reverse bridge: the erased annotation object satisfies the native port.
impl TaskAnnotations for dyn DynTaskAnnotations {
    /// Returns the erased port's future where the native port is expected.
    fn count<'a>(
        &'a self,
        context: &'a RequestContext,
        id: TaskId,
    ) -> impl Future<Output = Result<u32, AnnotationError>> + Send + 'a {
        DynTaskAnnotations::count(self, context, id)
    }
}

/// The reverse bridge: the erased object satisfies the native port.
impl TaskQueries for dyn DynTaskQueries {
    /// Returns the erased port's future where the native port is expected.
    fn view<'a>(
        &'a self,
        context: &'a RequestContext,
        id: TaskId,
    ) -> impl Future<Output = Result<TaskView, TaskError>> + Send + 'a {
        DynTaskQueries::view(self, context, id)
    }
}
