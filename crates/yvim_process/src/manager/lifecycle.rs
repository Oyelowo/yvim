//! Process lifecycle operations for the manager.

use std::time::Duration;

use yvim_core::ProcessId;

use crate::error::ProcessError;
use crate::manager::ProcessManager;

impl ProcessManager {
    /// Kill a process by ID.
    ///
    /// # Errors
    ///
    /// Returns an error if the process is not found.
    pub async fn kill(&mut self, id: ProcessId) -> Result<(), ProcessError> {
        if let Some(proc) = self.processes.get_mut(&id.0) {
            proc.kill().await?;
            Ok(())
        } else {
            Err(ProcessError::NotFound(id))
        }
    }

    /// Gracefully terminate a process by ID (SIGTERM on Unix).
    ///
    /// # Errors
    ///
    /// Returns an error if the process is not found.
    pub async fn terminate(&mut self, id: ProcessId) -> Result<(), ProcessError> {
        if let Some(proc) = self.processes.get_mut(&id.0) {
            proc.terminate().await?;
            Ok(())
        } else {
            Err(ProcessError::NotFound(id))
        }
    }

    /// Wait for a process to finish and remove it from tracking.
    ///
    /// # Errors
    ///
    /// Returns an error if the process is not found or has already been waited.
    pub async fn wait(&mut self, id: ProcessId) -> Result<std::process::ExitStatus, ProcessError> {
        if let Some(proc) = self.processes.get_mut(&id.0) {
            let status = proc.wait().await?;
            self.processes.remove(&id.0);
            Ok(status)
        } else {
            Err(ProcessError::NotFound(id))
        }
    }

    /// Wait for a process with a timeout.  If the timeout expires the
    /// process is killed and removed from tracking.
    pub async fn wait_timeout(
        &mut self,
        id: ProcessId,
        timeout: Duration,
    ) -> Result<std::process::ExitStatus, ProcessError> {
        if let Some(proc) = self.processes.get_mut(&id.0) {
            match proc.wait_timeout(timeout).await {
                Ok(status) => {
                    self.processes.remove(&id.0);
                    Ok(status)
                }
                Err(e) => {
                    self.processes.remove(&id.0);
                    Err(e)
                }
            }
        } else {
            Err(ProcessError::NotFound(id))
        }
    }

    /// Kill all tracked processes.
    ///
    /// Errors for individual processes are logged but not propagated.
    pub async fn kill_all(&mut self) -> Result<(), ProcessError> {
        for proc in self.processes.values_mut() {
            if let Err(e) = proc.kill().await {
                tracing::warn!("Failed to kill process {}: {}", proc.id().0, e);
            }
        }
        Ok(())
    }

    /// Kill all tracked processes and reap them, removing them from tracking.
    pub async fn shutdown(&mut self) {
        self.kill_all().await.ok();
        self.reap_zombies().await;
    }

    /// Reap any processes that have already exited, removing them from
    /// tracking and preventing them from becoming zombies.
    pub async fn reap_zombies(&mut self) {
        let mut to_remove = Vec::new();
        for (id, proc) in &mut self.processes {
            match proc.try_wait() {
                Ok(Some(_)) => to_remove.push(*id),
                Ok(None) => {}
                Err(e) => {
                    tracing::warn!("try_wait failed for process {}: {}", id, e);
                    to_remove.push(*id);
                }
            }
        }
        for id in to_remove {
            self.processes.remove(&id);
        }
    }
}
