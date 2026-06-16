//! Query and accessor methods for the process manager.

use yvim_core::ProcessId;

use crate::manager::ProcessManager;
use crate::process::Process;

impl ProcessManager {
    /// Get a reference to a running process.
    pub fn get(&self, id: ProcessId) -> Option<&Process> {
        self.processes.get(&id.0)
    }

    /// Get a mutable reference to a running process.
    pub fn get_mut(&mut self, id: ProcessId) -> Option<&mut Process> {
        self.processes.get_mut(&id.0)
    }

    /// Remove a finished process from tracking without waiting.
    ///
    /// This is useful when you have already reaped the process via
    /// [`reap_zombies`](ProcessManager::reap_zombies).
    pub fn remove(&mut self, id: ProcessId) -> Option<Process> {
        self.processes.remove(&id.0)
    }

    /// Return the number of tracked processes.
    #[must_use]
    pub fn len(&self) -> usize {
        self.processes.len()
    }

    /// Returns `true` if no processes are tracked.
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.processes.is_empty()
    }
}
