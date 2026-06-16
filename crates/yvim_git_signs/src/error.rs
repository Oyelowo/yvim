use thiserror::Error;

/// Errors from git sign computation.
#[derive(Debug, Error)]
pub enum Error {
    /// Underlying git error.
    #[error("git error: {0}")]
    Git(#[from] yvim_git::Error),
    /// IO error.
    #[error("io error: {0}")]
    Io(#[from] std::io::Error),
}
