//! A clock that always reports the same instant.
//!
//! The specimen has no real time source; a fixed instant keeps every snapshot
//! and oracle deterministic while still exercising the driven port.

use std::future;

use super::super::application::{Clock, Timestamp};

/// A clock fixed at one instant.
pub struct FixedClock {
    /// The instant this clock always reports.
    now: Timestamp,
}

impl FixedClock {
    /// Creates a clock at one instant.
    #[must_use]
    pub const fn new(now: Timestamp) -> Self { Self { now } }
}

impl Clock for FixedClock {
    /// Returns the fixed instant.
    fn now(&self) -> impl std::future::Future<Output = Timestamp> + Send { future::ready(self.now) }
}
