use thiserror::Error;

/// Errors that can occur in the color system.
#[derive(Debug, Error, Clone, PartialEq, Eq)]
pub enum ColorsError {
    /// Invalid hex color string.
    #[error("invalid hex color: {0}")]
    InvalidHex(String),
    /// Color index out of range for ANSI 256.
    #[error("ANSI color index out of range: {index}")]
    AnsiIndexOutOfRange {
        /// The invalid index.
        index: u8,
    },
    /// Failed to parse a color value.
    #[error("failed to parse color: {0}")]
    ParseError(String),
    /// Theme file was not found in any search directory.
    #[error("theme not found: {0}")]
    ThemeNotFound(String),
    /// I/O error while reading a theme file.
    #[error("I/O error reading {path}: {message}")]
    Io {
        /// Path that caused the error.
        path: String,
        /// Human-readable error message.
        message: String,
    },
}
