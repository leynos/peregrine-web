//! The generic constructor is called without its annotations argument.
//!
//! The fixture mounts the real example modules, names the concrete service and
//! annotation types, and supplies only the task service. The compiler reports
//! the arity error at the call; the reviewed `.stderr` records whether the
//! diagnostic names the annotation port.

#[path = "../../../../examples/service_injection/application/mod.rs"]
mod application;
#[path = "../../../../examples/service_injection/http_adapter/mod.rs"]
mod http_adapter;
#[path = "../../../../examples/service_injection/outbound/mod.rs"]
mod outbound;

use std::sync::Arc;

use application::{AnnotationService, TaskService, Timestamp};
use http_adapter::{ErasedTasksResource, TasksResource};
use outbound::{FixedClock, MemoryAnnotations, MemoryTasks};
use peregrine_web::spike::Resource;

fn main() {
    witness_exports();
    let store = Arc::new(MemoryTasks::new([]));
    let clock = Arc::new(FixedClock::new(Timestamp::new(1_700_000_000)));
    let service = Arc::new(TaskService::new(store, clock));
    let _resource: Arc<dyn Resource> =
        Arc::new(
            TasksResource::<_, AnnotationService<MemoryAnnotations, MemoryTasks>>::new(
            service,
        ));
}

/// Exercises the mounted modules' re-exports so mounting them does not warn.
fn witness_exports() {
    let _: Option<ErasedTasksResource> = None;
}
