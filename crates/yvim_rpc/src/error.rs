//! Error types for JSON-RPC communication.

use crate::message::JsonRpcError;

/// Errors that can occur during JSON-RPC communication.
#[derive(thiserror::Error, Debug, Clone, PartialEq)]
pub enum RpcError {
    /// IO error during transport.
    #[error("IO error: {0}")]
    Io(String),

    /// JSON serialization/deserialization error.
    #[error("JSON error: {0}")]
    Json(String),

    /// General transport error.
    #[error("Transport error: {0}")]
    Transport(String),

    /// Connection was closed by the remote peer.
    #[error("Connection closed")]
    ConnectionClosed,

    /// Request timed out.
    #[error("Request timeout")]
    Timeout,

    /// JSON-RPC error returned by the server.
    #[error("RPC error: {0}")]
    Rpc(#[from] JsonRpcError),

    /// Method not found on the server.
    #[error("Method not found: {0}")]
    MethodNotFound(String),
}

impl From<std::io::Error> for RpcError {
    fn from(e: std::io::Error) -> Self {
        RpcError::Io(e.to_string())
    }
}

impl From<serde_json::Error> for RpcError {
    fn from(e: serde_json::Error) -> Self {
        RpcError::Json(e.to_string())
    }
}
