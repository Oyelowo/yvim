//! Utility functions for the LSP client.

use std::path::Path;

use crate::{LspNotification, MessageType, ServerCapabilities};
use yvim_lsp_types::JsonRpcNotification;

/// Convert a filesystem path to a `file://` URI.
pub fn path_to_uri(path: &Path) -> String {
    format!(
        "file://{}",
        path.canonicalize()
            .unwrap_or_else(|_| path.to_path_buf())
            .display()
    )
}

/// Parse Content-Length header value.
pub fn parse_content_length(header: &str) -> usize {
    header
        .trim()
        .strip_prefix("Content-Length: ")
        .and_then(|s| s.parse().ok())
        .unwrap_or(0)
}

fn bool_or_object(v: Option<&serde_json::Value>) -> bool {
    v.map(|v| v.as_bool().unwrap_or(!v.is_null()))
        .unwrap_or(false)
}

fn object_present(v: Option<&serde_json::Value>) -> bool {
    v.map(|v| !v.is_null()).unwrap_or(false)
}

/// Parse server capabilities from the initialize response.
pub fn parse_capabilities(value: &serde_json::Value) -> ServerCapabilities {
    let caps = value.get("capabilities").cloned().unwrap_or_default();
    ServerCapabilities {
        hover_provider: bool_or_object(caps.get("hoverProvider")),
        definition_provider: bool_or_object(caps.get("definitionProvider")),
        completion_provider: object_present(caps.get("completionProvider")),
        document_formatting_provider: bool_or_object(caps.get("documentFormattingProvider")),
        document_range_formatting_provider: bool_or_object(
            caps.get("documentRangeFormattingProvider"),
        ),
        rename_provider: bool_or_object(caps.get("renameProvider")),
        code_action_provider: bool_or_object(caps.get("codeActionProvider")),
        code_lens_provider: object_present(caps.get("codeLensProvider")),
        document_highlight_provider: bool_or_object(caps.get("documentHighlightProvider")),
        document_symbol_provider: bool_or_object(caps.get("documentSymbolProvider")),
        workspace_symbol_provider: bool_or_object(caps.get("workspaceSymbolProvider")),
        references_provider: bool_or_object(caps.get("referencesProvider")),
        implementation_provider: object_present(caps.get("implementationProvider")),
        type_definition_provider: object_present(caps.get("typeDefinitionProvider")),
        color_provider: object_present(caps.get("colorProvider")),
        folding_range_provider: bool_or_object(caps.get("foldingRangeProvider")),
        execute_command_provider: object_present(caps.get("executeCommandProvider")),
        semantic_tokens_provider: object_present(caps.get("semanticTokensProvider")),
        inlay_hint_provider: bool_or_object(caps.get("inlayHintProvider")),
        signature_help_provider: bool_or_object(caps.get("signatureHelpProvider")),
    }
}

/// Dispatch a JSON-RPC notification to the appropriate LspNotification variant.
pub fn handle_notification(
    notif: &JsonRpcNotification,
    tx: &tokio::sync::mpsc::UnboundedSender<LspNotification>,
) {
    match notif.method.as_str() {
        "textDocument/publishDiagnostics" => {
            if let Some(n) = crate::client::diagnostics::handle_publish_diagnostics(notif) {
                let _ = tx.send(n);
            }
        }
        "window/logMessage" => {
            if let (Some(typ), Some(msg)) = (
                notif
                    .params
                    .as_ref()
                    .and_then(|p| p.get("type"))
                    .and_then(|v| v.as_i64()),
                notif
                    .params
                    .as_ref()
                    .and_then(|p| p.get("message"))
                    .and_then(|v| v.as_str()),
            ) {
                let _ = tx.send(LspNotification::LogMessage {
                    typ: message_type_from_i64(typ),
                    message: msg.to_string(),
                });
            }
        }
        "window/showMessage" => {
            if let (Some(typ), Some(msg)) = (
                notif
                    .params
                    .as_ref()
                    .and_then(|p| p.get("type"))
                    .and_then(|v| v.as_i64()),
                notif
                    .params
                    .as_ref()
                    .and_then(|p| p.get("message"))
                    .and_then(|v| v.as_str()),
            ) {
                let _ = tx.send(LspNotification::ShowMessage {
                    typ: message_type_from_i64(typ),
                    message: msg.to_string(),
                });
            }
        }
        "$/progress" => {
            if let Some(params) = notif.params.as_ref()
                && let Some((token, value)) = crate::progress::parse_progress_notification(params)
            {
                let _ = tx.send(LspNotification::Progress {
                    token: token.to_string(),
                    value,
                });
            }
        }
        _ => {}
    }
}

fn message_type_from_i64(v: i64) -> MessageType {
    match v {
        1 => MessageType::Error,
        2 => MessageType::Warning,
        3 => MessageType::Info,
        _ => MessageType::Log,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ProgressValue;

    #[test]
    fn test_parse_content_length() {
        assert_eq!(parse_content_length("Content-Length: 42\r\n"), 42);
        assert_eq!(parse_content_length("Content-Length: 0"), 0);
        assert_eq!(parse_content_length(""), 0);
        assert_eq!(parse_content_length("garbage"), 0);
    }

    #[test]
    fn test_path_to_uri() {
        let uri = path_to_uri(Path::new("/tmp/test.rs"));
        assert!(uri.starts_with("file://"));
        assert!(uri.contains("test.rs"));
    }

    #[test]
    fn test_parse_capabilities_all_false() {
        let caps = parse_capabilities(&serde_json::json!({}));
        assert!(!caps.hover_provider);
        assert!(!caps.definition_provider);
    }

    #[test]
    fn test_parse_capabilities_some_true() {
        let caps = parse_capabilities(&serde_json::json!({
            "capabilities": {
                "hoverProvider": true,
                "definitionProvider": true,
                "completionProvider": {},
            }
        }));
        assert!(caps.hover_provider);
        assert!(caps.definition_provider);
        assert!(caps.completion_provider);
        assert!(!caps.rename_provider);
    }

    #[test]
    fn test_parse_capabilities_signature_help_object() {
        let caps = parse_capabilities(&serde_json::json!({
            "capabilities": { "signatureHelpProvider": { "triggerCharacters": ["("] } }
        }));
        assert!(caps.signature_help_provider);
    }

    #[test]
    fn test_handle_notification_diagnostics() {
        let (tx, mut rx) = tokio::sync::mpsc::unbounded_channel();
        let notif = JsonRpcNotification {
            method: "textDocument/publishDiagnostics".into(),
            params: Some(serde_json::json!({
                "uri": "file:///test.rs",
                "diagnostics": [
                    { "message": "error1", "range": { "start": {"line":0,"character":0}, "end": {"line":0,"character":1} } }
                ]
            })),
        };
        handle_notification(&notif, &tx);
        let received = rx.try_recv().expect("should receive notification");
        match received {
            LspNotification::Diagnostics { uri, diagnostics } => {
                assert_eq!(uri, "file:///test.rs");
                assert_eq!(diagnostics.len(), 1);
                assert_eq!(diagnostics[0].message, "error1");
            }
            other => panic!("unexpected notification: {:?}", other),
        }
    }

    #[test]
    fn test_handle_notification_log_message() {
        let (tx, mut rx) = tokio::sync::mpsc::unbounded_channel();
        let notif = JsonRpcNotification {
            method: "window/logMessage".into(),
            params: Some(serde_json::json!({ "type": 2, "message": "warning msg" })),
        };
        handle_notification(&notif, &tx);
        let received = rx.try_recv().expect("should receive");
        match received {
            LspNotification::LogMessage { typ, message } => {
                assert_eq!(typ, MessageType::Warning);
                assert_eq!(message, "warning msg");
            }
            other => panic!("unexpected: {:?}", other),
        }
    }

    #[test]
    fn test_handle_notification_unknown_ignored() {
        let (tx, _rx) = tokio::sync::mpsc::unbounded_channel();
        let notif = JsonRpcNotification {
            method: "unknown/method".into(),
            params: None,
        };
        handle_notification(&notif, &tx);
        // Should not panic and should not send anything
    }

    #[test]
    fn test_handle_notification_progress() {
        let (tx, mut rx) = tokio::sync::mpsc::unbounded_channel();
        let notif = JsonRpcNotification {
            method: "$/progress".into(),
            params: Some(serde_json::json!({
                "token": "build",
                "value": {
                    "kind": "begin",
                    "title": "Building",
                    "cancellable": true
                }
            })),
        };
        handle_notification(&notif, &tx);
        let received = rx.try_recv().expect("should receive progress");
        match received {
            LspNotification::Progress { token, value } => {
                assert_eq!(token, "build");
                assert!(
                    matches!(value, ProgressValue::Begin { title, cancellable: Some(true), .. } if title == "Building")
                );
            }
            other => panic!("unexpected: {:?}", other),
        }
    }

    #[test]
    fn test_parse_content_length_case_insensitive_key() {
        assert_eq!(parse_content_length("content-length: 7"), 0);
    }

    #[test]
    fn test_parse_content_length_extra_whitespace() {
        assert_eq!(parse_content_length("  Content-Length: 99  "), 99);
    }

    #[test]
    fn test_parse_content_length_overflow_returns_zero() {
        assert_eq!(
            parse_content_length("Content-Length: 99999999999999999999"),
            0
        );
    }

    #[test]
    fn test_path_to_uri_relative_path() {
        let uri = path_to_uri(Path::new("relative/path.rs"));
        assert!(uri.starts_with("file://"));
        assert!(uri.contains("relative/path.rs"));
    }

    #[test]
    fn test_path_to_uri_empty_path() {
        let uri = path_to_uri(Path::new(""));
        assert!(uri.starts_with("file://"));
    }

    #[test]
    fn test_parse_capabilities_null_values_are_false() {
        let caps = parse_capabilities(&serde_json::json!({
            "capabilities": {
                "hoverProvider": null,
                "definitionProvider": null,
                "completionProvider": null,
            }
        }));
        assert!(!caps.hover_provider);
        assert!(!caps.definition_provider);
        assert!(!caps.completion_provider);
    }

    #[test]
    fn test_parse_capabilities_all_true() {
        let json = serde_json::json!({
            "capabilities": {
                "hoverProvider": true,
                "definitionProvider": true,
                "completionProvider": true,
                "documentFormattingProvider": true,
                "documentRangeFormattingProvider": true,
                "renameProvider": true,
                "codeActionProvider": true,
                "codeLensProvider": true,
                "documentHighlightProvider": true,
                "documentSymbolProvider": true,
                "workspaceSymbolProvider": true,
                "referencesProvider": true,
                "implementationProvider": true,
                "typeDefinitionProvider": true,
                "colorProvider": true,
                "foldingRangeProvider": true,
                "executeCommandProvider": true,
                "semanticTokensProvider": true,
                "inlayHintProvider": true,
                "signatureHelpProvider": true,
            }
        });
        let caps = parse_capabilities(&json);
        assert!(caps.hover_provider);
        assert!(caps.definition_provider);
        assert!(caps.completion_provider);
        assert!(caps.document_formatting_provider);
        assert!(caps.document_range_formatting_provider);
        assert!(caps.rename_provider);
        assert!(caps.code_action_provider);
        assert!(caps.code_lens_provider);
        assert!(caps.document_highlight_provider);
        assert!(caps.document_symbol_provider);
        assert!(caps.workspace_symbol_provider);
        assert!(caps.references_provider);
        assert!(caps.implementation_provider);
        assert!(caps.type_definition_provider);
        assert!(caps.color_provider);
        assert!(caps.folding_range_provider);
        assert!(caps.execute_command_provider);
        assert!(caps.semantic_tokens_provider);
        assert!(caps.inlay_hint_provider);
        assert!(caps.signature_help_provider);
    }

    #[test]
    fn test_parse_capabilities_object_providers() {
        let caps = parse_capabilities(&serde_json::json!({
            "capabilities": {
                "renameProvider": { "prepareProvider": true },
                "codeActionProvider": { "codeActionKinds": ["quickfix"] },
                "foldingRangeProvider": { "lineFoldingOnly": true },
                "inlayHintProvider": true,
            }
        }));
        assert!(caps.rename_provider);
        assert!(caps.code_action_provider);
        assert!(caps.folding_range_provider);
        assert!(caps.inlay_hint_provider);
    }

    #[test]
    fn test_handle_notification_show_message() {
        let (tx, mut rx) = tokio::sync::mpsc::unbounded_channel();
        let notif = JsonRpcNotification {
            method: "window/showMessage".into(),
            params: Some(serde_json::json!({ "type": 1, "message": "error msg" })),
        };
        handle_notification(&notif, &tx);
        match rx.try_recv().unwrap() {
            LspNotification::ShowMessage { typ, message } => {
                assert_eq!(typ, MessageType::Error);
                assert_eq!(message, "error msg");
            }
            other => panic!("unexpected: {:?}", other),
        }
    }

    #[test]
    fn test_handle_notification_log_message_invalid_type_ignored() {
        let (tx, _rx) = tokio::sync::mpsc::unbounded_channel();
        let notif = JsonRpcNotification {
            method: "window/logMessage".into(),
            params: Some(serde_json::json!({ "type": "bad", "message": "x" })),
        };
        handle_notification(&notif, &tx);
    }

    #[test]
    fn test_handle_notification_progress_numeric_token() {
        let (tx, mut rx) = tokio::sync::mpsc::unbounded_channel();
        let notif = JsonRpcNotification {
            method: "$/progress".into(),
            params: Some(serde_json::json!({
                "token": 7,
                "value": { "kind": "end", "message": "done" }
            })),
        };
        handle_notification(&notif, &tx);
        match rx.try_recv().unwrap() {
            LspNotification::Progress { token, value } => {
                assert_eq!(token, "7");
                assert!(
                    matches!(value, ProgressValue::End { message: Some(ref m) } if m == "done")
                );
            }
            other => panic!("unexpected: {:?}", other),
        }
    }

    #[test]
    fn test_handle_notification_missing_params_is_ignored() {
        let (tx, _rx) = tokio::sync::mpsc::unbounded_channel();
        for method in [
            "textDocument/publishDiagnostics",
            "window/logMessage",
            "window/showMessage",
            "$/progress",
        ] {
            let notif = JsonRpcNotification {
                method: method.into(),
                params: None,
            };
            handle_notification(&notif, &tx);
        }
    }

    #[test]
    fn test_message_type_from_i64_boundaries() {
        assert_eq!(message_type_from_i64(0), MessageType::Log);
        assert_eq!(message_type_from_i64(1), MessageType::Error);
        assert_eq!(message_type_from_i64(2), MessageType::Warning);
        assert_eq!(message_type_from_i64(3), MessageType::Info);
        assert_eq!(message_type_from_i64(4), MessageType::Log);
        assert_eq!(message_type_from_i64(100), MessageType::Log);
        assert_eq!(message_type_from_i64(-1), MessageType::Log);
    }

    quickcheck::quickcheck! {
        fn parse_content_length_round_trip(n: usize) -> bool {
            let header = format!("Content-Length: {}\r\n", n);
            parse_content_length(&header) == n
        }
    }
}
