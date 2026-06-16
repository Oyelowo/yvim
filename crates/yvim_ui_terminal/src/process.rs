//! Process abstraction for terminal I/O.

use std::collections::VecDeque;
use std::sync::{Arc, Mutex};

use crate::emulator::TerminalError;
use yvim_process::pty::PtyHandle;

/// Abstraction over a child process that a terminal can read from and write to.
///
/// This trait allows unit tests to substitute a mock process instead of spawning
/// a real one.
pub trait ProcessHandle: Send {
    /// Write raw bytes to the process's stdin.
    ///
    /// # Errors
    ///
    /// Returns an error if stdin is unavailable or the write fails.
    fn write_stdin_bytes(&self, data: &[u8]) -> Result<(), TerminalError>;

    /// Read all currently available stdout lines.
    fn read_stdout(&mut self) -> Vec<String>;

    /// Read all currently available stderr lines.
    fn read_stderr(&mut self) -> Vec<String>;

    /// Read all currently available stdout bytes.
    ///
    /// The default implementation reconstructs bytes from [`Self::read_stdout`].
    fn read_stdout_bytes(&mut self) -> Vec<u8> {
        self.read_stdout().join("\n").into_bytes()
    }

    /// Read all currently available stderr bytes.
    ///
    /// The default implementation reconstructs bytes from [`Self::read_stderr`].
    fn read_stderr_bytes(&mut self) -> Vec<u8> {
        self.read_stderr().join("\n").into_bytes()
    }

    /// Resize the pseudo-terminal, if the backend supports it.
    ///
    /// The default implementation is a no-op for pipe-backed processes.
    fn resize(&self, _cols: u16, _rows: u16) -> Result<(), TerminalError> {
        Ok(())
    }
}

impl ProcessHandle for yvim_process::Process {
    fn write_stdin_bytes(&self, data: &[u8]) -> Result<(), TerminalError> {
        yvim_process::Process::write_stdin_bytes(self, data)
            .map_err(|_| TerminalError::StdinNotAvailable)
    }

    fn read_stdout(&mut self) -> Vec<String> {
        yvim_process::Process::read_stdout(self)
    }

    fn read_stderr(&mut self) -> Vec<String> {
        yvim_process::Process::read_stderr(self)
    }
}

/// A PTY-backed process handle for interactive terminal sessions.
///
/// This wraps [`yvim_process::pty::Pty`] and exposes it through the
/// [`ProcessHandle`] trait so that [`TerminalEmulator`](crate::emulator::TerminalEmulator)
/// does not need to know whether the child is pipe- or PTY-backed.
pub struct PtyProcess {
    pty: yvim_process::pty::Pty,
}

impl PtyProcess {
    /// Spawn `cmd` inside a new PTY with the given terminal size.
    ///
    /// # Errors
    ///
    /// Returns an error if the PTY cannot be created or the child fails to spawn.
    pub fn spawn(
        cmd: impl Into<String>,
        args: Vec<String>,
        cwd: Option<std::path::PathBuf>,
        cols: u16,
        rows: u16,
    ) -> Result<Self, TerminalError> {
        let pty = yvim_process::pty::Pty::spawn(cmd.into(), args, cwd, cols, rows)
            .map_err(TerminalError::Spawn)?;
        Ok(Self { pty })
    }
}

impl ProcessHandle for PtyProcess {
    fn write_stdin_bytes(&self, data: &[u8]) -> Result<(), TerminalError> {
        self.pty.write(data).map_err(TerminalError::Spawn)
    }

    fn read_stdout(&mut self) -> Vec<String> {
        let bytes = self.pty.read_available();
        String::from_utf8_lossy(&bytes)
            .lines()
            .map(|l| l.to_string())
            .collect()
    }

    fn read_stderr(&mut self) -> Vec<String> {
        // PTY merges stderr into stdout.
        Vec::new()
    }

    fn read_stdout_bytes(&mut self) -> Vec<u8> {
        self.pty.read_available()
    }

    fn read_stderr_bytes(&mut self) -> Vec<u8> {
        Vec::new()
    }

    fn resize(&self, cols: u16, rows: u16) -> Result<(), TerminalError> {
        self.pty.resize(cols, rows).map_err(TerminalError::Spawn)
    }
}

/// A mock process for unit testing terminal I/O.
#[derive(Clone, Debug, Default)]
pub struct MockProcess {
    stdin: Arc<Mutex<Vec<u8>>>,
    stdout: Arc<Mutex<VecDeque<String>>>,
    stderr: Arc<Mutex<VecDeque<String>>>,
}

impl MockProcess {
    /// Create a new empty mock process.
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// Enqueue a line to be returned by [`ProcessHandle::read_stdout`].
    pub fn push_stdout(&self, line: impl Into<String>) {
        self.stdout.lock().unwrap().push_back(line.into());
    }

    /// Enqueue a line to be returned by [`ProcessHandle::read_stderr`].
    pub fn push_stderr(&self, line: impl Into<String>) {
        self.stderr.lock().unwrap().push_back(line.into());
    }

    /// Return all bytes written via [`ProcessHandle::write_stdin_bytes`].
    #[must_use]
    pub fn written_input(&self) -> Vec<u8> {
        self.stdin.lock().unwrap().clone()
    }
}

impl ProcessHandle for MockProcess {
    fn write_stdin_bytes(&self, data: &[u8]) -> Result<(), TerminalError> {
        self.stdin.lock().unwrap().extend_from_slice(data);
        Ok(())
    }

    fn read_stdout(&mut self) -> Vec<String> {
        let mut out = Vec::new();
        let mut stdout = self.stdout.lock().unwrap();
        while let Some(line) = stdout.pop_front() {
            out.push(line);
        }
        out
    }

    fn read_stderr(&mut self) -> Vec<String> {
        let mut out = Vec::new();
        let mut stderr = self.stderr.lock().unwrap();
        while let Some(line) = stderr.pop_front() {
            out.push(line);
        }
        out
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_mock_process_records_input() {
        let proc = MockProcess::new();
        proc.write_stdin_bytes(b"hello").unwrap();
        assert_eq!(proc.written_input(), b"hello");
    }

    #[test]
    fn test_mock_process_stdout() {
        let mut proc = MockProcess::new();
        proc.push_stdout("line1");
        proc.push_stdout("line2");
        assert_eq!(proc.read_stdout(), vec!["line1", "line2"]);
        assert!(proc.read_stdout().is_empty());
    }

    #[test]
    fn test_mock_process_stderr() {
        let mut proc = MockProcess::new();
        proc.push_stderr("err1");
        proc.push_stderr("err2");
        assert_eq!(proc.read_stderr(), vec!["err1", "err2"]);
        assert!(proc.read_stderr().is_empty());
    }

    #[test]
    fn test_mock_process_records_multiple_writes() {
        let proc = MockProcess::new();
        proc.write_stdin_bytes(b"hello").unwrap();
        proc.write_stdin_bytes(b" ").unwrap();
        proc.write_stdin_bytes(b"world").unwrap();
        assert_eq!(proc.written_input(), b"hello world");
    }

    #[test]
    fn test_mock_process_is_send() {
        fn assert_send<T: Send>() {}
        assert_send::<MockProcess>();
    }
}
