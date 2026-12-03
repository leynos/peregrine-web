//! The driven clock port.
//!
//! The task use case reads a wall-clock instant for the view it returns. The
//! port is application-owned: the HTTP adapter never supplies a timestamp, and
//! a worker or command-line caller injects its own clock.

use std::{fmt, future::Future};

/// A wall-clock instant in whole seconds since the Unix epoch.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Timestamp(u64);

impl Timestamp {
    /// Creates a timestamp from whole seconds.
    #[must_use]
    pub const fn new(seconds: u64) -> Self { Self(seconds) }
}

impl fmt::Display for Timestamp {
    /// Formats the instant as decimal seconds.
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(formatter, "{}", self.0)
    }
}

/// The driven port for reading the current instant.
pub trait Clock: Send + Sync {
    /// Returns the current instant.
    fn now(&self) -> impl Future<Output = Timestamp> + Send;
}
