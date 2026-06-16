//! Error types for async I/O utilities.

use thiserror::Error;

/// Errors that can occur in I/O operations.
#[derive(Error, Debug, Clone, PartialEq)]
pub enum IoError {
    /// File not found.
    #[error("file not found: {0}")]
    NotFound(String),

    /// Permission denied.
    #[error("permission denied: {0}")]
    PermissionDenied(String),

    /// I/O operation failed.
    #[error("io error: {0}")]
    Io(String),

    /// Invalid path.
    #[error("invalid path: {0}")]
    InvalidPath(String),

    /// Watch error.
    #[error("watch error: {0}")]
    Watch(String),

    /// Timeout.
    #[error("timeout: {0}")]
    Timeout(String),
}

/// Convenience result type.
pub type Result<T> = std::result::Result<T, IoError>;

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn error_display_messages() {
        assert_eq!(
            format!("{}", IoError::NotFound("a.txt".into())),
            "file not found: a.txt"
        );
        assert_eq!(
            format!("{}", IoError::PermissionDenied("/root".into())),
            "permission denied: /root"
        );
        assert_eq!(format!("{}", IoError::Io("boom".into())), "io error: boom");
        assert_eq!(
            format!("{}", IoError::InvalidPath("".into())),
            "invalid path: "
        );
        assert_eq!(
            format!("{}", IoError::Watch("failed".into())),
            "watch error: failed"
        );
        assert_eq!(format!("{}", IoError::Timeout("5s".into())), "timeout: 5s");
    }

    #[test]
    fn error_clone_and_equality() {
        let e1 = IoError::NotFound("x".into());
        let e2 = e1.clone();
        assert_eq!(e1, e2);

        let variants = vec![
            IoError::NotFound("a".into()),
            IoError::PermissionDenied("b".into()),
            IoError::Io("c".into()),
            IoError::InvalidPath("d".into()),
            IoError::Watch("e".into()),
            IoError::Timeout("f".into()),
        ];
        for (i, a) in variants.iter().enumerate() {
            for (j, b) in variants.iter().enumerate() {
                if i == j {
                    assert_eq!(a, b);
                } else {
                    assert_ne!(a, b);
                }
            }
        }
    }
}
