//! Process construction and I/O task spawning.

use std::process::Stdio;

use tokio::process::{Child, Command};

use yvim_core::ProcessId;

use crate::error::ProcessError;
use crate::process::Process;
use crate::process::stdio::spawn_stdio_tasks;

impl Process {
    pub(crate) fn new(
        id: ProcessId,
        cmd: String,
        args: Vec<String>,
        mut child: Child,
        capture_stdin: bool,
    ) -> Self {
        let (stdout_tx, stdout_rx) = tokio::sync::mpsc::unbounded_channel::<String>();
        let (stderr_tx, stderr_rx) = tokio::sync::mpsc::unbounded_channel::<String>();

        crate::process::stdio::spawn_reader(id, child.stdout.take(), stdout_tx);
        crate::process::stdio::spawn_reader(id, child.stderr.take(), stderr_tx);

        let (stdin_tx, stdin_task) = if capture_stdin {
            spawn_stdio_tasks(id, child.stdin.take())
        } else {
            let _ = child.stdin.take();
            (None, None)
        };

        Self {
            id,
            cmd,
            args,
            child: Some(child),
            stdout_rx: Some(stdout_rx),
            stderr_rx: Some(stderr_rx),
            stdin_tx,
            stdin_task,
            capture_stdin,
            last_status: None,
        }
    }

    /// Spawn a new process directly, piping stdout/stderr and optionally stdin.
    ///
    /// # Errors
    ///
    /// Returns an IO error if the command fails to spawn.
    pub async fn spawn(
        cmd: impl Into<String>,
        args: Vec<String>,
        capture_stdin: bool,
    ) -> Result<Self, ProcessError> {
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
        Ok(Self::new(
            ProcessId::new(0),
            cmd_str,
            args,
            child,
            capture_stdin,
        ))
    }

    /// Returns `true` if stdin was captured when the process was spawned.
    #[must_use]
    pub fn has_stdin(&self) -> bool {
        self.capture_stdin
    }
}
