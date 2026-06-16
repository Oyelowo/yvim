//! LSP notification and data types.

/// Notifications emitted by the LSP server.
#[derive(Debug, Clone)]
pub enum LspNotification {
    /// Diagnostic update for a document.
    Diagnostics {
        uri: String,
        diagnostics: Vec<Diagnostic>,
    },
    /// Server log message.
    LogMessage { typ: MessageType, message: String },
    /// Server show message.
    ShowMessage { typ: MessageType, message: String },
    /// Work done progress.
    Progress { token: String, value: ProgressValue },
}

/// Progress report value.
#[derive(Debug, Clone)]
pub enum ProgressValue {
    Begin {
        title: String,
        message: Option<String>,
        cancellable: Option<bool>,
    },
    Report {
        message: Option<String>,
        percentage: Option<u32>,
        cancellable: Option<bool>,
    },
    End {
        message: Option<String>,
    },
}

/// LSP diagnostic.
#[derive(Debug, Clone, serde::Deserialize)]
pub struct Diagnostic {
    pub range: yvim_lsp_types::Range,
    pub severity: Option<i32>,
    pub code: Option<serde_json::Value>,
    pub source: Option<String>,
    pub message: String,
}

/// LSP message type (severity).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MessageType {
    Error = 1,
    Warning = 2,
    Info = 3,
    Log = 4,
}

/// Server capability flags parsed from initialize response.
#[derive(Debug, Clone)]
pub struct ServerCapabilities {
    pub hover_provider: bool,
    pub definition_provider: bool,
    pub completion_provider: bool,
    pub document_formatting_provider: bool,
    pub document_range_formatting_provider: bool,
    pub rename_provider: bool,
    pub code_action_provider: bool,
    pub code_lens_provider: bool,
    pub document_highlight_provider: bool,
    pub document_symbol_provider: bool,
    pub workspace_symbol_provider: bool,
    pub references_provider: bool,
    pub implementation_provider: bool,
    pub type_definition_provider: bool,
    pub color_provider: bool,
    pub folding_range_provider: bool,
    pub execute_command_provider: bool,
    pub semantic_tokens_provider: bool,
    pub inlay_hint_provider: bool,
    pub signature_help_provider: bool,
}

/// A single text-document content change event.
#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct TextDocumentContentChangeEvent {
    pub range: Option<yvim_lsp_types::Range>,
    pub text: String,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_lsp_notification_all_variants_clone() {
        let diag = Diagnostic {
            range: yvim_lsp_types::Range {
                start: yvim_lsp_types::Position {
                    line: 0,
                    character: 0,
                },
                end: yvim_lsp_types::Position {
                    line: 0,
                    character: 1,
                },
            },
            severity: Some(1),
            code: None,
            source: Some("rustc".into()),
            message: "msg".into(),
        };
        let notifications = vec![
            LspNotification::Diagnostics {
                uri: "file:///a.rs".into(),
                diagnostics: vec![diag],
            },
            LspNotification::LogMessage {
                typ: MessageType::Error,
                message: "err".into(),
            },
            LspNotification::ShowMessage {
                typ: MessageType::Warning,
                message: "warn".into(),
            },
            LspNotification::Progress {
                token: "t".into(),
                value: ProgressValue::End { message: None },
            },
        ];
        for n in notifications {
            let _ = n.clone();
        }
    }

    #[test]
    fn test_progress_value_all_variants_clone() {
        let values = vec![
            ProgressValue::Begin {
                title: "t".into(),
                message: Some("m".into()),
                cancellable: Some(true),
            },
            ProgressValue::Report {
                message: Some("m".into()),
                percentage: Some(50),
                cancellable: Some(false),
            },
            ProgressValue::End { message: None },
        ];
        for v in values {
            let _ = v.clone();
        }
    }

    #[test]
    fn test_diagnostic_with_all_optional_fields() {
        let json = serde_json::json!({
            "range": {
                "start": { "line": 2, "character": 3 },
                "end": { "line": 2, "character": 5 }
            },
            "severity": 2,
            "code": "E0001",
            "source": "rustc",
            "message": "type mismatch"
        });
        let d: Diagnostic = serde_json::from_value(json).unwrap();
        assert_eq!(d.severity, Some(2));
        assert_eq!(d.code, Some(serde_json::json!("E0001")));
        assert_eq!(d.source.as_deref(), Some("rustc"));
        assert_eq!(d.message, "type mismatch");
    }

    #[test]
    fn test_diagnostic_minimal() {
        let json = serde_json::json!({
            "range": {
                "start": { "line": 0, "character": 0 },
                "end": { "line": 0, "character": 1 }
            },
            "message": "x"
        });
        let d: Diagnostic = serde_json::from_value(json).unwrap();
        assert_eq!(d.severity, None);
        assert_eq!(d.code, None);
        assert_eq!(d.source, None);
    }

    #[test]
    fn test_message_type_discriminant_values() {
        assert_eq!(MessageType::Error as i32, 1);
        assert_eq!(MessageType::Warning as i32, 2);
        assert_eq!(MessageType::Info as i32, 3);
        assert_eq!(MessageType::Log as i32, 4);
        assert_ne!(MessageType::Error, MessageType::Warning);
    }

    #[test]
    fn test_text_document_content_change_event_full_document() {
        let event = TextDocumentContentChangeEvent {
            range: None,
            text: "whole document".to_string(),
        };
        let json = serde_json::to_string(&event).unwrap();
        assert!(json.contains("whole document"));
        let back: TextDocumentContentChangeEvent = serde_json::from_str(&json).unwrap();
        assert!(back.range.is_none());
        assert_eq!(back.text, "whole document");
    }

    #[test]
    fn test_server_capabilities_all_fields_can_be_toggled() {
        let caps = ServerCapabilities {
            hover_provider: true,
            definition_provider: true,
            completion_provider: true,
            document_formatting_provider: true,
            document_range_formatting_provider: true,
            rename_provider: true,
            code_action_provider: true,
            code_lens_provider: true,
            document_highlight_provider: true,
            document_symbol_provider: true,
            workspace_symbol_provider: true,
            references_provider: true,
            implementation_provider: true,
            type_definition_provider: true,
            color_provider: true,
            folding_range_provider: true,
            execute_command_provider: true,
            semantic_tokens_provider: true,
            inlay_hint_provider: true,
            signature_help_provider: true,
        };
        assert!(caps.hover_provider);
        assert!(caps.signature_help_provider);
    }
}
