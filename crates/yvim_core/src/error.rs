//! Error types.

use serde::{Deserialize, Serialize};
use thiserror::Error;

use crate::{BufferId, WindowId};

/// The top-level error type for YVIM.
#[derive(Error, Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[non_exhaustive]
pub enum YvimError {
    /// I/O error.
    #[error("io error: {0}")]
    Io(String),

    /// Parse error.
    #[error("parse error: {0}")]
    Parse(String),

    /// Invalid state.
    #[error("invalid state: {0}")]
    InvalidState(String),

    /// LSP error.
    #[error("lsp error: {0}")]
    Lsp(String),

    /// Configuration error.
    #[error("config error: {0}")]
    Config(String),

    /// Plugin error.
    #[error("plugin error: {0}")]
    Plugin(String),

    /// RPC error.
    #[error("rpc error: {0}")]
    Rpc(String),

    /// Timeout.
    #[error("timeout: {0}")]
    Timeout(String),

    /// Buffer not found.
    #[error("buffer not found: {0}")]
    BufferNotFound(BufferId),

    /// Window not found.
    #[error("window not found: {0}")]
    WindowNotFound(WindowId),

    /// Custom / catch-all error.
    #[error("{0}")]
    Custom(String),
}
