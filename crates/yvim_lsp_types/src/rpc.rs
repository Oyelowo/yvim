//! JSON-RPC 2.0 message types used by the Language Server Protocol.

use serde::{Deserialize, Serialize};

/// A complete JSON-RPC message envelope.
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct JsonRpcMessage {
    pub jsonrpc: String,
    #[serde(flatten)]
    pub payload: JsonRpcPayload,
}

/// The payload of a JSON-RPC message: request, response, or notification.
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
#[serde(untagged)]
pub enum JsonRpcPayload {
    Request(JsonRpcRequest),
    Response(JsonRpcResponse),
    Notification(JsonRpcNotification),
}

/// A JSON-RPC request.
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct JsonRpcRequest {
    pub id: RequestId,
    pub method: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub params: Option<serde_json::Value>,
}

/// A JSON-RPC response.
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct JsonRpcResponse {
    pub id: RequestId,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub result: Option<serde_json::Value>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub error: Option<JsonRpcError>,
}

/// A JSON-RPC notification (no id).
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct JsonRpcNotification {
    pub method: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub params: Option<serde_json::Value>,
}

/// Unique identifier for a JSON-RPC request.
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq, Hash)]
#[serde(untagged)]
pub enum RequestId {
    Number(i64),
    String(String),
}

/// A JSON-RPC error object.
#[derive(thiserror::Error, Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
#[error("JSON-RPC error {code}: {message}")]
pub struct JsonRpcError {
    pub code: i64,
    pub message: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub data: Option<serde_json::Value>,
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn test_request_id_number_roundtrip() {
        let id = RequestId::Number(42);
        let json = serde_json::to_string(&id).unwrap();
        assert_eq!(json, "42");
        let de: RequestId = serde_json::from_str(&json).unwrap();
        assert_eq!(id, de);
    }

    #[test]
    fn test_request_id_string_roundtrip() {
        let id = RequestId::String("abc".to_string());
        let json = serde_json::to_string(&id).unwrap();
        assert_eq!(json, "\"abc\"");
        let de: RequestId = serde_json::from_str(&json).unwrap();
        assert_eq!(id, de);
    }

    #[test]
    fn test_request_id_negative_number() {
        let id = RequestId::Number(-1);
        let json = serde_json::to_string(&id).unwrap();
        let de: RequestId = serde_json::from_str(&json).unwrap();
        assert_eq!(id, de);
    }

    #[test]
    fn test_json_rpc_request_roundtrip() {
        let req = JsonRpcRequest {
            id: RequestId::Number(1),
            method: "initialize".to_string(),
            params: Some(json!({"key": "value"})),
        };
        let json = serde_json::to_string(&req).unwrap();
        let de: JsonRpcRequest = serde_json::from_str(&json).unwrap();
        assert_eq!(req, de);
    }

    #[test]
    fn test_json_rpc_request_no_params_omitted() {
        let req = JsonRpcRequest {
            id: RequestId::String("id".to_string()),
            method: "shutdown".to_string(),
            params: None,
        };
        let json = serde_json::to_string(&req).unwrap();
        assert!(!json.contains("params"));
        let de: JsonRpcRequest = serde_json::from_str(&json).unwrap();
        assert_eq!(req, de);
    }

    #[test]
    fn test_json_rpc_response_roundtrip() {
        let resp = JsonRpcResponse {
            id: RequestId::Number(1),
            result: Some(json!("ok")),
            error: None,
        };
        let json = serde_json::to_string(&resp).unwrap();
        let de: JsonRpcResponse = serde_json::from_str(&json).unwrap();
        assert_eq!(resp, de);
    }

    #[test]
    fn test_json_rpc_response_with_error() {
        let resp = JsonRpcResponse {
            id: RequestId::Number(1),
            result: None,
            error: Some(JsonRpcError {
                code: -32600,
                message: "Invalid Request".to_string(),
                data: Some(json!({"detail": "missing"})),
            }),
        };
        let json = serde_json::to_string(&resp).unwrap();
        let de: JsonRpcResponse = serde_json::from_str(&json).unwrap();
        assert_eq!(resp, de);
    }

    #[test]
    fn test_json_rpc_response_none_result() {
        let resp = JsonRpcResponse {
            id: RequestId::Number(99),
            result: None,
            error: None,
        };
        let json = serde_json::to_string(&resp).unwrap();
        let de: JsonRpcResponse = serde_json::from_str(&json).unwrap();
        assert_eq!(resp, de);
    }

    #[test]
    fn test_json_rpc_notification_roundtrip() {
        let notif = JsonRpcNotification {
            method: "textDocument/didOpen".to_string(),
            params: Some(json!({"uri": "file:///tmp"})),
        };
        let json = serde_json::to_string(&notif).unwrap();
        let de: JsonRpcNotification = serde_json::from_str(&json).unwrap();
        assert_eq!(notif, de);
    }

    #[test]
    fn test_json_rpc_notification_no_params() {
        let notif = JsonRpcNotification {
            method: "initialized".to_string(),
            params: None,
        };
        let json = serde_json::to_string(&notif).unwrap();
        assert!(!json.contains("params"));
        let de: JsonRpcNotification = serde_json::from_str(&json).unwrap();
        assert_eq!(notif, de);
    }

    #[test]
    fn test_json_rpc_message_request_roundtrip() {
        let msg = JsonRpcMessage {
            jsonrpc: "2.0".to_string(),
            payload: JsonRpcPayload::Request(JsonRpcRequest {
                id: RequestId::Number(1),
                method: "initialize".to_string(),
                params: None,
            }),
        };
        let json = serde_json::to_string(&msg).unwrap();
        assert!(json.contains("\"jsonrpc\":\"2.0\""));
        assert!(json.contains("\"method\":\"initialize\""));
        let de: JsonRpcMessage = serde_json::from_str(&json).unwrap();
        assert_eq!(msg, de);
    }

    #[test]
    fn test_json_rpc_message_response_roundtrip() {
        let msg = JsonRpcMessage {
            jsonrpc: "2.0".to_string(),
            payload: JsonRpcPayload::Response(JsonRpcResponse {
                id: RequestId::Number(1),
                result: Some(json!("ok")),
                error: None,
            }),
        };
        let json = serde_json::to_string(&msg).unwrap();
        let de: JsonRpcMessage = serde_json::from_str(&json).unwrap();
        assert_eq!(msg, de);
    }

    #[test]
    fn test_json_rpc_message_notification_roundtrip() {
        let msg = JsonRpcMessage {
            jsonrpc: "2.0".to_string(),
            payload: JsonRpcPayload::Notification(JsonRpcNotification {
                method: "initialized".to_string(),
                params: None,
            }),
        };
        let json = serde_json::to_string(&msg).unwrap();
        let de: JsonRpcMessage = serde_json::from_str(&json).unwrap();
        assert_eq!(msg, de);
    }

    #[test]
    fn test_json_rpc_error_display() {
        let err = JsonRpcError {
            code: -32600,
            message: "Invalid Request".to_string(),
            data: None,
        };
        assert_eq!(err.to_string(), "JSON-RPC error -32600: Invalid Request");
    }

    #[test]
    fn test_json_rpc_error_roundtrip() {
        let err = JsonRpcError {
            code: 123,
            message: "something went wrong".to_string(),
            data: Some(json!({"extra": true})),
        };
        let json = serde_json::to_string(&err).unwrap();
        let de: JsonRpcError = serde_json::from_str(&json).unwrap();
        assert_eq!(err, de);
    }

    #[test]
    fn test_json_rpc_error_no_data_omitted() {
        let err = JsonRpcError {
            code: 0,
            message: "ok".to_string(),
            data: None,
        };
        let json = serde_json::to_string(&err).unwrap();
        assert!(!json.contains("data"));
        let de: JsonRpcError = serde_json::from_str(&json).unwrap();
        assert_eq!(err, de);
    }
}
