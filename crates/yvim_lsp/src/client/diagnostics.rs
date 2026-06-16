//! Diagnostic notification handling.

use yvim_lsp_types::JsonRpcNotification;

use crate::{Diagnostic, LspNotification};

/// Parse a `textDocument/publishDiagnostics` notification.
pub(crate) fn handle_publish_diagnostics(notif: &JsonRpcNotification) -> Option<LspNotification> {
    let params = notif.params.as_ref()?;
    let uri = params.get("uri")?.as_str()?;
    let diagnostics = params.get("diagnostics")?.as_array()?;
    let diags: Vec<Diagnostic> = diagnostics
        .iter()
        .filter_map(|d| serde_json::from_value(d.clone()).ok())
        .collect();
    Some(LspNotification::Diagnostics {
        uri: uri.to_string(),
        diagnostics: diags,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_handle_publish_diagnostics() {
        let notif = JsonRpcNotification {
            method: "textDocument/publishDiagnostics".into(),
            params: Some(serde_json::json!({
                "uri": "file:///test.rs",
                "diagnostics": [
                    {
                        "message": "error1",
                        "range": {
                            "start": { "line": 0, "character": 0 },
                            "end": { "line": 0, "character": 1 },
                        }
                    }
                ]
            })),
        };
        let n = handle_publish_diagnostics(&notif).expect("diagnostics notification");
        match n {
            LspNotification::Diagnostics { uri, diagnostics } => {
                assert_eq!(uri, "file:///test.rs");
                assert_eq!(diagnostics.len(), 1);
                assert_eq!(diagnostics[0].message, "error1");
            }
            other => panic!("unexpected: {:?}", other),
        }
    }

    #[test]
    fn test_handle_publish_diagnostics_missing_uri() {
        let notif = JsonRpcNotification {
            method: "textDocument/publishDiagnostics".into(),
            params: Some(serde_json::json!({ "diagnostics": [] })),
        };
        assert!(handle_publish_diagnostics(&notif).is_none());
    }

    #[test]
    fn test_handle_publish_diagnostics_empty() {
        let notif = JsonRpcNotification {
            method: "textDocument/publishDiagnostics".into(),
            params: Some(serde_json::json!({
                "uri": "file:///test.rs",
                "diagnostics": []
            })),
        };
        let n = handle_publish_diagnostics(&notif).unwrap();
        match n {
            LspNotification::Diagnostics { uri, diagnostics } => {
                assert_eq!(uri, "file:///test.rs");
                assert!(diagnostics.is_empty());
            }
            other => panic!("unexpected: {:?}", other),
        }
    }

    #[test]
    fn test_handle_publish_diagnostics_skips_invalid() {
        let notif = JsonRpcNotification {
            method: "textDocument/publishDiagnostics".into(),
            params: Some(serde_json::json!({
                "uri": "file:///test.rs",
                "diagnostics": [
                    { "message": "ok", "range": { "start": {"line":0,"character":0}, "end": {"line":0,"character":1} } },
                    { "message": 123 },
                    { "range": "bad" }
                ]
            })),
        };
        let n = handle_publish_diagnostics(&notif).unwrap();
        match n {
            LspNotification::Diagnostics { diagnostics, .. } => {
                assert_eq!(diagnostics.len(), 1);
                assert_eq!(diagnostics[0].message, "ok");
            }
            other => panic!("unexpected: {:?}", other),
        }
    }

    #[test]
    fn test_handle_publish_diagnostics_missing_params() {
        let notif = JsonRpcNotification {
            method: "textDocument/publishDiagnostics".into(),
            params: None,
        };
        assert!(handle_publish_diagnostics(&notif).is_none());
    }

    #[test]
    fn test_handle_publish_diagnostics_non_array_diagnostics() {
        let notif = JsonRpcNotification {
            method: "textDocument/publishDiagnostics".into(),
            params: Some(serde_json::json!({
                "uri": "file:///test.rs",
                "diagnostics": "not an array"
            })),
        };
        assert!(handle_publish_diagnostics(&notif).is_none());
    }
}
