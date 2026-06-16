//! Process spawning helpers for the manager.

use std::process::Stdio;

use tokio::process::Command;

use yvim_core::ProcessId;

use crate::error::ProcessError;
use crate::manager::ProcessManager;
use crate::process::Process;

impl ProcessManager {
    /// Spawn a new process with stdout and stderr captured.
    ///
    /// Stdin is closed (null).  Use [`spawn_with_stdin`](Self::spawn_with_stdin)
    /// if you need to send data to the child.
    ///
    /// # Errors
    ///
    /// Returns an IO error if the command fails to spawn.
    pub async fn spawn(
        &mut self,
        cmd: impl Into<String>,
        args: Vec<String>,
    ) -> Result<ProcessId, ProcessError> {
        self.spawn_internal(cmd, args, false).await
    }

    /// Spawn a new process with stdin, stdout, and stderr all piped.
    ///
    /// # Errors
    ///
    /// Returns an IO error if the command fails to spawn.
    pub async fn spawn_with_stdin(
        &mut self,
        cmd: impl Into<String>,
        args: Vec<String>,
    ) -> Result<ProcessId, ProcessError> {
        self.spawn_internal(cmd, args, true).await
    }

    pub(crate) async fn spawn_internal(
        &mut self,
        cmd: impl Into<String>,
        args: Vec<String>,
        capture_stdin: bool,
    ) -> Result<ProcessId, ProcessError> {
        let cmd_str = cmd.into();
        let mut command = Command::new(&cmd_str);
        command
            .args(&args)
            .stdout(Stdio::piped())
            .stderr(Stdio::piped());

        if capture_stdin {
            command.stdin(Stdio::piped());
        } else {
            command.stdin(Stdio::null());
        }

        let child = command.spawn()?;
        let id = ProcessId::new(self.next_id);
        self.next_id += 1;

        let process = Process::new(id, cmd_str, args, child, capture_stdin);
        self.processes.insert(id.0, process);
        Ok(id)
    }
}
