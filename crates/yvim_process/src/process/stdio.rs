//! Stdout, stderr, and stdin handling for a [`Process`].

use tokio::io::{AsyncBufReadExt, AsyncWriteExt, BufReader};
use tokio::process::{ChildStderr, ChildStdin, ChildStdout};
use tokio::sync::mpsc;

use yvim_core::ProcessId;

use crate::error::ProcessError;
use crate::process::Process;

/// Spawn a line reader into an unbounded channel.
pub(crate) fn spawn_reader(
    id: ProcessId,
    stream: Option<impl AsyncReadLineStream>,
    tx: mpsc::UnboundedSender<String>,
) {
    let Some(stream) = stream else {
        return;
    };
    tokio::spawn(async move {
        let mut reader = BufReader::new(stream);
        let mut line = String::new();
        loop {
            line.clear();
            match reader.read_line(&mut line).await {
                Ok(0) => break,
                Ok(_) => {
                    let trimmed = line.trim_end_matches('\n').trim_end_matches('\r');
                    if tx.send(trimmed.to_string()).is_err() {
                        break;
                    }
                }
                Err(e) => {
                    tracing::warn!("stdio read error for process {}: {}", id.0, e);
                    break;
                }
            }
        }
    });
}

/// Trait alias helper so `spawn_reader` accepts stdout/stderr handles.
pub(crate) trait AsyncReadLineStream: tokio::io::AsyncRead + Unpin + Send + 'static {}
impl AsyncReadLineStream for ChildStdout {}
impl AsyncReadLineStream for ChildStderr {}

/// Build the optional stdin writer task.
pub(crate) fn spawn_stdio_tasks(
    id: ProcessId,
    stdin: Option<ChildStdin>,
) -> (
    Option<mpsc::UnboundedSender<Vec<u8>>>,
    Option<tokio::task::JoinHandle<()>>,
) {
    let Some(stdin) = stdin else {
        return (None, None);
    };

    let (tx, mut rx) = mpsc::unbounded_channel::<Vec<u8>>();
    let task = tokio::spawn(async move {
        let mut stdin = stdin;
        while let Some(data) = rx.recv().await {
            if stdin.write_all(&data).await.is_err() {
                break;
            }
            if stdin.flush().await.is_err() {
                break;
            }
        }
        tracing::debug!("stdin writer for process {} closed", id.0);
    });

    (Some(tx), Some(task))
}

impl Process {
    /// Read all currently available lines from stdout.
    ///
    /// This is non-blocking.
    #[must_use]
    pub fn read_stdout(&mut self) -> Vec<String> {
        let mut lines = Vec::new();
        if let Some(ref mut rx) = self.stdout_rx {
            while let Ok(line) = rx.try_recv() {
                lines.push(line);
            }
        }
        lines
    }

    /// Read all currently available lines from stderr.
    ///
    /// This is non-blocking.
    #[must_use]
    pub fn read_stderr(&mut self) -> Vec<String> {
        let mut lines = Vec::new();
        if let Some(ref mut rx) = self.stderr_rx {
            while let Ok(line) = rx.try_recv() {
                lines.push(line);
            }
        }
        lines
    }

    /// Write a line to the process's stdin.
    ///
    /// A trailing newline is appended automatically.
    ///
    /// # Errors
    ///
    /// Returns [`ProcessError::StdinNotAvailable`] if stdin was not piped.
    pub fn write_stdin(&self, line: &str) -> Result<(), ProcessError> {
        if let Some(ref tx) = self.stdin_tx {
            let mut data = line.as_bytes().to_vec();
            data.push(b'\n');
            tx.send(data).map_err(|_| ProcessError::StdinNotAvailable)
        } else {
            Err(ProcessError::StdinNotAvailable)
        }
    }

    /// Write raw bytes to the process's stdin.
    ///
    /// # Errors
    ///
    /// Returns [`ProcessError::StdinNotAvailable`] if stdin was not piped.
    pub fn write_stdin_bytes(&self, data: &[u8]) -> Result<(), ProcessError> {
        if let Some(ref tx) = self.stdin_tx {
            tx.send(data.to_vec())
                .map_err(|_| ProcessError::StdinNotAvailable)
        } else {
            Err(ProcessError::StdinNotAvailable)
        }
    }
}
