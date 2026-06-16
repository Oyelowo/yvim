//! JSON-RPC interface for external tools.

use crate::{ApiError, Result};
use serde::{Deserialize, Serialize};
use serde_json::Value;

/// Version string for the JSON-RPC protocol.
pub const JSONRPC_VERSION: &str = "2.0";

/// A JSON-RPC request.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct JsonRpcRequest {
    /// JSON-RPC version.
    pub jsonrpc: String,
    /// Method name.
    pub method: String,
    /// Parameters.
    pub params: Option<Value>,
    /// Request ID.
    pub id: Value,
}

impl JsonRpcRequest {
    /// Create a new JSON-RPC request.
    pub fn new(method: impl Into<String>, params: Option<Value>, id: impl Into<Value>) -> Self {
        Self {
            jsonrpc: JSONRPC_VERSION.into(),
            method: method.into(),
            params,
            id: id.into(),
        }
    }

    /// Parse from a JSON string.
    pub fn from_json(s: &str) -> Result<Self> {
        serde_json::from_str(s).map_err(|e| ApiError::Rpc(e.to_string()))
    }

    /// Serialize to a JSON string.
    pub fn to_json(&self) -> Result<String> {
        serde_json::to_string(self).map_err(|e| ApiError::Rpc(e.to_string()))
    }
}

/// A JSON-RPC response.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct JsonRpcResponse {
    /// JSON-RPC version.
    pub jsonrpc: String,
    /// Result payload (null on error).
    pub result: Option<Value>,
    /// Error payload (null on success).
    pub error: Option<JsonRpcError>,
    /// Request ID.
    pub id: Value,
}

impl JsonRpcResponse {
    /// Create a successful response.
    pub fn success(result: Value, id: impl Into<Value>) -> Self {
        Self {
            jsonrpc: JSONRPC_VERSION.into(),
            result: Some(result),
            error: None,
            id: id.into(),
        }
    }

    /// Create an error response.
    pub fn error(code: i32, message: impl Into<String>, id: impl Into<Value>) -> Self {
        Self {
            jsonrpc: JSONRPC_VERSION.into(),
            result: None,
            error: Some(JsonRpcError {
                code,
                message: message.into(),
                data: None,
            }),
            id: id.into(),
        }
    }

    /// Serialize to a JSON string.
    pub fn to_json(&self) -> Result<String> {
        serde_json::to_string(self).map_err(|e| ApiError::Rpc(e.to_string()))
    }
}

/// JSON-RPC error object.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct JsonRpcError {
    /// Error code.
    pub code: i32,
    /// Error message.
    pub message: String,
    /// Additional error data.
    pub data: Option<Value>,
}

/// Standard JSON-RPC error codes.
pub mod error_codes {
    /// Invalid JSON.
    pub const PARSE_ERROR: i32 = -32700;
    /// Invalid request object.
    pub const INVALID_REQUEST: i32 = -32600;
    /// Method not found.
    pub const METHOD_NOT_FOUND: i32 = -32601;
    /// Invalid parameters.
    pub const INVALID_PARAMS: i32 = -32602;
    /// Internal error.
    pub const INTERNAL_ERROR: i32 = -32603;
    /// Server error range start.
    pub const SERVER_ERROR_START: i32 = -32099;
    /// Server error range end.
    pub const SERVER_ERROR_END: i32 = -32000;
}

/// Process a raw JSON-RPC request string and return a response string.
///
/// The `handler` closure receives the method name and params and must
/// produce either a result [`Value`] or an [`ApiError`].
/// Handler signature for JSON-RPC method dispatch.
pub type ApiHandler<'a> =
    &'a mut dyn FnMut(&str, Option<Value>) -> std::result::Result<Value, ApiError>;

/// Dispatch a JSON-RPC request to `handler` and serialize the response.
///
/// Parse errors are turned into a JSON-RPC [`error_codes::PARSE_ERROR`]
/// response rather than a transport [`Result::Err`], so the caller always
/// receives a response string for well-formed or parseable input.
pub fn handle_request(request_json: &str, handler: ApiHandler<'_>) -> Result<String> {
    let req = match JsonRpcRequest::from_json(request_json) {
        Ok(req) => req,
        Err(e) => {
            return JsonRpcResponse::error(error_codes::PARSE_ERROR, e.to_string(), Value::Null)
                .to_json();
        }
    };
    let id = req.id.clone();

    let resp = match handler(&req.method, req.params) {
        Ok(result) => JsonRpcResponse::success(result, id),
        Err(e) => {
            let code = match &e {
                ApiError::InvalidParams(_) => error_codes::INVALID_PARAMS,
                ApiError::UnknownCommand(_) => error_codes::METHOD_NOT_FOUND,
                _ => error_codes::INTERNAL_ERROR,
            };
            JsonRpcResponse::error(code, e.to_string(), id)
        }
    };

    resp.to_json()
}

#[cfg(test)]
mod tests {
    use super::*;
    use quickcheck::quickcheck;

    #[test]
    fn test_request_serde_roundtrip() {
        let req = JsonRpcRequest::new(
            "open_file",
            Some(serde_json::json!({"path": "/tmp/test.txt"})),
            1,
        );
        let json = req.to_json().unwrap();
        let back = JsonRpcRequest::from_json(&json).unwrap();
        assert_eq!(req.method, back.method);
        assert_eq!(req.id, back.id);
    }

    #[test]
    fn test_success_response() {
        let resp = JsonRpcResponse::success(serde_json::json!("ok"), 42);
        assert!(resp.result.is_some());
        assert!(resp.error.is_none());
        assert_eq!(resp.id, serde_json::json!(42));
    }

    #[test]
    fn test_error_response() {
        let resp = JsonRpcResponse::error(error_codes::METHOD_NOT_FOUND, "nope", 7);
        assert!(resp.result.is_none());
        assert!(resp.error.is_some());
        let err = resp.error.unwrap();
        assert_eq!(err.code, error_codes::METHOD_NOT_FOUND);
    }

    #[test]
    fn test_handle_request_success() {
        let req = JsonRpcRequest::new("ping", None, 99).to_json().unwrap();
        let mut handler = |method: &str, _params: Option<Value>| {
            if method == "ping" {
                Ok(serde_json::json!("pong"))
            } else {
                Err(ApiError::UnknownCommand(method.into()))
            }
        };
        let resp_json = handle_request(&req, &mut handler).unwrap();
        let resp: JsonRpcResponse = serde_json::from_str(&resp_json).unwrap();
        assert_eq!(resp.result, Some(serde_json::json!("pong")));
    }

    #[test]
    fn test_handle_request_error() {
        let req = JsonRpcRequest::new("bad", None, 1).to_json().unwrap();
        let mut handler =
            |_method: &str, _params: Option<Value>| Err(ApiError::UnknownCommand("bad".into()));
        let resp_json = handle_request(&req, &mut handler).unwrap();
        let resp: JsonRpcResponse = serde_json::from_str(&resp_json).unwrap();
        assert!(resp.error.is_some());
        let err = resp.error.unwrap();
        assert_eq!(err.code, error_codes::METHOD_NOT_FOUND);
    }

    #[test]
    fn test_request_full_serde_roundtrip() {
        let req = JsonRpcRequest::new(
            "open_file",
            Some(serde_json::json!({"path": "/tmp/test.txt"})),
            1,
        );
        let json = req.to_json().unwrap();
        let back = JsonRpcRequest::from_json(&json).unwrap();
        assert_eq!(req, back);
    }

    #[test]
    fn test_request_from_json_invalid() {
        let result = JsonRpcRequest::from_json("not json");
        assert!(matches!(result, Err(ApiError::Rpc(_))));
    }

    #[test]
    fn test_request_with_string_id_roundtrip() {
        let req = JsonRpcRequest::new("ping", None, "request-7");
        let back = JsonRpcRequest::from_json(&req.to_json().unwrap()).unwrap();
        assert_eq!(back.id, serde_json::json!("request-7"));
    }

    #[test]
    fn test_response_success_serde_roundtrip() {
        let resp = JsonRpcResponse::success(serde_json::json!({"status": "ok"}), 42);
        let json = resp.to_json().unwrap();
        let back: JsonRpcResponse = serde_json::from_str(&json).unwrap();
        assert_eq!(resp, back);
    }

    #[test]
    fn test_response_error_serde_roundtrip() {
        let resp = JsonRpcResponse::error(error_codes::INVALID_PARAMS, "bad params", 7);
        let json = resp.to_json().unwrap();
        let back: JsonRpcResponse = serde_json::from_str(&json).unwrap();
        assert_eq!(resp, back);
    }

    #[test]
    fn test_error_codes_values() {
        assert_eq!(error_codes::PARSE_ERROR, -32700);
        assert_eq!(error_codes::INVALID_REQUEST, -32600);
        assert_eq!(error_codes::METHOD_NOT_FOUND, -32601);
        assert_eq!(error_codes::INVALID_PARAMS, -32602);
        assert_eq!(error_codes::INTERNAL_ERROR, -32603);
        assert_eq!(error_codes::SERVER_ERROR_START, -32099);
        assert_eq!(error_codes::SERVER_ERROR_END, -32000);
    }

    #[test]
    fn test_handle_request_invalid_json_returns_parse_error() {
        let mut handler = |_method: &str, _params: Option<Value>| Ok(serde_json::json!(null));
        let resp_json = handle_request("not valid json", &mut handler).unwrap();
        let resp: JsonRpcResponse = serde_json::from_str(&resp_json).unwrap();
        assert!(resp.error.is_some());
        let err = resp.error.unwrap();
        assert_eq!(err.code, error_codes::PARSE_ERROR);
        assert_eq!(resp.id, serde_json::Value::Null);
    }

    #[test]
    fn test_handle_request_invalid_params_error_code() {
        let req = JsonRpcRequest::new("send_keys", None, 1).to_json().unwrap();
        let mut handler = |_method: &str, _params: Option<Value>| {
            Err(ApiError::InvalidParams("missing keys".into()))
        };
        let resp_json = handle_request(&req, &mut handler).unwrap();
        let resp: JsonRpcResponse = serde_json::from_str(&resp_json).unwrap();
        let err = resp.error.unwrap();
        assert_eq!(err.code, error_codes::INVALID_PARAMS);
    }

    #[test]
    fn test_handle_request_internal_error_code() {
        let req = JsonRpcRequest::new("anything", None, 1).to_json().unwrap();
        let mut handler = |_method: &str, _params: Option<Value>| Err(ApiError::NotReady);
        let resp_json = handle_request(&req, &mut handler).unwrap();
        let resp: JsonRpcResponse = serde_json::from_str(&resp_json).unwrap();
        let err = resp.error.unwrap();
        assert_eq!(err.code, error_codes::INTERNAL_ERROR);
    }

    #[test]
    fn test_jsonrpc_version_constant() {
        assert_eq!(JSONRPC_VERSION, "2.0");
    }

    quickcheck! {
        fn prop_request_roundtrip(method: String, id: u64) -> bool {
            let req = JsonRpcRequest::new(method, None, id);
            let json = req.to_json().unwrap();
            let back = JsonRpcRequest::from_json(&json).unwrap();
            req == back
        }
    }

    quickcheck! {
        fn prop_response_success_roundtrip(result: String, id: i64) -> bool {
            let resp = JsonRpcResponse::success(Value::String(result), id);
            let json = resp.to_json().unwrap();
            let back: JsonRpcResponse = serde_json::from_str(&json).unwrap();
            resp == back
        }
    }

    quickcheck! {
        fn prop_response_error_roundtrip(message: String, code: i32, id: u64) -> bool {
            let resp = JsonRpcResponse::error(code, message, id);
            let json = resp.to_json().unwrap();
            let back: JsonRpcResponse = serde_json::from_str(&json).unwrap();
            resp == back
        }
    }
}
