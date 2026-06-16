//! JSON-RPC 2.0 message types.

use serde::{Deserialize, Serialize};

/// A complete JSON-RPC message.
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct JsonRpcMessage {
    /// JSON-RPC version (always "2.0").
    pub jsonrpc: String,
    /// The message payload.
    #[serde(flatten)]
    pub payload: JsonRpcPayload,
}

impl JsonRpcMessage {
    /// Create a new request message.
    #[must_use]
    pub fn request(
        id: RequestId,
        method: impl Into<String>,
        params: Option<serde_json::Value>,
    ) -> Self {
        Self {
            jsonrpc: "2.0".to_string(),
            payload: JsonRpcPayload::Request(JsonRpcRequest {
                id,
                method: method.into(),
                params,
            }),
        }
    }

    /// Create a new response message.
    #[must_use]
    pub fn response(
        id: RequestId,
        result: Option<serde_json::Value>,
        error: Option<JsonRpcError>,
    ) -> Self {
        Self {
            jsonrpc: "2.0".to_string(),
            payload: JsonRpcPayload::Response(JsonRpcResponse { id, result, error }),
        }
    }

    /// Create a new notification message.
    #[must_use]
    pub fn notification(method: impl Into<String>, params: Option<serde_json::Value>) -> Self {
        Self {
            jsonrpc: "2.0".to_string(),
            payload: JsonRpcPayload::Notification(JsonRpcNotification {
                method: method.into(),
                params,
            }),
        }
    }
}

/// The payload of a JSON-RPC message.
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
#[serde(untagged)]
pub enum JsonRpcPayload {
    /// A request expecting a response.
    Request(JsonRpcRequest),
    /// A response to a request.
    Response(JsonRpcResponse),
    /// A notification (no response expected).
    Notification(JsonRpcNotification),
}

/// A JSON-RPC request.
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct JsonRpcRequest {
    /// Request identifier.
    pub id: RequestId,
    /// Method name.
    pub method: String,
    /// Optional parameters.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub params: Option<serde_json::Value>,
}

/// A JSON-RPC response.
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct JsonRpcResponse {
    /// Request identifier matching the request.
    pub id: RequestId,
    /// Result value (present on success).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub result: Option<serde_json::Value>,
    /// Error value (present on failure).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub error: Option<JsonRpcError>,
}

/// A JSON-RPC notification (request without id).
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct JsonRpcNotification {
    /// Method name.
    pub method: String,
    /// Optional parameters.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub params: Option<serde_json::Value>,
}

/// A JSON-RPC request identifier.
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq, Hash)]
#[serde(untagged)]
pub enum RequestId {
    /// Numeric identifier.
    Number(i64),
    /// String identifier.
    String(String),
}

/// A JSON-RPC error object.
#[derive(thiserror::Error, Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
#[error("JSON-RPC error {code}: {message}")]
pub struct JsonRpcError {
    /// Error code.
    pub code: i64,
    /// Error message.
    pub message: String,
    /// Optional additional data.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub data: Option<serde_json::Value>,
}

/// Standard JSON-RPC error codes.
pub mod error_codes {
    /// Parse error.
    pub const PARSE_ERROR: i64 = -32700;
    /// Invalid request.
    pub const INVALID_REQUEST: i64 = -32600;
    /// Method not found.
    pub const METHOD_NOT_FOUND: i64 = -32601;
    /// Invalid params.
    pub const INVALID_PARAMS: i64 = -32602;
    /// Internal error.
    pub const INTERNAL_ERROR: i64 = -32603;
    /// Server error start.
    pub const SERVER_ERROR_START: i64 = -32099;
    /// Server error end.
    pub const SERVER_ERROR_END: i64 = -32000;
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::RpcError;
    use quickcheck::{Arbitrary, Gen, TestResult, quickcheck};

    // -----------------------------------------------------------------------
    // Edge-case unit tests
    // -----------------------------------------------------------------------

    #[test]
    fn test_request_serialize() {
        let msg = JsonRpcMessage::request(
            RequestId::Number(1),
            "initialize",
            Some(serde_json::json!({"processId": 42})),
        );
        let s = serde_json::to_string(&msg).unwrap();
        assert!(s.contains("\"jsonrpc\":\"2.0\""));
        assert!(s.contains("\"id\":1"));
        assert!(s.contains("\"method\":\"initialize\""));
    }

    #[test]
    fn test_response_deserialize() {
        let json = r#"{"jsonrpc":"2.0","id":1,"result":{"ok":true}}"#;
        let msg: JsonRpcMessage = serde_json::from_str(json).unwrap();
        match msg.payload {
            JsonRpcPayload::Response(resp) => {
                assert_eq!(resp.id, RequestId::Number(1));
                assert!(resp.result.is_some());
                assert!(resp.error.is_none());
            }
            _ => panic!("expected response"),
        }
    }

    #[test]
    fn test_notification_serialize() {
        let msg = JsonRpcMessage::notification("exit", None);
        let s = serde_json::to_string(&msg).unwrap();
        assert!(s.contains("\"method\":\"exit\""));
        assert!(!s.contains("\"id\""));
    }

    #[test]
    fn test_error_serialize() {
        let err = JsonRpcError {
            code: -32601,
            message: "Method not found".to_string(),
            data: None,
        };
        let s = serde_json::to_string(&err).unwrap();
        assert!(s.contains("-32601"));
        assert!(s.contains("Method not found"));
    }

    #[test]
    fn test_string_id() {
        let msg = JsonRpcMessage::request(RequestId::String("abc".to_string()), "test", None);
        let s = serde_json::to_string(&msg).unwrap();
        assert!(s.contains("\"id\":\"abc\""));
    }

    #[test]
    fn test_response_with_error_only() {
        let json = r#"{"jsonrpc":"2.0","id":"x","error":{"code":-32601,"message":"nope"}}"#;
        let msg: JsonRpcMessage = serde_json::from_str(json).unwrap();
        match msg.payload {
            JsonRpcPayload::Response(resp) => {
                assert_eq!(resp.id, RequestId::String("x".to_string()));
                assert!(resp.result.is_none());
                let err = resp.error.unwrap();
                assert_eq!(err.code, -32601);
                assert_eq!(err.message, "nope");
            }
            _ => panic!("expected response"),
        }
    }

    #[test]
    fn test_response_with_neither_result_nor_error() {
        let json = r#"{"jsonrpc":"2.0","id":7}"#;
        let msg: JsonRpcMessage = serde_json::from_str(json).unwrap();
        match msg.payload {
            JsonRpcPayload::Response(resp) => {
                assert_eq!(resp.id, RequestId::Number(7));
                assert!(resp.result.is_none());
                assert!(resp.error.is_none());
            }
            _ => panic!("expected response"),
        }
    }

    #[test]
    fn test_request_with_null_params_serializes_params() {
        let msg =
            JsonRpcMessage::request(RequestId::Number(1), "test", Some(serde_json::Value::Null));
        let s = serde_json::to_string(&msg).unwrap();
        assert!(s.contains("\"params\":null"));
    }

    #[test]
    fn test_notification_without_params_omits_field() {
        let msg = JsonRpcMessage::notification("exit", None);
        let s = serde_json::to_string(&msg).unwrap();
        assert!(!s.contains("\"params\""));
    }

    #[test]
    fn test_error_display_format() {
        let err = JsonRpcError {
            code: -32601,
            message: "Method not found".to_string(),
            data: None,
        };
        let text = err.to_string();
        assert!(text.contains("-32601"));
        assert!(text.contains("Method not found"));
    }

    #[test]
    fn test_error_codes() {
        assert_eq!(error_codes::PARSE_ERROR, -32700);
        assert_eq!(error_codes::INVALID_REQUEST, -32600);
        assert_eq!(error_codes::METHOD_NOT_FOUND, -32601);
        assert_eq!(error_codes::INVALID_PARAMS, -32602);
        assert_eq!(error_codes::INTERNAL_ERROR, -32603);
        assert!(error_codes::SERVER_ERROR_START <= error_codes::SERVER_ERROR_END);
    }

    #[test]
    fn test_rpc_error_from_json_rpc_error() {
        let err = JsonRpcError {
            code: -32601,
            message: "m".to_string(),
            data: None,
        };
        let rpc_err: RpcError = err.clone().into();
        assert_eq!(rpc_err, RpcError::Rpc(err));
    }

    // -----------------------------------------------------------------------
    // Property tests
    // -----------------------------------------------------------------------

    /// A wrapper around `serde_json::Value` so we can give it a `quickcheck`
    /// `Arbitrary` implementation that stays within serializable JSON.
    ///
    /// Values are intentionally shallow (no nested arrays/objects) to avoid
    /// stack overflow during quickcheck generation/shrinking.
    #[derive(Clone, Debug)]
    struct JsonValue(serde_json::Value);

    fn arb_json_primitive(g: &mut Gen) -> serde_json::Value {
        match u8::arbitrary(g) % 4 {
            0 => serde_json::Value::Null,
            1 => serde_json::Value::Bool(bool::arbitrary(g)),
            2 => serde_json::Value::Number(serde_json::Number::from(i64::arbitrary(g))),
            _ => serde_json::Value::String(String::arbitrary(g)),
        }
    }

    impl Arbitrary for JsonValue {
        fn arbitrary(g: &mut Gen) -> Self {
            let size = g.size().max(1);
            match u8::arbitrary(g) % 10 {
                0..=6 => JsonValue(arb_json_primitive(g)),
                7 => {
                    let len = usize::arbitrary(g) % size.min(8);
                    JsonValue(serde_json::Value::Array(
                        (0..len).map(|_| arb_json_primitive(g)).collect(),
                    ))
                }
                _ => {
                    let len = usize::arbitrary(g) % size.min(8);
                    let mut map = serde_json::Map::new();
                    for _ in 0..len {
                        let key = String::arbitrary(g);
                        if !key.is_empty() {
                            map.insert(key, arb_json_primitive(g));
                        }
                    }
                    JsonValue(serde_json::Value::Object(map))
                }
            }
        }

        fn shrink(&self) -> Box<dyn Iterator<Item = Self>> {
            match &self.0 {
                serde_json::Value::Array(arr) => {
                    let iter = arr.clone().into_iter().map(JsonValue);
                    Box::new(iter)
                }
                serde_json::Value::Object(map) => {
                    let iter = map.clone().into_iter().map(|(_, v)| JsonValue(v));
                    Box::new(iter)
                }
                _ => Box::new(std::iter::empty()),
            }
        }
    }

    impl From<JsonValue> for serde_json::Value {
        fn from(v: JsonValue) -> Self {
            v.0
        }
    }

    /// Convert an optional generated JSON value into the form that survives a
    /// serde round-trip. `Option<Value::Null>` deserializes back as `None`, so
    /// we normalise `Some(Null)` to `None` for reliable property tests.
    fn opt_value(v: Option<JsonValue>) -> Option<serde_json::Value> {
        v.and_then(|jv| if jv.0.is_null() { None } else { Some(jv.0) })
    }

    impl Arbitrary for RequestId {
        fn arbitrary(g: &mut Gen) -> Self {
            if bool::arbitrary(g) {
                RequestId::Number(i64::arbitrary(g))
            } else {
                RequestId::String(String::arbitrary(g))
            }
        }
    }

    impl Arbitrary for JsonRpcError {
        fn arbitrary(g: &mut Gen) -> Self {
            Self {
                code: i64::arbitrary(g),
                message: String::arbitrary(g),
                data: opt_value(Option::<JsonValue>::arbitrary(g)),
            }
        }
    }

    fn roundtrip<
        T: serde::Serialize + serde::de::DeserializeOwned + PartialEq + std::fmt::Debug,
    >(
        value: T,
    ) -> bool {
        let json = match serde_json::to_string(&value) {
            Ok(j) => j,
            Err(_) => return false,
        };
        match serde_json::from_str::<T>(&json) {
            Ok(decoded) => decoded == value,
            Err(_) => false,
        }
    }

    #[test]
    fn prop_request_id_roundtrip() {
        fn prop(id: RequestId) -> bool {
            roundtrip(id)
        }
        quickcheck(prop as fn(RequestId) -> bool);
    }

    #[test]
    fn prop_jsonrpc_error_roundtrip() {
        fn prop(err: JsonRpcError) -> bool {
            roundtrip(err)
        }
        quickcheck(prop as fn(JsonRpcError) -> bool);
    }

    #[test]
    fn prop_request_message_roundtrip() {
        fn prop(id: RequestId, method: String, params: Option<JsonValue>) -> TestResult {
            if method.is_empty() {
                return TestResult::discard();
            }
            let msg = JsonRpcMessage::request(id, method, opt_value(params));
            TestResult::from_bool(roundtrip(msg))
        }
        quickcheck(prop as fn(RequestId, String, Option<JsonValue>) -> TestResult);
    }

    #[test]
    fn prop_response_message_roundtrip() {
        fn prop(id: RequestId, result: Option<JsonValue>, error: Option<JsonRpcError>) -> bool {
            let msg = JsonRpcMessage::response(id, opt_value(result), error);
            roundtrip(msg)
        }
        quickcheck(prop as fn(RequestId, Option<JsonValue>, Option<JsonRpcError>) -> bool);
    }

    #[test]
    fn prop_notification_message_roundtrip() {
        fn prop(method: String, params: Option<JsonValue>) -> TestResult {
            if method.is_empty() {
                return TestResult::discard();
            }
            let msg = JsonRpcMessage::notification(method, opt_value(params));
            TestResult::from_bool(roundtrip(msg))
        }
        quickcheck(prop as fn(String, Option<JsonValue>) -> TestResult);
    }
}
