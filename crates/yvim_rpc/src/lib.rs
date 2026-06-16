//! `yvim_rpc` — Generic JSON-RPC 2.0 transport for YVIM.
//!
//! This crate provides async client/server JSON-RPC communication over
//! stdio or TCP, with LSP-style `Content-Length` message framing,
//! request/response matching, notification handling, and connection
//! management (reconnect, health checks).
//!
//! # Quick start
//!
//! ```ignore
//! use yvim_rpc::{RpcClient, FramedTransport, tcp};
//!
//! async fn example() {
//!     let transport = tcp("127.0.0.1:8080").await.unwrap();
//!     let (client, mut notifications) = RpcClient::new(transport);
//!
//!     let resp = client.request("initialize", None).await.unwrap();
//! }
//! ```

#![warn(missing_docs)]

pub mod client;
pub mod connection;
pub mod error;
pub mod message;
pub mod server;
pub mod transport;

// Re-exports for convenience.
pub use client::RpcClient;
pub use connection::ConnectionManager;
pub use error::RpcError;
pub use message::{
    JsonRpcError, JsonRpcMessage, JsonRpcNotification, JsonRpcPayload, JsonRpcRequest,
    JsonRpcResponse, RequestId,
};
pub use server::RpcServer;
pub use transport::{FramedReader, FramedTransport, FramedWriter, stdio, tcp};
