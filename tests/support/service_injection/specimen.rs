//! Mounts the service-injection specimen's modules for the test binaries.
//!
//! The example is a binary, so tests reach its modules by `#[path]`. Each
//! mounted module keeps its own relative `super::` imports: the example's
//! `main` declares the same four modules at its crate root, and this wrapper
//! declares them at its own root, so the module tree has the same shape in both
//! compilation modes.
//!
//! # Lint scope
//!
//! Several integration binaries include this module through `#[path]`, and each
//! compiles its own copy, so an item that only a sibling binary uses looks
//! unused here. The allowance is confined to this fixture module rather than the
//! whole test crate.

#![allow(
    dead_code,
    reason = "each integration binary includes a different subset of the specimen"
)]

#[path = "../../../examples/service_injection/application/mod.rs"]
pub mod application;

#[path = "../../../examples/service_injection/composition.rs"]
pub mod composition;

#[path = "../../../examples/service_injection/http_adapter/mod.rs"]
pub mod http_adapter;

#[path = "../../../examples/service_injection/outbound/mod.rs"]
pub mod outbound;
