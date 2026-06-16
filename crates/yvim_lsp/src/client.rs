//! LSP client implementation.

pub(crate) mod connection;
pub(crate) mod diagnostics;
pub(crate) mod requests;
pub(crate) mod text_sync;
pub(crate) mod workspace;

use std::collections::HashMap;
use std::path::PathBuf;
use std::sync::Arc;
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::Duration;

use tokio::io::AsyncWrite;
use tokio::process::Child;
use tokio::sync::{Mutex, mpsc};
use yvim_lsp_types::*;

use crate::{LspNotification, ServerCapabilities};

/// ID counter for outgoing requests.
static REQUEST_ID: AtomicU64 = AtomicU64::new(1);

fn next_id() -> RequestId {
    RequestId::Number(REQUEST_ID.fetch_add(1, Ordering::SeqCst) as i64)
}

pub(crate) type PendingMap =
    Arc<Mutex<HashMap<RequestId, tokio::sync::oneshot::Sender<JsonRpcResponse>>>>;

/// An active LSP server connection.
pub struct LspClient {
    server_id: u64,
    pub root_path: PathBuf,
    pub server_cmd: String,
    pub server_args: Vec<String>,
    child: Option<Child>,
    stdin: Option<Box<dyn AsyncWrite + Unpin + Send>>,
    pub(crate) pending: PendingMap,
    pub(crate) notification_tx: mpsc::UnboundedSender<LspNotification>,
    pub(crate) capabilities: Option<ServerCapabilities>,
    initialized: bool,
    pub(crate) request_timeout: Duration,
}

impl LspClient {
    /// Create a new client. Returns the client and a receiver for server notifications.
    pub fn new(
        server_id: u64,
        root_path: impl Into<PathBuf>,
        server_cmd: impl Into<String>,
        server_args: Vec<String>,
    ) -> (Self, mpsc::UnboundedReceiver<LspNotification>) {
        let (notification_tx, notification_rx) = mpsc::unbounded_channel();
        let client = Self {
            server_id,
            root_path: root_path.into(),
            server_cmd: server_cmd.into(),
            server_args,
            child: None,
            stdin: None,
            pending: PendingMap::default(),
            notification_tx,
            capabilities: None,
            initialized: false,
            request_timeout: Duration::from_secs(30),
        };
        (client, notification_rx)
    }

    /// Returns true if the client has completed the initialize handshake.
    pub fn is_initialized(&self) -> bool {
        self.initialized
    }
}

impl Drop for LspClient {
    fn drop(&mut self) {
        if let Some(mut child) = self.child.take() {
            let _ = child.start_kill();
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_lsp_client_new_stores_fields() {
        let (client, _rx) = LspClient::new(
            7,
            PathBuf::from("/tmp/root"),
            "clangd".to_string(),
            vec!["--background-index".into()],
        );
        assert_eq!(client.server_id, 7);
        assert_eq!(client.root_path, PathBuf::from("/tmp/root"));
        assert_eq!(client.server_cmd, "clangd");
        assert_eq!(client.server_args, vec!["--background-index"]);
        assert!(!client.is_initialized());
        assert!(client.capabilities.is_none());
    }

    #[test]
    fn test_next_id_increments() {
        let a = next_id();
        let b = next_id();
        match (a, b) {
            (RequestId::Number(a), RequestId::Number(b)) => assert_eq!(b, a + 1),
            _ => panic!("expected numeric ids"),
        }
    }
}
