//! Error types for project/workspace operations.

use std::path::PathBuf;
use thiserror::Error;

/// Errors that can occur in project detection or file scanning.
#[derive(Debug, Error)]
pub enum Error {
    /// IO error while traversing the filesystem.
    #[error("io error at {path}: {source}")]
    Io {
        /// The path that caused the error.
        path: PathBuf,
        /// Underlying IO error.
        #[source]
        source: std::io::Error,
    },
    /// Invalid path encoding.
    #[error("invalid path encoding: {0}")]
    InvalidPath(String),
    /// Path is outside the project root.
    #[error("path is outside project root: {0}")]
    OutsideProject(PathBuf),
}

/// Convenience type alias for project results.
pub type Result<T> = std::result::Result<T, Error>;

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn error_is_send_sync() {
        fn assert_send_sync<T: Send + Sync>() {}
        assert_send_sync::<Error>();
    }

    #[test]
    fn io_error_display_includes_path() {
        let err = Error::Io {
            path: PathBuf::from("/missing/file"),
            source: std::io::Error::new(std::io::ErrorKind::NotFound, "nope"),
        };
        let text = err.to_string();
        assert!(text.contains("/missing/file"));
        assert!(text.contains("nope"));
    }

    #[test]
    fn invalid_path_error_display() {
        let err = Error::InvalidPath("bad-utf8".into());
        assert!(err.to_string().contains("bad-utf8"));
    }

    #[test]
    fn outside_project_error_display() {
        let err = Error::OutsideProject(PathBuf::from("/elsewhere"));
        assert!(err.to_string().contains("/elsewhere"));
    }
}
