use thiserror::Error;

/// Errors that can occur during syntax highlighting.
#[derive(Debug, Error)]
pub enum SyntaxError {
    /// Invalid regular expression.
    #[error("invalid regex: {0}")]
    InvalidRegex(String),
    /// Unknown language.
    #[error("unknown language: {0}")]
    UnknownLanguage(String),
    /// Pattern priority conflict.
    #[error("pattern priority conflict at byte {byte}")]
    PriorityConflict {
        /// Byte offset of the conflict.
        byte: usize,
    },
}
