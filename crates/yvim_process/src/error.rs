//! Error types for process management.

use yvim_core::ProcessId;

/// Errors that can occur when managing processes.
#[derive(thiserror::Error, Debug)]
pub enum ProcessError {
    /// Underlying IO error.
    #[error("IO error: {0}")]
    Io(#[from] std::io::Error),

    /// Process not found in the manager.
    #[error("Process not found: {0}")]
    NotFound(ProcessId),

    /// The process has already been waited on and is no longer tracked.
    #[error("Process already waited")]
    AlreadyWaited,

    /// Operation timed out.
    #[error("Process timeout")]
    Timeout,

    /// The process was explicitly killed.
    #[error("Process was killed")]
    Killed,

    /// Stdin is not available for this process.
    #[error("Stdin not available")]
    StdinNotAvailable,

    /// Shell command execution failed.
    #[error("Shell execution failed: {0}")]
    Shell(String),

    /// Pseudo-terminal operation failed.
    #[error("PTY error: {0}")]
    Pty(String),
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_error_display() {
        let io_err = std::io::Error::new(std::io::ErrorKind::NotFound, "nope");
        assert_eq!(
            ProcessError::Io(io_err).to_string(),
            "IO error: nope".to_string()
        );
        assert_eq!(
            ProcessError::NotFound(ProcessId::new(7)).to_string(),
            "Process not found: 7"
        );
        assert_eq!(
            ProcessError::AlreadyWaited.to_string(),
            "Process already waited"
        );
        assert_eq!(ProcessError::Timeout.to_string(), "Process timeout");
        assert_eq!(ProcessError::Killed.to_string(), "Process was killed");
        assert_eq!(
            ProcessError::StdinNotAvailable.to_string(),
            "Stdin not available"
        );
        assert_eq!(
            ProcessError::Shell("boom".into()).to_string(),
            "Shell execution failed: boom"
        );
    }

    #[test]
    fn test_error_from_io() {
        let io_err = std::io::Error::new(std::io::ErrorKind::Other, "io fail");
        let err: ProcessError = io_err.into();
        assert!(matches!(err, ProcessError::Io(_)));
        assert!(err.to_string().contains("io fail"));
    }

    #[test]
    fn test_error_debug() {
        let err = ProcessError::Timeout;
        let debug = format!("{:?}", err);
        assert!(debug.contains("Timeout"));
    }
}
