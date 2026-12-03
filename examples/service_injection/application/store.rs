//! The shared failure type for application-driven stores.
//!
//! Both driven read ports report the same failure shape: the store could not
//! be read. Keeping one small type avoids two identical error enums and lets
//! the use cases treat any storage outage uniformly. The type deliberately
//! carries no backend details; an adapter keeps its own diagnostics in logs
//! rather than widening this application-facing contract.

/// A driven read store could not answer.
#[derive(Clone, Copy, Debug, Eq, PartialEq, thiserror::Error)]
#[error("storage is unavailable")]
pub struct StoreError;
