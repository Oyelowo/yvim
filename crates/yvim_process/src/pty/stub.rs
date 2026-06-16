//! PTY stub for non-Unix platforms.

use std::process::ExitStatus;

use crate::ProcessError;
use crate::pty::PtyHandle;

/// PTY placeholder for platforms where no backend is implemented yet.
pub struct StubPty;

impl StubPty {
    /// Attempting to spawn a PTY on an unsupported platform always fails.
    ///
    /// # Errors
    ///
    /// Always returns [`ProcessError::Pty`].
    pub fn spawn(
        _cmd: impl Into<String>,
        _args: Vec<String>,
        _cwd: Option<std::path::PathBuf>,
        _cols: u16,
        _rows: u16,
    ) -> Result<Self, ProcessError> {
        Err(ProcessError::Pty(
            "PTY is not supported on this platform".to_string(),
        ))
    }
}

impl PtyHandle for StubPty {
    fn write(&self, _data: &[u8]) -> Result<(), ProcessError> {
        Err(ProcessError::Pty("no PTY backend".to_string()))
    }

    fn read_available(&mut self) -> Vec<u8> {
        Vec::new()
    }

    fn resize(&self, _cols: u16, _rows: u16) -> Result<(), ProcessError> {
        Err(ProcessError::Pty("no PTY backend".to_string()))
    }

    fn try_wait(&mut self) -> Result<Option<ExitStatus>, ProcessError> {
        Ok(None)
    }

    fn kill(&mut self) -> Result<(), ProcessError> {
        Ok(())
    }
}
