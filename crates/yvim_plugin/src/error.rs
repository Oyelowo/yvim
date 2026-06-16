//! Error types for the plugin system.

use thiserror::Error;

/// Errors that can occur in the plugin system.
#[derive(Error, Debug, Clone, PartialEq)]
pub enum PluginError {
    /// Plugin not found at the expected path.
    #[error("plugin not found: {0}")]
    NotFound(String),

    /// Plugin manifest is invalid or missing required fields.
    #[error("invalid plugin manifest: {0}")]
    InvalidManifest(String),

    /// Plugin failed to initialize.
    #[error("plugin initialization failed: {0}")]
    InitFailed(String),

    /// Plugin runtime error.
    #[error("plugin runtime error: {0}")]
    Runtime(String),

    /// I/O error while loading plugin.
    #[error("io error: {0}")]
    Io(String),

    /// Plugin directory does not exist or is unreadable.
    #[error("plugin directory error: {0}")]
    Directory(String),

    /// Unsupported plugin type.
    #[error("unsupported plugin type: {0}")]
    UnsupportedType(String),
}

/// Convenience result type for plugin operations.
pub type Result<T> = std::result::Result<T, PluginError>;
