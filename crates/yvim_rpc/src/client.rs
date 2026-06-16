//! JSON-RPC client with request/response matching.

use std::collections::HashMap;
use std::sync::Arc;
use std::sync::atomic::{AtomicU64, Ordering};

use tokio::io::{AsyncRead, AsyncWrite};
use tokio::sync::{mpsc, oneshot};
use tokio::task::AbortHandle;

use crate::error::RpcError;
use crate::message::{
    JsonRpcError, JsonRpcMessage, JsonRpcNotification, JsonRpcPayload, JsonRpcResponse, RequestId,
};
use crate::transport::{FramedTransport, tcp};

/// An active JSON-RPC client connection.
///
/// The client spawns a background task that owns the transport and
/// matches incoming responses to pending requests by [`RequestId`].
/// When the client is dropped (or [`shutdown`](Self::shutdown) is called),
/// the background task is aborted and all pending requests receive a
/// connection-closed error.
pub struct RpcClient {
    request_tx: mpsc::UnboundedSender<(JsonRpcMessage, oneshot::Sender<JsonRpcResponse>)>,
    abort_handle: AbortHandle,
    next_id: Arc<AtomicU64>,
}

impl RpcClient {
    /// Create a new client from a [`FramedTransport`].
    ///
    /// Returns the client and an unbounded receiver for server-sent
    /// notifications.
    pub fn new<R, W>(
        transport: FramedTransport<R, W>,
    ) -> (Self, mpsc::UnboundedReceiver<JsonRpcNotification>)
    where
        R: AsyncRead + Unpin + Send + 'static,
        W: AsyncWrite + Unpin + Send + 'static,
    {
        let (req_tx, mut req_rx) =
            mpsc::unbounded_channel::<(JsonRpcMessage, oneshot::Sender<JsonRpcResponse>)>();
        let (notif_tx, notif_rx) = mpsc::unbounded_channel::<JsonRpcNotification>();
        let next_id = Arc::new(AtomicU64::new(1));
        let client_next_id = next_id.clone();

        let handle = tokio::spawn(async move {
            let (mut reader, mut writer) = transport.split();
            let mut pending: HashMap<RequestId, oneshot::Sender<JsonRpcResponse>> = HashMap::new();

            loop {
                tokio::select! {
                    msg = reader.read_message() => {
                        match msg {
                            Ok(JsonRpcMessage {
                                payload: JsonRpcPayload::Response(resp),
                                ..
                            }) => {
                                if let Some(tx) = pending.remove(&resp.id) {
                                    let _ = tx.send(resp);
                                }
                            }
                            Ok(JsonRpcMessage {
                                payload: JsonRpcPayload::Notification(notif),
                                ..
                            }) => {
                                let _ = notif_tx.send(notif);
                            }
                            Ok(_) => {
                                // Requests sent to a client are ignored.
                            }
                            Err(RpcError::ConnectionClosed) => break,
                            Err(e) => {
                                tracing::error!("RPC read error: {}", e);
                                break;
                            }
                        }
                    }
                    req = req_rx.recv() => {
                        match req {
                            Some((msg, tx)) => {
                                if let JsonRpcMessage {
                                    payload: JsonRpcPayload::Request(ref inner),
                                    ..
                                } = msg
                                {
                                    pending.insert(inner.id.clone(), tx);
                                } else {
                                    // Notifications don't expect a response.
                                    drop(tx);
                                }
                                if let Err(e) = writer.write_message(&msg).await {
                                    tracing::error!("RPC write error: {}", e);
                                    break;
                                }
                            }
                            None => break, // All senders dropped.
                        }
                    }
                }
            }

            // Notify any remaining pending requests that the connection closed.
            for (_, tx) in pending {
                let _ = tx.send(JsonRpcResponse {
                    id: RequestId::Number(0),
                    result: None,
                    error: Some(JsonRpcError {
                        code: -32000,
                        message: "connection closed".to_string(),
                        data: None,
                    }),
                });
            }
        });

        (
            Self {
                request_tx: req_tx,
                abort_handle: handle.abort_handle(),
                next_id: client_next_id,
            },
            notif_rx,
        )
    }

    /// Convenience constructor that connects to a TCP address.
    pub async fn connect_tcp(
        addr: &str,
    ) -> Result<(Self, mpsc::UnboundedReceiver<JsonRpcNotification>), RpcError> {
        let transport = tcp(addr).await?;
        Ok(Self::new(transport))
    }

    /// Send a request and await its response.
    ///
    /// # Errors
    ///
    /// Returns an error if the transport is closed or the response channel
    /// is dropped before a reply is received.
    pub async fn request(
        &self,
        method: &str,
        params: Option<serde_json::Value>,
    ) -> Result<JsonRpcResponse, RpcError> {
        let id = RequestId::Number(self.next_id.fetch_add(1, Ordering::SeqCst) as i64);
        let msg = JsonRpcMessage::request(id, method, params);
        let (tx, rx) = oneshot::channel();
        self.request_tx
            .send((msg, tx))
            .map_err(|_| RpcError::ConnectionClosed)?;
        let resp = rx.await.map_err(|_| RpcError::ConnectionClosed)?;
        if let Some(err) = resp.error {
            return Err(RpcError::Rpc(err));
        }
        Ok(resp)
    }

    /// Send a notification (fire-and-forget).
    ///
    /// # Errors
    ///
    /// Returns an error only if the transport is closed.
    pub async fn notify(
        &self,
        method: &str,
        params: Option<serde_json::Value>,
    ) -> Result<(), RpcError> {
        let msg = JsonRpcMessage::notification(method, params);
        let (tx, _rx) = oneshot::channel();
        self.request_tx
            .send((msg, tx))
            .map_err(|_| RpcError::ConnectionClosed)?;
        Ok(())
    }

    /// Abort the background task and close the connection.
    pub async fn shutdown(self) {
        self.abort_handle.abort();
    }

    /// Returns `true` if the background I/O task is still running.
    #[must_use]
    pub fn is_alive(&self) -> bool {
        !self.abort_handle.is_finished()
    }
}

impl Drop for RpcClient {
    fn drop(&mut self) {
        self.abort_handle.abort();
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::message::{JsonRpcError, JsonRpcPayload, RequestId};
    use crate::transport::FramedTransport;

    fn duplex_transport() -> (
        FramedTransport<tokio::io::DuplexStream, tokio::io::DuplexStream>,
        FramedTransport<tokio::io::DuplexStream, tokio::io::DuplexStream>,
    ) {
        let (client_read, server_write) = tokio::io::duplex(1024);
        let (server_read, client_write) = tokio::io::duplex(1024);
        let client = FramedTransport::new(client_read, client_write);
        let server = FramedTransport::new(server_read, server_write);
        (client, server)
    }

    #[tokio::test]
    async fn test_client_request_response() {
        let (client_transport, server_transport) = duplex_transport();
        let (client, mut notif_rx) = RpcClient::new(client_transport);

        // Spawn a fake server.
        tokio::spawn(async move {
            let (mut reader, mut writer) = server_transport.split();
            while let Ok(msg) = reader.read_message().await {
                match msg.payload {
                    JsonRpcPayload::Request(req) => {
                        let resp =
                            JsonRpcMessage::response(req.id, Some(serde_json::json!("pong")), None);
                        let _ = writer.write_message(&resp).await;
                    }
                    _ => {}
                }
            }
        });

        let resp = client
            .request("ping", Some(serde_json::json!({})))
            .await
            .unwrap();
        assert_eq!(resp.id, RequestId::Number(1));
        assert_eq!(resp.result, Some(serde_json::json!("pong")));
        assert!(resp.error.is_none());

        // No notifications should have been sent.
        assert!(notif_rx.try_recv().is_err());

        client.shutdown().await;
    }

    #[tokio::test]
    async fn test_client_notification() {
        let (client_transport, server_transport) = duplex_transport();
        let (client, _notif_rx) = RpcClient::new(client_transport);

        tokio::spawn(async move {
            let (mut reader, _writer) = server_transport.split();
            while let Ok(msg) = reader.read_message().await {
                if let JsonRpcPayload::Notification(notif) = msg.payload {
                    // Echo back as a notification (in real life the server
                    // would forward to listeners).
                    let _ = notif;
                }
            }
        });

        client.notify("exit", None).await.unwrap();
        client.shutdown().await;
    }

    #[tokio::test]
    async fn test_client_connection_closed() {
        let (client_transport, server_transport) = duplex_transport();
        let (client, _notif_rx) = RpcClient::new(client_transport);

        // Drop the server side to close the connection.
        drop(server_transport);

        // Give the background task a moment to observe the close.
        tokio::time::sleep(std::time::Duration::from_millis(50)).await;

        let err = client.request("test", None).await.unwrap_err();
        assert!(matches!(err, RpcError::ConnectionClosed));
    }

    #[tokio::test]
    async fn test_request_id_increment() {
        let (client_transport, server_transport) = duplex_transport();
        let (client, _notif_rx) = RpcClient::new(client_transport);

        tokio::spawn(async move {
            let (mut reader, mut writer) = server_transport.split();
            while let Ok(msg) = reader.read_message().await {
                if let JsonRpcPayload::Request(req) = msg.payload {
                    let resp = JsonRpcMessage::response(req.id, None, None);
                    let _ = writer.write_message(&resp).await;
                }
            }
        });

        let r1 = client.request("a", None).await.unwrap();
        let r2 = client.request("b", None).await.unwrap();

        assert_eq!(r1.id, RequestId::Number(1));
        assert_eq!(r2.id, RequestId::Number(2));

        client.shutdown().await;
    }

    #[tokio::test]
    async fn test_client_response_with_error() {
        let (client_transport, server_transport) = duplex_transport();
        let (client, _notif_rx) = RpcClient::new(client_transport);

        tokio::spawn(async move {
            let (mut reader, mut writer) = server_transport.split();
            while let Ok(msg) = reader.read_message().await {
                if let JsonRpcPayload::Request(req) = msg.payload {
                    let resp = JsonRpcMessage::response(
                        req.id,
                        None,
                        Some(JsonRpcError {
                            code: -32601,
                            message: "nope".to_string(),
                            data: None,
                        }),
                    );
                    let _ = writer.write_message(&resp).await;
                }
            }
        });

        let err = client.request("test", None).await.unwrap_err();
        match err {
            RpcError::Rpc(e) => {
                assert_eq!(e.code, -32601);
                assert_eq!(e.message, "nope");
            }
            _ => panic!("expected Rpc error, got {:?}", err),
        }

        client.shutdown().await;
    }

    #[tokio::test]
    async fn test_client_receives_notification() {
        let (client_transport, server_transport) = duplex_transport();
        let (client, mut notif_rx) = RpcClient::new(client_transport);

        tokio::spawn(async move {
            let (_reader, mut writer) = server_transport.split();
            let notif =
                JsonRpcMessage::notification("alert", Some(serde_json::json!({"level": "warn"})));
            let _ = writer.write_message(&notif).await;
        });

        let notif = tokio::time::timeout(std::time::Duration::from_secs(1), notif_rx.recv())
            .await
            .unwrap()
            .unwrap();
        assert_eq!(notif.method, "alert");
        assert_eq!(notif.params, Some(serde_json::json!({"level": "warn"})));

        client.shutdown().await;
    }

    #[tokio::test]
    async fn test_client_ignores_unknown_response_id() {
        let (client_transport, server_transport) = duplex_transport();
        let (client, _notif_rx) = RpcClient::new(client_transport);

        tokio::spawn(async move {
            let (mut reader, mut writer) = server_transport.split();
            if let Ok(msg) = reader.read_message().await {
                if let JsonRpcPayload::Request(req) = msg.payload {
                    // Send a response with an unknown id first.
                    let unknown = JsonRpcMessage::response(
                        RequestId::Number(999),
                        Some(serde_json::json!("ignored")),
                        None,
                    );
                    let _ = writer.write_message(&unknown).await;
                    let real =
                        JsonRpcMessage::response(req.id, Some(serde_json::json!("ok")), None);
                    let _ = writer.write_message(&real).await;
                }
            }
        });

        let resp = tokio::time::timeout(
            std::time::Duration::from_secs(1),
            client.request("test", None),
        )
        .await
        .unwrap()
        .unwrap();
        assert_eq!(resp.id, RequestId::Number(1));
        assert_eq!(resp.result, Some(serde_json::json!("ok")));

        client.shutdown().await;
    }

    #[tokio::test]
    async fn test_client_concurrent_requests() {
        let (client_transport, server_transport) = duplex_transport();
        let (client, _notif_rx) = RpcClient::new(client_transport);

        tokio::spawn(async move {
            let (mut reader, mut writer) = server_transport.split();
            while let Ok(msg) = reader.read_message().await {
                if let JsonRpcPayload::Request(req) = msg.payload {
                    let resp =
                        JsonRpcMessage::response(req.id, Some(serde_json::json!("ok")), None);
                    let _ = writer.write_message(&resp).await;
                }
            }
        });

        let (r1, r2) = tokio::join!(client.request("a", None), client.request("b", None));

        let r1 = r1.unwrap();
        let r2 = r2.unwrap();
        assert_eq!(r1.id, RequestId::Number(1));
        assert_eq!(r2.id, RequestId::Number(2));

        client.shutdown().await;
    }

    #[tokio::test]
    async fn test_client_notify_does_not_consume_id() {
        let (client_transport, server_transport) = duplex_transport();
        let (client, _notif_rx) = RpcClient::new(client_transport);

        tokio::spawn(async move {
            let (mut reader, mut writer) = server_transport.split();
            while let Ok(msg) = reader.read_message().await {
                match msg.payload {
                    JsonRpcPayload::Notification(notif) => {
                        assert_eq!(notif.method, "alive");
                    }
                    JsonRpcPayload::Request(req) => {
                        let resp =
                            JsonRpcMessage::response(req.id, Some(serde_json::json!("ok")), None);
                        let _ = writer.write_message(&resp).await;
                    }
                    _ => {}
                }
            }
        });

        client.notify("alive", None).await.unwrap();
        let resp = client.request("next", None).await.unwrap();
        assert_eq!(resp.id, RequestId::Number(1));

        client.shutdown().await;
    }

    #[tokio::test]
    async fn test_client_is_alive() {
        let (client_transport, _server_transport) = duplex_transport();
        let (client, _notif_rx) = RpcClient::new(client_transport);

        assert!(client.is_alive());
        client.shutdown().await;
    }
}
