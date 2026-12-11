//! Counting ports that delegate to the specimen's real application services.
//!
//! Each port records how many times it was called and the address of the
//! allocation that answered, so a suite can prove that a resource uses the
//! service instance it was constructed with. The ports are separate from the
//! non-counting fixtures so each integration binary can include just what it
//! uses.

use std::{
    future::Future,
    ptr,
    sync::{
        Arc,
        atomic::{AtomicUsize, Ordering},
    },
};

use super::{TEST_NOW, test_annotations};
use crate::service_injection_specimen::{
    application::{
        AnnotationError,
        AnnotationService,
        RequestContext,
        TaskAnnotations,
        TaskError,
        TaskId,
        TaskQueries,
        TaskService,
        TaskView,
    },
    outbound::{FixedClock, MemoryAnnotations, MemoryTasks},
};

/// A counting port that delegates to a real task service.
pub struct CountingQueries {
    /// The service this port delegates to.
    inner: Arc<TaskService<MemoryTasks, FixedClock>>,
    /// How many times the port was called.
    calls: AtomicUsize,
    /// The address recorded by the most recent call.
    last_address: AtomicUsize,
}

impl CountingQueries {
    /// Wraps one real service in a counting port.
    #[must_use]
    pub fn new(inner: Arc<TaskService<MemoryTasks, FixedClock>>) -> Arc<Self> {
        Arc::new(Self {
            inner,
            calls: AtomicUsize::new(0),
            last_address: AtomicUsize::new(0),
        })
    }

    /// Returns how many times the port was called.
    #[must_use]
    pub fn calls(&self) -> usize { self.calls.load(Ordering::SeqCst) }

    /// Returns the address recorded by the most recent call.
    #[must_use]
    pub fn last_address(&self) -> usize { self.last_address.load(Ordering::SeqCst) }

    /// Records one call from this allocation.
    fn record(&self) {
        self.calls.fetch_add(1, Ordering::SeqCst);
        self.last_address
            .store(ptr::from_ref(self).cast::<()>().addr(), Ordering::SeqCst);
    }
}

impl TaskQueries for CountingQueries {
    fn view<'a>(
        &'a self,
        context: &'a RequestContext,
        id: TaskId,
    ) -> impl Future<Output = Result<TaskView, TaskError>> + Send + 'a {
        self.record();
        // Both ports name this method, because the forward bridge gives every
        // native implementation the erased form. Naming the trait keeps the
        // call on the native delegation.
        TaskQueries::view(self.inner.as_ref(), context, id)
    }
}

/// Builds a counting port over a service reading the supplied store.
#[must_use]
pub fn counting_port(store: &Arc<MemoryTasks>) -> Arc<CountingQueries> {
    let clock = Arc::new(FixedClock::new(TEST_NOW));
    CountingQueries::new(Arc::new(TaskService::new(Arc::clone(store), clock)))
}

/// A counting annotation port that delegates to a real annotation service.
pub struct CountingAnnotations {
    /// The service this port delegates to.
    inner: Arc<AnnotationService<MemoryAnnotations, MemoryTasks>>,
    /// How many times the port was called.
    calls: AtomicUsize,
    /// The address recorded by the most recent call.
    last_address: AtomicUsize,
}

impl CountingAnnotations {
    /// Wraps one real annotation service in a counting port.
    #[must_use]
    pub fn new(inner: Arc<AnnotationService<MemoryAnnotations, MemoryTasks>>) -> Arc<Self> {
        Arc::new(Self {
            inner,
            calls: AtomicUsize::new(0),
            last_address: AtomicUsize::new(0),
        })
    }

    /// Returns how many times the port was called.
    #[must_use]
    pub fn calls(&self) -> usize { self.calls.load(Ordering::SeqCst) }

    /// Returns the address recorded by the most recent call.
    #[must_use]
    pub fn last_address(&self) -> usize { self.last_address.load(Ordering::SeqCst) }

    /// Records one call from this allocation.
    fn record(&self) {
        self.calls.fetch_add(1, Ordering::SeqCst);
        self.last_address
            .store(ptr::from_ref(self).cast::<()>().addr(), Ordering::SeqCst);
    }
}

impl TaskAnnotations for CountingAnnotations {
    fn count<'a>(
        &'a self,
        context: &'a RequestContext,
        id: TaskId,
    ) -> impl Future<Output = Result<u32, AnnotationError>> + Send + 'a {
        self.record();
        // Both ports name this method because the forward bridge gives every
        // native implementation the erased form; name the trait to keep the
        // call on the native delegation.
        TaskAnnotations::count(self.inner.as_ref(), context, id)
    }
}

/// Builds a counting annotation port over a service authorizing against the
/// supplied task store.
#[must_use]
pub fn counting_annotations(store: &Arc<MemoryTasks>) -> Arc<CountingAnnotations> {
    CountingAnnotations::new(test_annotations(store))
}
