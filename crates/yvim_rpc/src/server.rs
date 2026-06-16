//! JSON-RPC server for handling incoming requests.

use std::collections::HashMap;
use std::future::Future;
use std::pin::Pin;

use tokio::io::{AsyncRead, AsyncWrite};

use crate::error::RpcError;
use crate::message::{
    JsonRpcError, JsonRpcMessage, JsonRpcNotification, JsonRpcPayload, JsonRpcRequest,
    JsonRpcResponse,
};
use crate::transport::FramedTransport;

/// Type alias for boxed request handler futures.
type RequestHandlerFuture =
    Pin<Box<dyn Future<Output = Result<serde_json::Value, JsonRpcError>> + Send>>;

/// A JSON-RPC server that dispatches incoming requests and notifications
/// to registered handlers.
pub struct RpcServer {
    request_handlers:
        HashMap<String, Box<dyn Fn(JsonRpcRequest) -> RequestHandlerFuture + Send + Sync>>,
    notification_handlers: HashMap<String, Box<dyn Fn(JsonRpcNotification) + Send + Sync>>,
}

impl Default for RpcServer {
    fn default() -> Self {
        Self::new()
    }
}

impl RpcServer {
    /// Create a new server with no handlers.
    pub fn new() -> Self {
        Self {
            request_handlers: HashMap::new(),
            notification_handlers: HashMap::new(),
        }
    }

    /// Register an async handler for a request method.
    ///
    /// # Example
    ///
    /// ```ignore
    /// server.on_request("initialize", |req| async move {
    ///     Ok(serde_json::json!({ "capabilities": {} }))
    /// });
    /// ```
    pub fn on_request<F, Fut>(&mut self, method: &str, handler: F)
    where
        F: Fn(JsonRpcRequest) -> Fut + Send + Sync + 'static,
        Fut: Future<Output = Result<serde_json::Value, JsonRpcError>> + Send + 'static,
    {
        self.request_handlers.insert(
            method.to_string(),
            Box::new(move |req| Box::pin(handler(req))),
        );
    }

    /// Register a synchronous handler for a notification method.
    pub fn on_notification<F>(&mut self, method: &str, handler: F)
    where
        F: Fn(JsonRpcNotification) + Send + Sync + 'static,
    {
        self.notification_handlers
            .insert(method.to_string(), Box::new(handler));
    }

    /// Serve a single connection until the transport is closed.
    ///
    /// This function loops, reading messages and dispatching them to the
    /// appropriate handlers.  Requests always receive a response (either
    /// success or a method-not-found error).
    pub async fn serve<R, W>(&self, transport: FramedTransport<R, W>) -> Result<(), RpcError>
    where
        R: AsyncRead + Unpin,
        W: AsyncWrite + Unpin,
    {
        let (mut reader, mut writer) = transport.split();

        loop {
            let msg = reader.read_message().await?;

            match msg.payload {
                JsonRpcPayload::Request(req) => {
                    let response = self.handle_request(req).await;
                    let resp_msg = JsonRpcMessage {
                        jsonrpc: "2.0".to_string(),
                        payload: JsonRpcPayload::Response(response),
                    };
                    writer.write_message(&resp_msg).await?;
                }
                JsonRpcPayload::Notification(notif) => {
                    self.handle_notification(notif);
                }
                JsonRpcPayload::Response(_) => {
                    // Servers should not receive responses.
                }
            }
        }
    }

    async fn handle_request(&self, req: JsonRpcRequest) -> JsonRpcResponse {
        if let Some(handler) = self.request_handlers.get(&req.method) {
            match handler(req.clone()).await {
                Ok(result) => JsonRpcResponse {
                    id: req.id,
                    result: Some(result),
                    error: None,
                },
                Err(err) => JsonRpcResponse {
                    id: req.id,
                    result: None,
                    error: Some(err),
                },
            }
        } else {
            JsonRpcResponse {
                id: req.id,
                result: None,
                error: Some(JsonRpcError {
                    code: -32601,
                    message: format!("Method not found: {}", req.method),
                    data: None,
                }),
            }
        }
    }

    fn handle_notification(&self, notif: JsonRpcNotification) {
        if let Some(handler) = self.notification_handlers.get(&notif.method) {
            handler(notif);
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
    async fn test_server_request_handler() {
        let mut srv = RpcServer::new();
        srv.on_request("echo", |req| async move {
            Ok(req.params.unwrap_or(serde_json::Value::Null))
        });

        let (client_transport, server_transport) = duplex_transport();

        tokio::spawn(async move {
            let _ = srv.serve(server_transport).await;
        });

        let (mut reader, mut writer) = client_transport.split();

        let req = JsonRpcMessage::request(
            RequestId::Number(1),
            "echo",
            Some(serde_json::json!({"a": 1})),
        );
        writer.write_message(&req).await.unwrap();

        let resp = reader.read_message().await.unwrap();
        match resp.payload {
            JsonRpcPayload::Response(r) => {
                assert_eq!(r.id, RequestId::Number(1));
                assert_eq!(r.result, Some(serde_json::json!({"a": 1})));
                assert!(r.error.is_none());
            }
            _ => panic!("expected response"),
        }
    }

    #[tokio::test]
    async fn test_server_method_not_found() {
        let srv = RpcServer::new();
        let (client_transport, server_transport) = duplex_transport();

        tokio::spawn(async move {
            let _ = srv.serve(server_transport).await;
        });

        let (mut reader, mut writer) = client_transport.split();

        let req = JsonRpcMessage::request(RequestId::Number(1), "unknown", None);
        writer.write_message(&req).await.unwrap();

        let resp = reader.read_message().await.unwrap();
        match resp.payload {
            JsonRpcPayload::Response(r) => {
                assert!(r.error.is_some());
                let err = r.error.unwrap();
                assert_eq!(err.code, -32601);
            }
            _ => panic!("expected response"),
        }
    }

    #[tokio::test]
    async fn test_server_notification_handler() {
        let (tx, mut rx) = tokio::sync::mpsc::unbounded_channel::<String>();
        let mut srv = RpcServer::new();
        srv.on_notification("alert", move |notif| {
            let _ = tx.send(notif.method);
        });

        let (client_transport, server_transport) = duplex_transport();

        tokio::spawn(async move {
            let _ = srv.serve(server_transport).await;
        });

        let (_reader, mut writer) = client_transport.split();

        let notif = JsonRpcMessage::notification("alert", None);
        writer.write_message(&notif).await.unwrap();

        // Give the server a moment to process.
        tokio::time::sleep(std::time::Duration::from_millis(50)).await;

        let method = rx.try_recv().unwrap();
        assert_eq!(method, "alert");
    }

    #[tokio::test]
    async fn test_server_error_response() {
        let mut srv = RpcServer::new();
        srv.on_request("fail", |_req| async move {
            Err(JsonRpcError {
                code: -32000,
                message: "boom".to_string(),
                data: None,
            })
        });

        let (client_transport, server_transport) = duplex_transport();

        tokio::spawn(async move {
            let _ = srv.serve(server_transport).await;
        });

        let (mut reader, mut writer) = client_transport.split();

        let req = JsonRpcMessage::request(RequestId::Number(1), "fail", None);
        writer.write_message(&req).await.unwrap();

        let resp = reader.read_message().await.unwrap();
        match resp.payload {
            JsonRpcPayload::Response(r) => {
                assert!(r.error.is_some());
                assert_eq!(r.error.unwrap().message, "boom");
            }
            _ => panic!("expected response"),
        }
    }

    #[tokio::test]
    async fn test_server_multiple_requests() {
        let mut srv = RpcServer::new();
        srv.on_request("inc", |req| async move {
            let n = req
                .params
                .and_then(|p| p.get("n").and_then(|v| v.as_i64()))
                .unwrap_or(0);
            Ok(serde_json::json!(n + 1))
        });

        let (client_transport, server_transport) = duplex_transport();

        tokio::spawn(async move {
            let _ = srv.serve(server_transport).await;
        });

        let (mut reader, mut writer) = client_transport.split();

        for i in 1..=3 {
            let req = JsonRpcMessage::request(
                RequestId::Number(i),
                "inc",
                Some(serde_json::json!({"n": i})),
            );
            writer.write_message(&req).await.unwrap();

            let resp = reader.read_message().await.unwrap();
            match resp.payload {
                JsonRpcPayload::Response(r) => {
                    assert_eq!(r.id, RequestId::Number(i));
                    assert_eq!(r.result, Some(serde_json::json!(i + 1)));
                }
                _ => panic!("expected response"),
            }
        }
    }

    #[tokio::test]
    async fn test_server_notification_with_params() {
        let (tx, mut rx) = tokio::sync::mpsc::unbounded_channel::<serde_json::Value>();
        let mut srv = RpcServer::new();
        srv.on_notification("update", move |notif| {
            let _ = tx.send(notif.params.unwrap_or(serde_json::Value::Null));
        });

        let (client_transport, server_transport) = duplex_transport();

        tokio::spawn(async move {
            let _ = srv.serve(server_transport).await;
        });

        let (_reader, mut writer) = client_transport.split();

        let notif = JsonRpcMessage::notification("update", Some(serde_json::json!({"x": 1})));
        writer.write_message(&notif).await.unwrap();

        let params = tokio::time::timeout(std::time::Duration::from_secs(1), rx.recv())
            .await
            .unwrap()
            .unwrap();
        assert_eq!(params, serde_json::json!({"x": 1}));
    }

    #[tokio::test]
    async fn test_server_ignores_response_messages() {
        let mut srv = RpcServer::new();
        srv.on_request("echo", |req| async move {
            Ok(req.params.unwrap_or(serde_json::Value::Null))
        });

        let (client_transport, server_transport) = duplex_transport();

        tokio::spawn(async move {
            let _ = srv.serve(server_transport).await;
        });

        let (mut reader, mut writer) = client_transport.split();

        // Send a response (servers should not receive these).
        let resp =
            JsonRpcMessage::response(RequestId::Number(42), Some(serde_json::json!("ok")), None);
        writer.write_message(&resp).await.unwrap();

        // Follow with a real request to confirm the server is still serving.
        let req = JsonRpcMessage::request(
            RequestId::Number(1),
            "echo",
            Some(serde_json::json!({"a": 1})),
        );
        writer.write_message(&req).await.unwrap();

        let received = reader.read_message().await.unwrap();
        match received.payload {
            JsonRpcPayload::Response(r) => {
                assert_eq!(r.id, RequestId::Number(1));
                assert_eq!(r.result, Some(serde_json::json!({"a": 1})));
            }
            _ => panic!("expected response"),
        }
    }

    #[tokio::test]
    async fn test_server_stops_when_client_drops() {
        let srv = RpcServer::new();
        let (client_transport, server_transport) = duplex_transport();

        let (tx, rx) = tokio::sync::oneshot::channel();
        tokio::spawn(async move {
            let result = srv.serve(server_transport).await;
            let _ = tx.send(result);
        });

        // Give the server time to start reading, then drop the client side.
        tokio::time::sleep(std::time::Duration::from_millis(20)).await;
        drop(client_transport);

        let result = tokio::time::timeout(std::time::Duration::from_secs(1), rx)
            .await
            .unwrap()
            .unwrap();
        assert!(matches!(result, Err(RpcError::ConnectionClosed)));
    }
}
