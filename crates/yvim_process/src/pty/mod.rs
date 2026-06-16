//! Pseudo-terminal (PTY) support for running interactive processes.
//!
//! The public entry point is [`Pty::spawn`], which returns a platform-specific
//! handle. On Unix this uses `posix_openpt` + `fork` + `exec`. On Windows this
//! uses the ConPTY API (`CreatePseudoConsole`).

#[cfg(windows)]
mod windows;
#[cfg(windows)]
pub use windows::WindowsPty as Pty;

#[cfg(all(unix, not(windows)))]
mod unix;
#[cfg(all(unix, not(windows)))]
pub use unix::UnixPty as Pty;

#[cfg(not(any(unix, windows)))]
mod stub;
#[cfg(not(any(unix, windows)))]
pub use stub::StubPty as Pty;

use std::process::ExitStatus;

/// Common operations every PTY backend must provide.
///
/// Backends are intentionally low-level: they own the child process and the
/// master side of the terminal, expose raw byte I/O, and allow resizing.
pub trait PtyHandle: Send {
    /// Write raw bytes to the PTY input.
    ///
    /// # Errors
    ///
    /// Returns an error if the write fails (e.g. the child has exited).
    fn write(&self, data: &[u8]) -> Result<(), crate::ProcessError>;

    /// Read all bytes currently available from the PTY output.
    fn read_available(&mut self) -> Vec<u8>;

    /// Resize the PTY to the given dimensions.
    ///
    /// # Errors
    ///
    /// Returns an error if the ioctl fails.
    fn resize(&self, cols: u16, rows: u16) -> Result<(), crate::ProcessError>;

    /// Non-blocking check for child exit status.
    fn try_wait(&mut self) -> Result<Option<ExitStatus>, crate::ProcessError>;

    /// Kill the child process.
    ///
    /// # Errors
    ///
    /// Returns an error if the kill fails.
    fn kill(&mut self) -> Result<(), crate::ProcessError>;
}
