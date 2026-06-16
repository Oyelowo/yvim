//! Error types for snippet parsing and expansion.

use thiserror::Error;

/// Errors that can occur when working with snippets.
#[derive(Debug, Error, Clone, PartialEq, Eq)]
pub enum Error {
    /// Unexpected end of input while parsing.
    #[error("unexpected end of snippet at position {0}")]
    UnexpectedEof(usize),
    /// Invalid tab stop number.
    #[error("invalid tab stop number at position {0}: {1}")]
    InvalidTabStop(usize, String),
    /// Unmatched closing brace.
    #[error("unmatched closing brace at position {0}")]
    UnmatchedBrace(usize),
    /// Invalid syntax inside a snippet construct.
    #[error("invalid syntax at position {0}: {1}")]
    InvalidSyntax(usize, String),
    /// Invalid regex in a transform.
    #[error("invalid regex: {0}")]
    InvalidRegex(String),
    /// Choice contained no options.
    #[error("choice has no options at position {0}")]
    EmptyChoice(usize),
}

/// Convenience type alias for snippet results.
pub type Result<T> = std::result::Result<T, Error>;
