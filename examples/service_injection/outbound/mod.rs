//! Outbound adapters for the service-injection specimen.
//!
//! The memory adapter implements the application's driven port. Nothing here
//! imports the inbound adapter, so the dependency direction stays
//! application-ward.

pub mod annotations;
pub mod clock;
pub mod memory;

pub use self::{annotations::MemoryAnnotations, clock::FixedClock, memory::MemoryTasks};
