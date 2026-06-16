//! Error types for the external API.

use thiserror::Error;

/// Errors that can occur via the YVIM API.
#[derive(Error, Debug, Clone, PartialEq)]
pub enum ApiError {
    /// The requested buffer does not exist.
    #[error("buffer not found: {0}")]
    BufferNotFound(String),

    /// The requested file could not be opened.
    #[error("failed to open file: {0}")]
    OpenFileFailed(String),

    /// Invalid key sequence.
    #[error("invalid key sequence: {0}")]
    InvalidKeys(String),

    /// Unknown command.
    #[error("unknown command: {0}")]
    UnknownCommand(String),

    /// RPC transport or serialization error.
    #[error("rpc error: {0}")]
    Rpc(String),

    /// Invalid request parameters.
    #[error("invalid parameters: {0}")]
    InvalidParams(String),

    /// General I/O error.
    #[error("io error: {0}")]
    Io(String),

    /// Engine is not ready.
    #[error("engine not ready")]
    NotReady,
}

/// Convenience result type.
pub type Result<T> = std::result::Result<T, ApiError>;

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_error_display() {
        assert_eq!(
            format!("{}", ApiError::BufferNotFound("42".into())),
            "buffer not found: 42"
        );
        assert_eq!(
            format!("{}", ApiError::UnknownCommand(":bad".into())),
            "unknown command: :bad"
        );
        assert_eq!(
            format!("{}", ApiError::InvalidParams("missing x".into())),
            "invalid parameters: missing x"
        );
        assert_eq!(format!("{}", ApiError::NotReady), "engine not ready");
    }

    #[test]
    fn test_error_clone_and_eq() {
        let err = ApiError::Rpc("boom".into());
        let cloned = err.clone();
        assert_eq!(err, cloned);
        assert_ne!(err, ApiError::NotReady);
    }

    #[test]
    fn test_result_alias() {
        let ok: Result<i32> = Ok(7);
        let err: Result<i32> = Err(ApiError::Io("fail".into()));
        assert_eq!(ok.unwrap(), 7);
        assert!(err.is_err());
    }
}
