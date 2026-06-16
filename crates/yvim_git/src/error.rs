use thiserror::Error;

/// Errors that can occur during git operations.
#[derive(Debug, Error)]
pub enum Error {
    /// IO error when spawning git.
    #[error("io error: {0}")]
    Io(#[from] std::io::Error),
    /// Git command exited with non-zero status.
    #[error("git command failed: {0}")]
    GitCommand(String),
    /// Unable to parse git output.
    #[error("invalid git output: {0}")]
    InvalidOutput(String),
    /// Path is not inside a git repository.
    #[error("not a git repository")]
    NotARepo,
}
