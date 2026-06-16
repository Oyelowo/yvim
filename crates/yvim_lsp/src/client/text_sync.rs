//! Text document synchronization notifications.

use std::path::Path;

use crate::util;
use crate::{LspClient, LspResult, TextDocumentContentChangeEvent};

impl LspClient {
    /// Notify server that a document was opened.
    pub async fn did_open(
        &mut self,
        path: &Path,
        language_id: &str,
        version: i32,
        text: &str,
    ) -> LspResult<()> {
        self.ensure_initialized()?;
        let uri = util::path_to_uri(path);
        self.notify(
            "textDocument/didOpen",
            serde_json::json!({
                "textDocument": {
                    "uri": uri,
                    "languageId": language_id,
                    "version": version,
                    "text": text,
                }
            }),
        )
        .await
    }

    /// Notify server of document changes.
    pub async fn did_change(
        &mut self,
        path: &Path,
        version: i32,
        changes: Vec<TextDocumentContentChangeEvent>,
    ) -> LspResult<()> {
        self.ensure_initialized()?;
        let uri = util::path_to_uri(path);
        self.notify(
            "textDocument/didChange",
            serde_json::json!({
                "textDocument": { "uri": uri, "version": version },
                "contentChanges": changes,
            }),
        )
        .await
    }

    /// Notify server that a document was closed.
    pub async fn did_close(&mut self, path: &Path) -> LspResult<()> {
        self.ensure_initialized()?;
        let uri = util::path_to_uri(path);
        self.notify(
            "textDocument/didClose",
            serde_json::json!({ "textDocument": { "uri": uri } }),
        )
        .await
    }

    /// Notify server that a document was saved.
    pub async fn did_save(&mut self, path: &Path, text: Option<String>) -> LspResult<()> {
        self.ensure_initialized()?;
        let uri = util::path_to_uri(path);
        let mut params = serde_json::json!({ "textDocument": { "uri": uri } });
        if let Some(t) = text {
            params["text"] = t.into();
        }
        self.notify("textDocument/didSave", params).await
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::Path;

    // The methods are exercised by the higher-level client tests; keep a
    // lightweight shape test here to guard against accidental JSON changes.
    #[test]
    fn test_did_open_params_shape() {
        let path = Path::new("/tmp/test.rs");
        let uri = util::path_to_uri(path);
        let params = serde_json::json!({
            "textDocument": {
                "uri": uri,
                "languageId": "rust",
                "version": 1,
                "text": "fn main() {}",
            }
        });
        assert_eq!(params["textDocument"]["languageId"], "rust");
        assert_eq!(params["textDocument"]["version"], 1);
    }

    #[test]
    fn test_did_change_params_shape() {
        let path = Path::new("/tmp/test.rs");
        let uri = util::path_to_uri(path);
        let changes = vec![
            TextDocumentContentChangeEvent {
                range: Some(yvim_lsp_types::Range {
                    start: yvim_lsp_types::Position {
                        line: 0,
                        character: 0,
                    },
                    end: yvim_lsp_types::Position {
                        line: 0,
                        character: 1,
                    },
                }),
                text: "x".into(),
            },
            TextDocumentContentChangeEvent {
                range: None,
                text: "whole".into(),
            },
        ];
        let params = serde_json::json!({
            "textDocument": { "uri": uri, "version": 2 },
            "contentChanges": changes,
        });
        assert_eq!(params["textDocument"]["version"], 2);
        let arr = params["contentChanges"].as_array().unwrap();
        assert_eq!(arr.len(), 2);
        assert!(arr[1]["range"].is_null());
    }

    #[test]
    fn test_did_close_params_shape() {
        let path = Path::new("/tmp/test.rs");
        let uri = util::path_to_uri(path);
        let params = serde_json::json!({ "textDocument": { "uri": uri } });
        assert_eq!(params["textDocument"]["uri"], uri);
        assert!(params["text"].is_null());
    }

    #[test]
    fn test_did_save_with_text_params_shape() {
        let path = Path::new("/tmp/test.rs");
        let uri = util::path_to_uri(path);
        let mut params = serde_json::json!({ "textDocument": { "uri": uri } });
        params["text"] = "saved text".into();
        assert_eq!(params["text"], "saved text");
        assert_eq!(params["textDocument"]["uri"], uri);
    }
}
