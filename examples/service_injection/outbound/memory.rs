//! An immutable in-memory task repository.
//!
//! The store is built once at startup and never mutated, so the specimen needs
//! no locking and no unit of work. Roadmap 1.3.2 owns mutation and transaction
//! semantics; this adapter exists to give the use case a real driven port.

use std::{collections::BTreeMap, future};

use super::super::application::{Task, TaskId, TaskRepository};

/// An immutable in-memory task store.
pub struct MemoryTasks {
    /// The stored tasks, keyed by identifier.
    tasks: BTreeMap<TaskId, Task>,
}

impl MemoryTasks {
    /// Creates a store from the tasks it retains.
    #[must_use]
    pub fn new(tasks: impl IntoIterator<Item = Task>) -> Self {
        Self {
            tasks: tasks.into_iter().map(|task| (task.id(), task)).collect(),
        }
    }
}

impl TaskRepository for MemoryTasks {
    /// Finds one stored task without applying tenant policy.
    fn find(&self, id: TaskId) -> impl std::future::Future<Output = Option<Task>> + Send {
        future::ready(self.tasks.get(&id).cloned())
    }
}
