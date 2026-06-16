//! Text document capability types.

use serde::{Deserialize, Serialize};

/// Options for text document sync.
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct TextDocumentSyncOptions {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub open_close: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub change: Option<TextDocumentSyncKind>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub will_save: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub will_save_wait_until: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub save: Option<SaveOptions>,
}

/// Defines how the host (editor) should sync document changes to the language server.
#[derive(Clone, Copy, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub enum TextDocumentSyncKind {
    None = 0,
    Full = 1,
    Incremental = 2,
}

/// Save options.
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct SaveOptions {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub include_text: Option<bool>,
}

/// Completion options.
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct CompletionOptions {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub trigger_characters: Option<Vec<String>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub resolve_provider: Option<bool>,
}

/// Signature help options.
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct SignatureHelpOptions {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub trigger_characters: Option<Vec<String>>,
}

/// Code lens options.
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct CodeLensOptions {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub resolve_provider: Option<bool>,
}

/// Semantic tokens options.
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct SemanticTokensOptions {
    pub legend: SemanticTokensLegend,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub range: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub full: Option<SemanticTokensFullOptions>,
}

/// Semantic tokens legend.
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct SemanticTokensLegend {
    pub token_types: Vec<String>,
    pub token_modifiers: Vec<String>,
}

/// Semantic tokens full options.
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct SemanticTokensFullOptions {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub delta: Option<bool>,
}

/// Text document specific client capabilities.
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct TextDocumentClientCapabilities {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub synchronization: Option<TextDocumentSyncClientCapabilities>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub completion: Option<CompletionClientCapabilities>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub hover: Option<HoverClientCapabilities>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub signature_help: Option<SignatureHelpClientCapabilities>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub definition: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub document_symbol: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub code_action: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub code_lens: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub document_highlight: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub document_formatting: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub rename: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub folding_range: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub semantic_tokens: Option<SemanticTokensClientCapabilities>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub inlay_hint: Option<bool>,
}

/// Text document sync client capabilities.
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct TextDocumentSyncClientCapabilities {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub dynamic_registration: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub will_save: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub will_save_wait_until: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub did_save: Option<bool>,
}

/// Completion client capabilities.
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct CompletionClientCapabilities {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub dynamic_registration: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub completion_item: Option<CompletionItemClientCapabilities>,
}

/// Completion item client capabilities.
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct CompletionItemClientCapabilities {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub snippet_support: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub commit_characters_support: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub documentation_format: Option<Vec<String>>,
}

/// Hover client capabilities.
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct HoverClientCapabilities {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub dynamic_registration: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub content_format: Option<Vec<String>>,
}

/// Signature help client capabilities.
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct SignatureHelpClientCapabilities {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub dynamic_registration: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub signature_information: Option<SignatureInformationClientCapabilities>,
}

/// Signature information client capabilities.
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct SignatureInformationClientCapabilities {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub documentation_format: Option<Vec<String>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub active_parameter_support: Option<bool>,
}

/// Semantic tokens client capabilities.
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct SemanticTokensClientCapabilities {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub dynamic_registration: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub requests: Option<SemanticTokensRequests>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub token_types: Option<Vec<String>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub token_modifiers: Option<Vec<String>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub formats: Option<Vec<String>>,
}

/// Semantic tokens requests.
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct SemanticTokensRequests {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub range: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub full: Option<SemanticTokensFullRequest>,
}

/// Semantic tokens full request.
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct SemanticTokensFullRequest {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub delta: Option<bool>,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_text_document_sync_kind_values() {
        assert_eq!(TextDocumentSyncKind::None as i32, 0);
        assert_eq!(TextDocumentSyncKind::Full as i32, 1);
        assert_eq!(TextDocumentSyncKind::Incremental as i32, 2);
    }

    #[test]
    fn test_text_document_sync_kind_roundtrip() {
        for kind in [
            TextDocumentSyncKind::None,
            TextDocumentSyncKind::Full,
            TextDocumentSyncKind::Incremental,
        ] {
            let json = serde_json::to_string(&kind).unwrap();
            let de: TextDocumentSyncKind = serde_json::from_str(&json).unwrap();
            assert_eq!(kind, de);
        }
    }

    #[test]
    fn test_completion_options_roundtrip() {
        let opts = CompletionOptions {
            trigger_characters: Some(vec![".".to_string()]),
            resolve_provider: Some(true),
        };
        let json = serde_json::to_string(&opts).unwrap();
        let de: CompletionOptions = serde_json::from_str(&json).unwrap();
        assert_eq!(opts, de);
    }

    #[test]
    fn test_signature_help_options_roundtrip() {
        let opts = SignatureHelpOptions {
            trigger_characters: Some(vec!["(".to_string(), ",".to_string()]),
        };
        let json = serde_json::to_string(&opts).unwrap();
        let de: SignatureHelpOptions = serde_json::from_str(&json).unwrap();
        assert_eq!(opts, de);
    }

    #[test]
    fn test_code_lens_options_roundtrip() {
        let opts = CodeLensOptions {
            resolve_provider: Some(false),
        };
        let json = serde_json::to_string(&opts).unwrap();
        let de: CodeLensOptions = serde_json::from_str(&json).unwrap();
        assert_eq!(opts, de);
    }

    #[test]
    fn test_semantic_tokens_options_roundtrip() {
        let opts = SemanticTokensOptions {
            legend: SemanticTokensLegend {
                token_types: vec!["namespace".to_string(), "type".to_string()],
                token_modifiers: vec!["declaration".to_string()],
            },
            range: Some(true),
            full: Some(SemanticTokensFullOptions { delta: Some(true) }),
        };
        let json = serde_json::to_string(&opts).unwrap();
        let de: SemanticTokensOptions = serde_json::from_str(&json).unwrap();
        assert_eq!(opts, de);
    }

    #[test]
    fn test_semantic_tokens_legend_roundtrip() {
        let legend = SemanticTokensLegend {
            token_types: vec!["function".to_string()],
            token_modifiers: vec![],
        };
        let json = serde_json::to_string(&legend).unwrap();
        let de: SemanticTokensLegend = serde_json::from_str(&json).unwrap();
        assert_eq!(legend, de);
    }

    #[test]
    fn test_semantic_tokens_client_capabilities_roundtrip() {
        let caps = SemanticTokensClientCapabilities {
            dynamic_registration: Some(true),
            requests: Some(SemanticTokensRequests {
                range: Some(true),
                full: Some(SemanticTokensFullRequest { delta: Some(false) }),
            }),
            token_types: Some(vec!["type".to_string()]),
            token_modifiers: Some(vec!["async".to_string()]),
            formats: Some(vec!["relative".to_string()]),
        };
        let json = serde_json::to_string(&caps).unwrap();
        let de: SemanticTokensClientCapabilities = serde_json::from_str(&json).unwrap();
        assert_eq!(caps, de);
    }

    #[test]
    fn test_text_document_client_capabilities_roundtrip() {
        let caps = TextDocumentClientCapabilities {
            synchronization: Some(TextDocumentSyncClientCapabilities {
                dynamic_registration: Some(false),
                will_save: Some(true),
                will_save_wait_until: Some(false),
                did_save: Some(true),
            }),
            completion: None,
            hover: None,
            signature_help: None,
            definition: None,
            document_symbol: None,
            code_action: None,
            code_lens: None,
            document_highlight: None,
            document_formatting: None,
            rename: None,
            folding_range: None,
            semantic_tokens: None,
            inlay_hint: None,
        };
        let json = serde_json::to_string(&caps).unwrap();
        let de: TextDocumentClientCapabilities = serde_json::from_str(&json).unwrap();
        assert_eq!(caps, de);
    }

    #[test]
    fn test_save_options_roundtrip() {
        let opts = SaveOptions {
            include_text: Some(true),
        };
        let json = serde_json::to_string(&opts).unwrap();
        assert!(json.contains("includeText"));
        let de: SaveOptions = serde_json::from_str(&json).unwrap();
        assert_eq!(opts, de);
    }

    #[test]
    fn test_save_options_empty() {
        let opts = SaveOptions { include_text: None };
        let json = serde_json::to_string(&opts).unwrap();
        assert_eq!(json, "{}");
        let de: SaveOptions = serde_json::from_str(&json).unwrap();
        assert_eq!(opts, de);
    }

    #[test]
    fn test_text_document_sync_options_empty() {
        let opts = TextDocumentSyncOptions {
            open_close: None,
            change: None,
            will_save: None,
            will_save_wait_until: None,
            save: None,
        };
        let json = serde_json::to_string(&opts).unwrap();
        assert_eq!(json, "{}");
        let de: TextDocumentSyncOptions = serde_json::from_str(&json).unwrap();
        assert_eq!(opts, de);
    }

    #[test]
    fn test_text_document_sync_options_full() {
        let opts = TextDocumentSyncOptions {
            open_close: Some(true),
            change: Some(TextDocumentSyncKind::Full),
            will_save: Some(false),
            will_save_wait_until: Some(false),
            save: Some(SaveOptions { include_text: None }),
        };
        let json = serde_json::to_string(&opts).unwrap();
        let de: TextDocumentSyncOptions = serde_json::from_str(&json).unwrap();
        assert_eq!(opts, de);
    }

    #[test]
    fn test_text_document_sync_client_capabilities_roundtrip() {
        let caps = TextDocumentSyncClientCapabilities {
            dynamic_registration: Some(true),
            will_save: Some(false),
            will_save_wait_until: Some(false),
            did_save: Some(true),
        };
        let json = serde_json::to_string(&caps).unwrap();
        let de: TextDocumentSyncClientCapabilities = serde_json::from_str(&json).unwrap();
        assert_eq!(caps, de);
    }

    #[test]
    fn test_completion_client_capabilities_roundtrip() {
        let caps = CompletionClientCapabilities {
            dynamic_registration: Some(false),
            completion_item: Some(CompletionItemClientCapabilities {
                snippet_support: Some(true),
                commit_characters_support: Some(false),
                documentation_format: Some(vec!["plaintext".to_string()]),
            }),
        };
        let json = serde_json::to_string(&caps).unwrap();
        let de: CompletionClientCapabilities = serde_json::from_str(&json).unwrap();
        assert_eq!(caps, de);
    }

    #[test]
    fn test_hover_client_capabilities_roundtrip() {
        let caps = HoverClientCapabilities {
            dynamic_registration: Some(true),
            content_format: Some(vec!["markdown".to_string(), "plaintext".to_string()]),
        };
        let json = serde_json::to_string(&caps).unwrap();
        let de: HoverClientCapabilities = serde_json::from_str(&json).unwrap();
        assert_eq!(caps, de);
    }

    #[test]
    fn test_signature_help_client_capabilities_roundtrip() {
        let caps = SignatureHelpClientCapabilities {
            dynamic_registration: Some(false),
            signature_information: Some(SignatureInformationClientCapabilities {
                documentation_format: Some(vec!["markdown".to_string()]),
                active_parameter_support: Some(true),
            }),
        };
        let json = serde_json::to_string(&caps).unwrap();
        let de: SignatureHelpClientCapabilities = serde_json::from_str(&json).unwrap();
        assert_eq!(caps, de);
    }

    #[test]
    fn test_semantic_tokens_requests_roundtrip() {
        let reqs = SemanticTokensRequests {
            range: Some(true),
            full: Some(SemanticTokensFullRequest { delta: Some(false) }),
        };
        let json = serde_json::to_string(&reqs).unwrap();
        let de: SemanticTokensRequests = serde_json::from_str(&json).unwrap();
        assert_eq!(reqs, de);
    }

    #[test]
    fn test_semantic_tokens_full_request_roundtrip() {
        let req = SemanticTokensFullRequest { delta: Some(true) };
        let json = serde_json::to_string(&req).unwrap();
        let de: SemanticTokensFullRequest = serde_json::from_str(&json).unwrap();
        assert_eq!(req, de);
    }

    #[test]
    fn test_semantic_tokens_client_capabilities_minimal() {
        let caps = SemanticTokensClientCapabilities {
            dynamic_registration: None,
            requests: None,
            token_types: None,
            token_modifiers: None,
            formats: None,
        };
        let json = serde_json::to_string(&caps).unwrap();
        assert_eq!(json, "{}");
        let de: SemanticTokensClientCapabilities = serde_json::from_str(&json).unwrap();
        assert_eq!(caps, de);
    }
}
