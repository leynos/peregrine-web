//! The erased constructor is called without its annotations argument.
//!
//! The fixture mounts the real example modules and supplies only the erased
//! task port. The compiler reports the arity error at the call; the reviewed
//! `.stderr` records whether the diagnostic names the annotation port.

#[path = "../../../../examples/service_injection/application/mod.rs"]
mod application;
#[path = "../../../../examples/service_injection/http_adapter/mod.rs"]
mod http_adapter;
#[path = "../../../../examples/service_injection/outbound/mod.rs"]
mod outbound;

use std::sync::Arc;

use application::{
    AnnotationService,
    DynTaskAnnotations,
    DynTaskQueries,
    TaskService,
    Timestamp,
};
use http_adapter::{ErasedTasksResource, TasksResource};
use outbound::{FixedClock, MemoryAnnotations, MemoryTasks};
use peregrine_web::spike::Resource;

fn main() {
    witness_exports();
    let store = Arc::new(MemoryTasks::new([]));
    let clock = Arc::new(FixedClock::new(Timestamp::new(1_700_000_000)));
    let service = Arc::new(TaskService::new(store, clock));
    let tasks: Arc<dyn DynTaskQueries> = service;
    let _resource: Arc<dyn Resource> = Arc::new(ErasedTasksResource::new(tasks));
}

/// Exercises the mounted modules' re-exports so mounting them does not warn.
fn witness_exports() {
    let _: Option<AnnotationService<MemoryAnnotations, MemoryTasks>> = None;
    let _: Option<TasksResource<dyn DynTaskQueries, dyn DynTaskAnnotations>> = None;
    let _ = MemoryAnnotations::new([]);
}
