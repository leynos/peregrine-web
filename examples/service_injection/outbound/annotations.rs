//! An immutable in-memory annotation store.
//!
//! The specimen needs a deterministic count per task, not a mutable annotation
//! model. Roadmap 1.3.2 owns mutation and unit-of-work semantics.

#![expect(
    dead_code,
    reason = "the arm commits that follow are this module's first consumers"
)]

use std::{collections::BTreeMap, future};

use super::super::application::{AnnotationStore, TaskId};

/// An immutable in-memory annotation store.
pub struct MemoryAnnotations {
    /// The annotation counts keyed by task.
    counts: BTreeMap<TaskId, u32>,
}

impl MemoryAnnotations {
    /// Creates a store from its counts.
    #[must_use]
    pub fn new(counts: impl IntoIterator<Item = (TaskId, u32)>) -> Self {
        Self {
            counts: counts.into_iter().collect(),
        }
    }
}

impl AnnotationStore for MemoryAnnotations {
    /// Returns the stored count, or zero for a task with no annotations.
    fn count(&self, id: TaskId) -> impl Future<Output = u32> + Send {
        future::ready(self.counts.get(&id).copied().unwrap_or(0))
    }
}
