//! Error types for session save/restore.

use std::path::PathBuf;
use thiserror::Error;

/// Errors that can occur during session operations.
#[derive(Debug, Error)]
pub enum Error {
    /// IO error reading or writing the session file.
    #[error("io error at {path}: {source}")]
    Io {
        /// Path involved in the error.
        path: PathBuf,
        /// Underlying IO error.
        #[source]
        source: std::io::Error,
    },
    /// JSON serialization/deserialization error.
    #[error("json error: {0}")]
    Json(#[from] serde_json::Error),
    /// Session file not found.
    #[error("session not found: {0}")]
    SessionNotFound(String),
    /// Invalid session data (wrong version or corrupted).
    #[error("invalid session data: {0}")]
    InvalidData(String),
    /// Could not determine the user's data directory.
    #[error("could not determine data directory")]
    NoDataDir,
    /// Invalid session name (contains path separators or is empty).
    #[error("invalid session name: {0}")]
    InvalidName(String),
}

/// Convenience type alias for session results.
pub type Result<T> = std::result::Result<T, Error>;
