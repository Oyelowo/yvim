//! Connection management with reconnect and health checks.

use std::future::Future;
use std::time::Duration;

use tokio::io::{AsyncRead, AsyncWrite};
use tokio::sync::mpsc;

use crate::client::RpcClient;
use crate::error::RpcError;
use crate::message::{JsonRpcNotification, error_codes};
use crate::transport::FramedTransport;

/// Manages an [`RpcClient`] connection with the ability to reconnect.
///
/// The manager stores a transport factory closure that is used to create
/// new connections when [`connect`](Self::connect) or
/// [`reconnect`](Self::reconnect) is called.
pub struct ConnectionManager<F> {
    factory: F,
    client: Option<RpcClient>,
}

impl<F> ConnectionManager<F> {
    /// Create a new manager with the given transport factory.
    ///
    /// The factory should be a closure that asynchronously produces a
    /// [`FramedTransport`].  It is called each time a connection is
    /// established.
    pub fn new(factory: F) -> Self {
        Self {
            factory,
            client: None,
        }
    }

    /// Returns `true` if a connection is currently active.
    pub fn is_connected(&self) -> bool {
        self.client.is_some()
    }
}

impl<F, Fut, R, W> ConnectionManager<F>
where
    F: Fn() -> Fut + Send + Sync,
    Fut: Future<Output = Result<FramedTransport<R, W>, RpcError>> + Send,
    R: AsyncRead + Unpin + Send + 'static,
    W: AsyncWrite + Unpin + Send + 'static,
{
    /// Establish a connection using the factory.
    ///
    /// Returns a receiver for server-sent notifications.
    pub async fn connect(
        &mut self,
    ) -> Result<mpsc::UnboundedReceiver<JsonRpcNotification>, RpcError> {
        let transport = (self.factory)().await?;
        let (client, notif_rx) = RpcClient::new(transport);
        self.client = Some(client);
        Ok(notif_rx)
    }

    /// Close the current connection (if any) and establish a new one.
    pub async fn reconnect(
        &mut self,
    ) -> Result<mpsc::UnboundedReceiver<JsonRpcNotification>, RpcError> {
        if let Some(client) = self.client.take() {
            client.shutdown().await;
        }
        self.connect().await
    }

    /// Verify the connection is alive by sending a probe request.
    ///
    /// Returns `false` if the background task has exited or if the probe
    /// request does not receive a response within a short timeout.
    pub async fn health_check(&self) -> bool {
        let Some(client) = &self.client else {
            return false;
        };

        if !client.is_alive() {
            return false;
        }

        // Use a request rather than a fire-and-forget notification so that we
        // confirm the transport is both writable and readable.  A
        // method-not-found response still proves the connection works.
        match tokio::time::timeout(
            Duration::from_secs(2),
            client.request("$/healthCheck", None),
        )
        .await
        {
            Ok(Ok(_)) => true,
            Ok(Err(RpcError::Rpc(err))) if err.code == error_codes::METHOD_NOT_FOUND => true,
            _ => false,
        }
    }

    /// Send a request over the current connection.
    ///
    /// # Errors
    ///
    /// Returns [`RpcError::ConnectionClosed`] if no connection is active.
    pub async fn request(
        &self,
        method: &str,
        params: Option<serde_json::Value>,
    ) -> Result<crate::message::JsonRpcResponse, RpcError> {
        match &self.client {
            Some(client) => client.request(method, params).await,
            None => Err(RpcError::ConnectionClosed),
        }
    }

    /// Send a notification over the current connection.
    ///
    /// # Errors
    ///
    /// Returns [`RpcError::ConnectionClosed`] if no connection is active.
    pub async fn notify(
        &self,
        method: &str,
        params: Option<serde_json::Value>,
    ) -> Result<(), RpcError> {
        match &self.client {
            Some(client) => client.notify(method, params).await,
            None => Err(RpcError::ConnectionClosed),
        }
    }

    /// Gracefully shut down the current connection.
    pub async fn shutdown(&mut self) {
        if let Some(client) = self.client.take() {
            client.shutdown().await;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::message::{JsonRpcPayload, RequestId};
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
    async fn test_manager_connect_and_request() {
        let (client_transport, server_transport) = duplex_transport();
        let transport_cell = std::sync::Arc::new(tokio::sync::Mutex::new(Some(client_transport)));
        let factory = {
            let t = transport_cell.clone();
            move || {
                let t = t.clone();
                async move { t.lock().await.take().ok_or(RpcError::ConnectionClosed) }
            }
        };

        let mut manager = ConnectionManager::new(factory);
        let _notif_rx = manager.connect().await.unwrap();

        assert!(manager.is_connected());

        // Spawn a fake server before probing so the health-check round-trip
        // receives a response.
        tokio::spawn(async move {
            let (mut reader, mut writer) = server_transport.split();
            while let Ok(msg) = reader.read_message().await {
                if let JsonRpcPayload::Request(req) = msg.payload {
                    let resp = crate::message::JsonRpcMessage::response(
                        req.id,
                        Some(serde_json::json!("ok")),
                        None,
                    );
                    let _ = writer.write_message(&resp).await;
                }
            }
        });

        assert!(manager.health_check().await);

        let resp = manager.request("test", None).await.unwrap();
        assert_eq!(resp.id, RequestId::Number(2));
        assert_eq!(resp.result, Some(serde_json::json!("ok")));

        manager.shutdown().await;
        assert!(!manager.is_connected());
    }

    #[tokio::test]
    async fn test_manager_reconnect() {
        let (client_transport1, _server_transport1) = duplex_transport();
        let (client_transport2, _server_transport2) = duplex_transport();
        let queue = std::sync::Arc::new(tokio::sync::Mutex::new(vec![
            client_transport1,
            client_transport2,
        ]));
        let factory = {
            let q = queue.clone();
            move || {
                let q = q.clone();
                async move { q.lock().await.pop().ok_or(RpcError::ConnectionClosed) }
            }
        };

        let mut manager = ConnectionManager::new(factory);
        let _notif_rx = manager.connect().await.unwrap();
        assert!(manager.is_connected());

        // Reconnect should succeed with the second transport.
        let _notif_rx2 = manager.reconnect().await.unwrap();
        assert!(manager.is_connected());

        manager.shutdown().await;
    }

    #[tokio::test]
    async fn test_manager_request_without_connection() {
        let factory = || async {
            Err::<FramedTransport<tokio::io::DuplexStream, tokio::io::DuplexStream>, RpcError>(
                RpcError::ConnectionClosed,
            )
        };
        let manager: ConnectionManager<_> = ConnectionManager::new(factory);

        assert!(!manager.is_connected());
        let err = manager.request("test", None).await.unwrap_err();
        assert!(matches!(err, RpcError::ConnectionClosed));
    }

    #[tokio::test]
    async fn test_health_check_false_when_disconnected() {
        let factory = || async {
            Err::<FramedTransport<tokio::io::DuplexStream, tokio::io::DuplexStream>, RpcError>(
                RpcError::ConnectionClosed,
            )
        };
        let manager: ConnectionManager<_> = ConnectionManager::new(factory);

        assert!(!manager.health_check().await);
    }

    #[tokio::test]
    async fn test_health_check_false_after_server_drops() {
        let (client_transport, server_transport) = duplex_transport();
        let transport_cell = std::sync::Arc::new(tokio::sync::Mutex::new(Some(client_transport)));
        let factory = {
            let t = transport_cell.clone();
            move || {
                let t = t.clone();
                async move { t.lock().await.take().ok_or(RpcError::ConnectionClosed) }
            }
        };

        let mut manager = ConnectionManager::new(factory);
        let _notif_rx = manager.connect().await.unwrap();

        // Drop the server side so the health-check probe cannot complete.
        drop(server_transport);

        // Give the background reader a moment to observe the close.
        tokio::time::sleep(std::time::Duration::from_millis(50)).await;

        assert!(!manager.health_check().await);

        manager.shutdown().await;
    }

    #[tokio::test]
    async fn test_manager_notify_without_connection() {
        let factory = || async {
            Err::<FramedTransport<tokio::io::DuplexStream, tokio::io::DuplexStream>, RpcError>(
                RpcError::ConnectionClosed,
            )
        };
        let manager: ConnectionManager<_> = ConnectionManager::new(factory);

        let err = manager.notify("exit", None).await.unwrap_err();
        assert!(matches!(err, RpcError::ConnectionClosed));
    }

    #[tokio::test]
    async fn test_manager_reconnect_without_prior_connection() {
        let (client_transport, _server_transport) = duplex_transport();
        let transport_cell = std::sync::Arc::new(tokio::sync::Mutex::new(Some(client_transport)));
        let factory = {
            let t = transport_cell.clone();
            move || {
                let t = t.clone();
                async move { t.lock().await.take().ok_or(RpcError::ConnectionClosed) }
            }
        };

        let mut manager = ConnectionManager::new(factory);
        let _notif_rx = manager.reconnect().await.unwrap();
        assert!(manager.is_connected());

        manager.shutdown().await;
    }

    #[tokio::test]
    async fn test_manager_health_check_before_connect() {
        let factory = || async {
            Err::<FramedTransport<tokio::io::DuplexStream, tokio::io::DuplexStream>, RpcError>(
                RpcError::ConnectionClosed,
            )
        };
        let manager: ConnectionManager<_> = ConnectionManager::new(factory);

        assert!(!manager.health_check().await);
    }

    #[tokio::test]
    async fn test_manager_shutdown_is_idempotent() {
        let (client_transport, _server_transport) = duplex_transport();
        let transport_cell = std::sync::Arc::new(tokio::sync::Mutex::new(Some(client_transport)));
        let factory = {
            let t = transport_cell.clone();
            move || {
                let t = t.clone();
                async move { t.lock().await.take().ok_or(RpcError::ConnectionClosed) }
            }
        };

        let mut manager = ConnectionManager::new(factory);
        let _notif_rx = manager.connect().await.unwrap();
        manager.shutdown().await;
        manager.shutdown().await;
        assert!(!manager.is_connected());
    }

    #[tokio::test]
    async fn test_manager_notifications_propagated() {
        let (client_transport, server_transport) = duplex_transport();
        let transport_cell = std::sync::Arc::new(tokio::sync::Mutex::new(Some(client_transport)));
        let factory = {
            let t = transport_cell.clone();
            move || {
                let t = t.clone();
                async move { t.lock().await.take().ok_or(RpcError::ConnectionClosed) }
            }
        };

        let mut manager = ConnectionManager::new(factory);
        let mut notif_rx = manager.connect().await.unwrap();

        tokio::spawn(async move {
            let (_reader, mut writer) = server_transport.split();
            let notif = crate::message::JsonRpcMessage::notification(
                "alert",
                Some(serde_json::json!({"x": 1})),
            );
            let _ = writer.write_message(&notif).await;
        });

        let notif = tokio::time::timeout(std::time::Duration::from_secs(1), notif_rx.recv())
            .await
            .unwrap()
            .unwrap();
        assert_eq!(notif.method, "alert");
        assert_eq!(notif.params, Some(serde_json::json!({"x": 1})));

        manager.shutdown().await;
    }
}
