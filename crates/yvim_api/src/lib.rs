//! `yvim_api` — External API for YVIM integrations.
//!
//! Provides [`YvimApi`] for programmatic control, [`JsonRpcRequest`] /
//! [`JsonRpcResponse`] for JSON-RPC communication, and [`handle_request`]
//! for dispatching RPC calls.

#![warn(missing_docs)]

pub mod api;
pub mod error;
pub mod rpc;

pub use api::{BufferInfo, YvimApi};
pub use error::{ApiError, Result};
pub use rpc::{JsonRpcError, JsonRpcRequest, JsonRpcResponse, error_codes, handle_request};

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_api_rpc_integration() {
        let mut api = YvimApi::new();

        // Simulate an RPC open_file call
        let req = JsonRpcRequest::new(
            "open_file",
            Some(serde_json::json!({"path": "/tmp/rpc.txt"})),
            1,
        );

        let mut handler = |method: &str, params: Option<serde_json::Value>| match method {
            "open_file" => {
                let path = params
                    .and_then(|p| p.get("path")?.as_str().map(|s| s.to_string()))
                    .ok_or_else(|| ApiError::InvalidParams("missing path".into()))?;
                let info = api.open_file(&path)?;
                Ok(serde_json::to_value(info).unwrap())
            }
            "send_keys" => {
                let keys = params
                    .and_then(|p| p.get("keys")?.as_str().map(|s| s.to_string()))
                    .ok_or_else(|| ApiError::InvalidParams("missing keys".into()))?;
                api.send_keys(&keys)?;
                Ok(serde_json::json!(null))
            }
            "get_current_buffer" => {
                let info = api.get_current_buffer()?;
                Ok(serde_json::to_value(info).unwrap())
            }
            "execute_command" => {
                let cmd = params
                    .and_then(|p| p.get("command")?.as_str().map(|s| s.to_string()))
                    .ok_or_else(|| ApiError::InvalidParams("missing command".into()))?;
                api.execute_command(&cmd)
            }
            _ => Err(ApiError::UnknownCommand(method.into())),
        };

        let resp_json = rpc::handle_request(&req.to_json().unwrap(), &mut handler).unwrap();
        let resp: JsonRpcResponse = serde_json::from_str(&resp_json).unwrap();
        assert!(resp.result.is_some());
        assert_eq!(resp.result.unwrap()["name"], "rpc.txt");
    }

    #[test]
    fn test_api_rpc_invalid_method() {
        let req = JsonRpcRequest::new("nope", None, 1);

        let mut handler = |method: &str, _params: Option<serde_json::Value>| {
            Err(ApiError::UnknownCommand(method.into()))
        };

        let resp_json = rpc::handle_request(&req.to_json().unwrap(), &mut handler).unwrap();
        let resp: JsonRpcResponse = serde_json::from_str(&resp_json).unwrap();
        assert!(resp.error.is_some());
    }
}
