//! Process manager for spawning, tracking, and reaping child processes.

use std::collections::HashMap;

use crate::process::Process;

pub(crate) mod lifecycle;
pub(crate) mod query;
pub(crate) mod spawn;
pub(crate) mod tests;

/// Tracks running child processes and provides lifecycle management.
///
/// The manager assigns monotonically increasing IDs and prevents zombie
/// processes by exposing [`reap_zombies`](Self::reap_zombies).
pub struct ProcessManager {
    pub(crate) next_id: u64,
    pub(crate) processes: HashMap<u64, Process>,
}

impl Default for ProcessManager {
    fn default() -> Self {
        Self::new()
    }
}

impl ProcessManager {
    /// Create a new empty manager.
    #[must_use]
    pub fn new() -> Self {
        Self {
            next_id: 1,
            processes: HashMap::new(),
        }
    }
}
