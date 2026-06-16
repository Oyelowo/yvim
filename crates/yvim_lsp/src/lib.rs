//! yvim_lsp — Minimal LSP client for yvim.

pub mod client;
pub mod progress;
pub mod types;
pub mod util;
pub mod workspace_edit;

pub use client::LspClient;
pub use progress::{ProgressState, ProgressToken, ProgressTracker, parse_progress_notification};
pub use types::*;
pub use util::{handle_notification, parse_capabilities, parse_content_length, path_to_uri};
pub use workspace_edit::{
    Buffers, InMemoryBuffers, WorkspaceEditApplier, WorkspaceEditError, apply_text_edits,
};

use thiserror::Error;

/// Errors that can occur in the LSP client.
#[derive(Error, Debug)]
pub enum LspError {
    #[error("IO error: {0}")]
    Io(#[from] std::io::Error),
    #[error("JSON error: {0}")]
    Json(#[from] serde_json::Error),
    #[error("Server not running")]
    ServerNotRunning,
    #[error("Request timeout")]
    Timeout,
    #[error("RPC error: {0}")]
    Rpc(yvim_lsp_types::JsonRpcError),
    #[error("{0}")]
    Other(String),
}

/// Result type alias for LSP operations.
pub type LspResult<T> = Result<T, LspError>;

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::Path;

    #[test]
    fn test_lsp_error_display() {
        let e = LspError::ServerNotRunning;
        assert_eq!(e.to_string(), "Server not running");

        let e = LspError::Timeout;
        assert_eq!(e.to_string(), "Request timeout");
    }

    #[test]
    fn test_lsp_error_from_io() {
        let io_err = std::io::Error::new(std::io::ErrorKind::NotFound, "file missing");
        let e: LspError = io_err.into();
        assert!(matches!(e, LspError::Io(_)));
    }

    #[test]
    fn test_path_to_uri_nonexistent() {
        // path_to_uri should not panic on non-existent paths
        let uri = path_to_uri(Path::new("/definitely/does/not/exist"));
        assert!(uri.starts_with("file://"));
    }

    #[test]
    fn test_server_capabilities_default() {
        let caps = ServerCapabilities {
            hover_provider: false,
            definition_provider: true,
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
        };
        assert!(!caps.hover_provider);
        assert!(caps.definition_provider);
    }

    #[test]
    fn test_message_type_enum() {
        assert_eq!(MessageType::Error as i32, 1);
        assert_eq!(MessageType::Warning as i32, 2);
        assert_eq!(MessageType::Info as i32, 3);
        assert_eq!(MessageType::Log as i32, 4);
    }

    #[test]
    fn test_text_document_content_change_event_serde() {
        let event = TextDocumentContentChangeEvent {
            range: Some(yvim_lsp_types::Range {
                start: yvim_lsp_types::Position {
                    line: 0,
                    character: 0,
                },
                end: yvim_lsp_types::Position {
                    line: 0,
                    character: 5,
                },
            }),
            text: "hello".to_string(),
        };
        let json = serde_json::to_string(&event).unwrap();
        assert!(json.contains("hello"));

        let back: TextDocumentContentChangeEvent = serde_json::from_str(&json).unwrap();
        assert_eq!(back.text, "hello");
        assert!(back.range.is_some());
    }

    #[test]
    fn test_diagnostic_deserialize() {
        let json = serde_json::json!({
            "range": {
                "start": { "line": 1, "character": 2 },
                "end": { "line": 1, "character": 5 }
            },
            "severity": 1,
            "message": "test error"
        });
        let d: Diagnostic = serde_json::from_value(json).unwrap();
        assert_eq!(d.message, "test error");
        assert_eq!(d.severity, Some(1));
    }

    #[test]
    fn test_progress_value_clone() {
        let v = ProgressValue::Begin {
            title: "Indexing".into(),
            message: Some("50%".into()),
            cancellable: Some(true),
        };
        let cloned = v.clone();
        match (&v, &cloned) {
            (ProgressValue::Begin { title: t1, .. }, ProgressValue::Begin { title: t2, .. }) => {
                assert_eq!(t1, t2)
            }
            _ => panic!("clone mismatch"),
        }
    }

    #[test]
    fn test_lsp_notification_clone() {
        let n = LspNotification::LogMessage {
            typ: MessageType::Info,
            message: "hello".into(),
        };
        let cloned = n.clone();
        match (&n, &cloned) {
            (
                LspNotification::LogMessage { message: m1, .. },
                LspNotification::LogMessage { message: m2, .. },
            ) => assert_eq!(m1, m2),
            _ => panic!("clone mismatch"),
        }
    }

    #[test]
    fn test_lsp_error_json() {
        let json_err = serde_json::from_str::<serde_json::Value>("not valid").unwrap_err();
        let e: LspError = json_err.into();
        assert!(matches!(e, LspError::Json(_)));
        assert!(e.to_string().contains("JSON"));
    }

    #[test]
    fn test_lsp_error_rpc() {
        let rpc_err = yvim_lsp_types::JsonRpcError {
            code: -32600,
            message: "Invalid Request".into(),
            data: None,
        };
        let e = LspError::Rpc(rpc_err);
        assert!(e.to_string().contains("Invalid Request"));
    }

    #[test]
    fn test_lsp_error_other() {
        let e = LspError::Other("custom error".into());
        assert_eq!(e.to_string(), "custom error");
    }

    #[test]
    fn test_workspace_edit_error_display() {
        let e = WorkspaceEditError::MissingBuffer("file:///x.rs".into());
        assert!(e.to_string().contains("file:///x.rs"));

        let e = WorkspaceEditError::NeedsConfirmation {
            id: "ann1".into(),
            label: "Rename".into(),
        };
        assert!(e.to_string().contains("ann1"));
        assert!(e.to_string().contains("Rename"));
    }
}
