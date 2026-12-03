//! Application layer of the service-injection specimen.
//!
//! Nothing in this module imports the web framework, an HTTP type, or an
//! adapter module. The ports are application-owned, and the composition root
//! supplies their implementations. This is axiom A1 of the hexagonal
//! application case study, and the layering test enforces it structurally.

pub mod annotations;
pub mod clock;
pub mod context;
pub mod erased_ports;
pub mod tasks;

pub use self::{
    annotations::{AnnotationError, AnnotationService, AnnotationStore, TaskAnnotations},
    clock::{Clock, Timestamp},
    context::{RequestContext, TenantId, UserId},
    erased_ports::{DynTaskAnnotations, DynTaskQueries},
    tasks::{
        StoreError,
        Task,
        TaskError,
        TaskId,
        TaskQueries,
        TaskRepository,
        TaskService,
        TaskView,
    },
};
