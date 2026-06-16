//! Tests for the LSP connection module.

use super::*;
use crate::LspNotification;
use tokio::io::{AsyncRead, AsyncWrite, AsyncWriteExt, DuplexStream, split};
use tokio::sync::mpsc;

fn client_from_duplex(
    server: DuplexStream,
) -> (LspClient, mpsc::UnboundedReceiver<LspNotification>) {
    let (server_read, server_write) = split(server);
    let (tx, rx) = mpsc::unbounded_channel();
    let mut client = LspClient::from_transport(
        Box::new(server_read) as Box<dyn AsyncRead + Unpin + Send>,
        Box::new(server_write) as Box<dyn AsyncWrite + Unpin + Send>,
        tx,
    );
    client.request_timeout = std::time::Duration::from_millis(100);
    (client, rx)
}

async fn read_one_message(read_half: &mut tokio::io::ReadHalf<DuplexStream>) -> String {
    let mut reader = BufReader::new(read_half);
    let buf = read_message(&mut reader).await.expect("read message");
    String::from_utf8(buf).expect("utf8")
}

async fn write_message(
    write_half: &mut tokio::io::WriteHalf<DuplexStream>,
    msg: &str,
) -> io::Result<()> {
    let header = format!("Content-Length: {}\r\n\r\n{}", msg.len(), msg);
    write_half.write_all(header.as_bytes()).await
}

#[tokio::test]
async fn test_request_roundtrip() {
    let (server, client_transport) = tokio::io::duplex(1024);
    let (mut client, _rx) = client_from_duplex(client_transport);
    let (mut server_read, mut server_write) = split(server);

    let server_handle = tokio::spawn(async move {
        let req_json = read_one_message(&mut server_read).await;
        let req: JsonRpcRequest = serde_json::from_str(&req_json).expect("parse request");
        assert_eq!(req.method, "test/method");
        let resp = JsonRpcMessage {
            jsonrpc: "2.0".into(),
            payload: JsonRpcPayload::Response(JsonRpcResponse {
                id: req.id,
                result: Some(serde_json::json!("ok")),
                error: None,
            }),
        };
        let body = serde_json::to_string(&resp).unwrap();
        write_message(&mut server_write, &body).await.unwrap();
        server_write.flush().await.unwrap();
    });

    let resp = client
        .request("test/method", serde_json::json!({"key": "value"}))
        .await
        .expect("request");
    assert_eq!(resp.result, Some(serde_json::json!("ok")));
    server_handle.await.expect("server task");
}

#[tokio::test]
async fn test_notify_does_not_expect_response() {
    let (server, client_transport) = tokio::io::duplex(1024);
    let (mut client, _rx) = client_from_duplex(client_transport);
    let (mut server_read, mut server_write) = split(server);

    let server_handle = tokio::spawn(async move {
        let json = read_one_message(&mut server_read).await;
        let msg: JsonRpcMessage = serde_json::from_str(&json).unwrap();
        match msg.payload {
            JsonRpcPayload::Notification(n) => {
                assert_eq!(n.method, "test/notify");
            }
            other => panic!("expected notification, got {:?}", other),
        }
        // Notifications have no id, so the server must not respond.
        server_write.shutdown().await.unwrap();
    });

    client
        .notify("test/notify", serde_json::json!({}))
        .await
        .expect("notify");
    server_handle.await.expect("server task");
}

#[tokio::test]
async fn test_capability_check_blocks_unsupported_method() {
    let (_server, client_transport) = tokio::io::duplex(1024);
    let (mut client, _rx) = client_from_duplex(client_transport);
    // Simulate an initialized client with no capabilities.
    client.initialized = true;
    client.capabilities = Some(crate::ServerCapabilities {
        hover_provider: false,
        definition_provider: false,
        completion_provider: false,
        document_formatting_provider: false,
        document_range_formatting_provider: false,
        rename_provider: false,
        code_action_provider: false,
        code_lens_provider: false,
        document_highlight_provider: false,
        document_symbol_provider: false,
        workspace_symbol_provider: false,
        references_provider: false,
        implementation_provider: false,
        type_definition_provider: false,
        color_provider: false,
        folding_range_provider: false,
        execute_command_provider: false,
        semantic_tokens_provider: false,
        inlay_hint_provider: false,
        signature_help_provider: false,
    });

    let err = client
        .hover(std::path::Path::new("/tmp/x.rs"), 0, 0)
        .await
        .unwrap_err();
    assert!(err.to_string().contains("textDocument/hover"));
}

#[tokio::test]
async fn test_read_message_parses_header() {
    // Unit-test the header parser through a synchronous in-memory buffer.
    use std::io::Cursor;
    let data = b"Content-Length: 14\r\n\r\n{\"hello\":true}";
    let mut reader = BufReader::new(Cursor::new(&data[..]));
    let buf = read_message(&mut reader).await.unwrap();
    assert_eq!(String::from_utf8(buf).unwrap(), r#"{"hello":true}"#);
}

#[tokio::test]
async fn test_read_message_missing_content_length() {
    use std::io::Cursor;
    let data = b"Content-Type: application/json\r\n\r\nbody";
    let mut reader = BufReader::new(Cursor::new(&data[..]));
    let err = read_message(&mut reader).await.unwrap_err();
    assert!(
        err.to_string()
            .contains("missing or invalid Content-Length")
    );
}

#[tokio::test]
async fn test_read_message_eof_before_header() {
    use std::io::Cursor;
    let data = b"";
    let mut reader = BufReader::new(Cursor::new(&data[..]));
    let err = read_message(&mut reader).await.unwrap_err();
    assert!(err.to_string().contains("server closed stream"));
}

#[tokio::test]
async fn test_read_message_extra_headers_ignored() {
    use std::io::Cursor;
    let data = b"Content-Type: x\r\nContent-Length: 2\r\n\r\nab";
    let mut reader = BufReader::new(Cursor::new(&data[..]));
    let buf = read_message(&mut reader).await.unwrap();
    assert_eq!(String::from_utf8(buf).unwrap(), "ab");
}

#[tokio::test]
async fn test_read_message_empty_body() {
    use std::io::Cursor;
    let data = b"Content-Length: 0\r\n\r\n";
    let mut reader = BufReader::new(Cursor::new(&data[..]));
    let buf = read_message(&mut reader).await.unwrap();
    assert!(buf.is_empty());
}

#[tokio::test]
async fn test_request_returns_rpc_error() {
    let (server, client_transport) = tokio::io::duplex(1024);
    let (mut client, _rx) = client_from_duplex(client_transport);
    let (mut server_read, mut server_write) = split(server);

    let server_handle = tokio::spawn(async move {
        let req_json = read_one_message(&mut server_read).await;
        let req: JsonRpcRequest = serde_json::from_str(&req_json).expect("parse request");
        let resp = JsonRpcMessage {
            jsonrpc: "2.0".into(),
            payload: JsonRpcPayload::Response(JsonRpcResponse {
                id: req.id,
                result: None,
                error: Some(JsonRpcError {
                    code: -32600,
                    message: "Invalid Request".into(),
                    data: None,
                }),
            }),
        };
        let body = serde_json::to_string(&resp).unwrap();
        write_message(&mut server_write, &body).await.unwrap();
        server_write.flush().await.unwrap();
    });

    let err = client
        .request("test/method", serde_json::json!({}))
        .await
        .unwrap_err();
    assert!(matches!(err, LspError::Rpc(_)));
    server_handle.await.expect("server task");
}

#[tokio::test]
async fn test_ensure_initialized_blocks_when_not_initialized() {
    let (_server, client_transport) = tokio::io::duplex(1024);
    let (client, _rx) = client_from_duplex(client_transport);
    let err = client.ensure_initialized().unwrap_err();
    assert!(err.to_string().contains("not initialized"));
}

#[tokio::test]
async fn test_ensure_initialized_passes_when_initialized() {
    let (_server, client_transport) = tokio::io::duplex(1024);
    let (mut client, _rx) = client_from_duplex(client_transport);
    client.initialized = true;
    client.ensure_initialized().unwrap();
}

#[tokio::test]
async fn test_require_capability_enabled() {
    LspClient::require_capability(true, "x").unwrap();
}

#[tokio::test]
async fn test_require_capability_disabled() {
    let err = LspClient::require_capability(false, "x").unwrap_err();
    assert!(err.to_string().contains("server does not support x"));
}

#[tokio::test]
async fn test_notification_routing_to_receiver() {
    let (server, client_transport) = tokio::io::duplex(1024);
    let (_client, mut rx) = client_from_duplex(client_transport);
    let (_server_read, mut server_write) = split(server);

    let notif = JsonRpcMessage {
        jsonrpc: "2.0".into(),
        payload: JsonRpcPayload::Notification(JsonRpcNotification {
            method: "window/logMessage".into(),
            params: Some(serde_json::json!({ "type": 3, "message": "hi" })),
        }),
    };
    let body = serde_json::to_string(&notif).unwrap();
    write_message(&mut server_write, &body).await.unwrap();
    server_write.flush().await.unwrap();

    // Give the spawned reader a moment to process.
    tokio::time::sleep(std::time::Duration::from_millis(50)).await;

    match rx.try_recv().unwrap() {
        LspNotification::LogMessage { typ, message } => {
            assert_eq!(typ, crate::MessageType::Info);
            assert_eq!(message, "hi");
        }
        other => panic!("unexpected: {:?}", other),
    }
}
