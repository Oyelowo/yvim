//! Process lifecycle: kill, terminate, wait, and reap.

use std::time::Duration;

use crate::error::ProcessError;
use crate::process::Process;

impl Process {
    /// Kill the process immediately (SIGKILL on Unix) and reap it.
    ///
    /// # Errors
    ///
    /// Returns an error if the process has already been waited on.
    pub async fn kill(&mut self) -> Result<(), ProcessError> {
        match self.child.take() {
            Some(mut child) => {
                let _ = child.kill().await;
                let _ = child.wait().await;
                Ok(())
            }
            None => Err(ProcessError::AlreadyWaited),
        }
    }

    /// Send a graceful termination request (SIGTERM on Unix, falls back to kill).
    #[cfg(unix)]
    pub async fn terminate(&mut self) -> Result<(), ProcessError> {
        let pid = self.child.as_ref().and_then(|c| c.id());
        if let Some(pid) = pid {
            let result = unsafe { libc::kill(pid as i32, libc::SIGTERM) };
            if result == 0 {
                let deadline = tokio::time::Instant::now() + Duration::from_secs(5);
                loop {
                    match self.try_wait() {
                        Ok(Some(_)) => return Ok(()),
                        Ok(None) => {
                            if tokio::time::Instant::now() >= deadline {
                                break;
                            }
                            tokio::time::sleep(Duration::from_millis(50)).await;
                        }
                        Err(e) => return Err(e),
                    }
                }
            }
        }
        self.kill().await
    }

    /// On non-Unix platforms, `terminate` is equivalent to `kill`.
    #[cfg(not(unix))]
    pub async fn terminate(&mut self) -> Result<(), ProcessError> {
        self.kill().await
    }

    /// Wait for the process to finish and return its exit status.
    ///
    /// This reaps the child, preventing it from becoming a zombie.
    ///
    /// # Errors
    ///
    /// Returns an error if the process has already been waited on.
    pub async fn wait(&mut self) -> Result<std::process::ExitStatus, ProcessError> {
        // If the process was already reaped (e.g. by `terminate` or `try_wait`),
        // return the cached exit status instead of `AlreadyWaited`.
        if let Some(status) = self.last_status {
            return Ok(status);
        }
        match self.child.take() {
            Some(mut child) => {
                let status = child.wait().await?;
                self.last_status = Some(status);
                let _ = self.read_stdout();
                let _ = self.read_stderr();
                Ok(status)
            }
            None => Err(ProcessError::AlreadyWaited),
        }
    }

    /// Wait for the process with a timeout.  If the timeout expires the
    /// process is killed.
    ///
    /// # Errors
    ///
    /// Returns [`ProcessError::Timeout`] if the deadline is exceeded.
    pub async fn wait_timeout(
        &mut self,
        timeout: Duration,
    ) -> Result<std::process::ExitStatus, ProcessError> {
        let deadline = tokio::time::Instant::now() + timeout;
        loop {
            match self.try_wait() {
                Ok(Some(status)) => return Ok(status),
                Ok(None) => {
                    if tokio::time::Instant::now() >= deadline {
                        self.kill().await?;
                        return Err(ProcessError::Timeout);
                    }
                    tokio::time::sleep(Duration::from_millis(10)).await;
                }
                Err(e) => return Err(e),
            }
        }
    }

    /// Non-blocking check whether the process has exited.
    ///
    /// Returns `None` if the process is still running.
    /// On success the child is consumed to prevent zombies.
    ///
    /// # Errors
    ///
    /// Returns an error if the process has already been waited on.
    pub fn try_wait(&mut self) -> Result<Option<std::process::ExitStatus>, ProcessError> {
        match self.child.as_mut() {
            Some(child) => {
                let status = child.try_wait()?;
                if let Some(s) = status {
                    self.last_status = Some(s);
                    let _ = self.child.take();
                    let _ = self.read_stdout();
                    let _ = self.read_stderr();
                }
                Ok(status)
            }
            None => Err(ProcessError::AlreadyWaited),
        }
    }
}

impl Drop for Process {
    fn drop(&mut self) {
        // Ensure the child is reaped even if the caller forgot to wait/kill.
        // `tokio::process::Child` drop will kill the process, but we also
        // abort any outstanding stdin task so the pipe closes promptly.
        if let Some(task) = self.stdin_task.take() {
            task.abort();
        }
        if self.child.is_some() {
            // Spawn a best-effort reap on a runtime if one is available.
            // Synchronous drop cannot `.await`, so we rely on tokio's Child
            // drop to send SIGKILL; this branch just makes the intent explicit.
            tracing::debug!("Process {} dropped without explicit wait/kill", self.id.0);
        }
    }
}
