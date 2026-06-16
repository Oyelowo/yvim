//! General server and client capability types, plus initialization messages.

use serde::{Deserialize, Serialize};

use crate::workspace::WorkspaceFolder;

use super::text_document::{
    CodeLensOptions, CompletionOptions, SemanticTokensOptions, SignatureHelpOptions,
    TextDocumentClientCapabilities, TextDocumentSyncOptions,
};
use super::window::WindowClientCapabilities;
use super::workspace::WorkspaceClientCapabilities;

/// The capabilities the language server provides.
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct ServerCapabilities {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub text_document_sync: Option<TextDocumentSyncOptions>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub hover_provider: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub completion_provider: Option<CompletionOptions>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub signature_help_provider: Option<SignatureHelpOptions>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub definition_provider: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub declaration_provider: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub implementation_provider: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub references_provider: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub document_highlight_provider: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub document_symbol_provider: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub code_action_provider: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub code_lens_provider: Option<CodeLensOptions>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub document_formatting_provider: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub document_range_formatting_provider: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub rename_provider: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub folding_range_provider: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub execute_command_provider: Option<ExecuteCommandOptions>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub selection_range_provider: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub semantic_tokens_provider: Option<SemanticTokensOptions>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub inlay_hint_provider: Option<bool>,
}

/// Execute command options.
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct ExecuteCommandOptions {
    pub commands: Vec<String>,
}

/// The parameters sent in an initialize request.
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct InitializeParams {
    pub process_id: Option<u32>,
    pub capabilities: ClientCapabilities,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub workspace_folders: Option<Vec<WorkspaceFolder>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub root_uri: Option<String>,
}

/// The result returned from an initialize request.
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct InitializeResult {
    pub capabilities: ServerCapabilities,
}

/// Client capabilities.
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct ClientCapabilities {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub text_document: Option<TextDocumentClientCapabilities>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub workspace: Option<WorkspaceClientCapabilities>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub window: Option<WindowClientCapabilities>,
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::capabilities::text_document::{
        CompletionOptions, SaveOptions, SemanticTokensFullOptions, SemanticTokensLegend,
        SignatureHelpOptions, TextDocumentSyncClientCapabilities, TextDocumentSyncKind,
        TextDocumentSyncOptions,
    };
    use crate::capabilities::workspace::WorkspaceEditClientCapabilities;

    #[test]
    fn test_server_capabilities_full_roundtrip() {
        let caps = ServerCapabilities {
            text_document_sync: Some(TextDocumentSyncOptions {
                open_close: Some(true),
                change: Some(TextDocumentSyncKind::Incremental),
                will_save: Some(false),
                will_save_wait_until: Some(false),
                save: Some(SaveOptions {
                    include_text: Some(false),
                }),
            }),
            hover_provider: Some(true),
            completion_provider: Some(CompletionOptions {
                trigger_characters: Some(vec![".".to_string(), ":".to_string()]),
                resolve_provider: Some(false),
            }),
            signature_help_provider: Some(SignatureHelpOptions {
                trigger_characters: Some(vec!["(".to_string()]),
            }),
            definition_provider: Some(true),
            declaration_provider: None,
            implementation_provider: None,
            references_provider: Some(true),
            document_highlight_provider: None,
            document_symbol_provider: Some(true),
            code_action_provider: Some(true),
            code_lens_provider: None,
            document_formatting_provider: Some(true),
            document_range_formatting_provider: None,
            rename_provider: Some(true),
            folding_range_provider: None,
            execute_command_provider: Some(ExecuteCommandOptions {
                commands: vec!["editor.action.organizeImports".to_string()],
            }),
            selection_range_provider: None,
            semantic_tokens_provider: None,
            inlay_hint_provider: None,
        };
        let json = serde_json::to_string(&caps).unwrap();
        let de: ServerCapabilities = serde_json::from_str(&json).unwrap();
        assert_eq!(caps, de);
    }

    #[test]
    fn test_server_capabilities_empty() {
        let caps = ServerCapabilities {
            text_document_sync: None,
            hover_provider: None,
            completion_provider: None,
            signature_help_provider: None,
            definition_provider: None,
            declaration_provider: None,
            implementation_provider: None,
            references_provider: None,
            document_highlight_provider: None,
            document_symbol_provider: None,
            code_action_provider: None,
            code_lens_provider: None,
            document_formatting_provider: None,
            document_range_formatting_provider: None,
            rename_provider: None,
            folding_range_provider: None,
            execute_command_provider: None,
            selection_range_provider: None,
            semantic_tokens_provider: None,
            inlay_hint_provider: None,
        };
        let json = serde_json::to_string(&caps).unwrap();
        assert_eq!(json, "{}");
        let de: ServerCapabilities = serde_json::from_str(&json).unwrap();
        assert_eq!(caps, de);
    }

    #[test]
    fn test_initialize_params_roundtrip() {
        let params = InitializeParams {
            process_id: Some(1234),
            capabilities: ClientCapabilities {
                text_document: Some(
                    crate::capabilities::text_document::TextDocumentClientCapabilities {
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
                    },
                ),
                workspace: Some(WorkspaceClientCapabilities {
                    apply_edit: Some(false),
                    workspace_edit: Some(WorkspaceEditClientCapabilities {
                        document_changes: Some(false),
                    }),
                    did_change_configuration: None,
                    did_change_watched_files: None,
                    workspace_folders: Some(true),
                    configuration: None,
                }),
                window: Some(WindowClientCapabilities {
                    work_done_progress: Some(true),
                }),
            },
            workspace_folders: Some(vec![WorkspaceFolder {
                uri: "file:///tmp".to_string(),
                name: "tmp".to_string(),
            }]),
            root_uri: Some("file:///tmp".to_string()),
        };
        let json = serde_json::to_string(&params).unwrap();
        let de: InitializeParams = serde_json::from_str(&json).unwrap();
        assert_eq!(params, de);
    }

    #[test]
    fn test_initialize_params_minimal() {
        let params = InitializeParams {
            process_id: None,
            capabilities: ClientCapabilities {
                text_document: None,
                workspace: None,
                window: None,
            },
            workspace_folders: None,
            root_uri: None,
        };
        let json = serde_json::to_string(&params).unwrap();
        let de: InitializeParams = serde_json::from_str(&json).unwrap();
        assert_eq!(params, de);
    }

    #[test]
    fn test_initialize_result_roundtrip() {
        let result = InitializeResult {
            capabilities: ServerCapabilities {
                text_document_sync: None,
                hover_provider: Some(true),
                completion_provider: None,
                signature_help_provider: None,
                definition_provider: None,
                declaration_provider: None,
                implementation_provider: None,
                references_provider: None,
                document_highlight_provider: None,
                document_symbol_provider: None,
                code_action_provider: None,
                code_lens_provider: None,
                document_formatting_provider: None,
                document_range_formatting_provider: None,
                rename_provider: None,
                folding_range_provider: None,
                execute_command_provider: None,
                selection_range_provider: None,
                semantic_tokens_provider: None,
                inlay_hint_provider: None,
            },
        };
        let json = serde_json::to_string(&result).unwrap();
        let de: InitializeResult = serde_json::from_str(&json).unwrap();
        assert_eq!(result, de);
    }

    #[test]
    fn test_execute_command_options_roundtrip() {
        let opts = ExecuteCommandOptions {
            commands: vec!["cmd1".to_string(), "cmd2".to_string()],
        };
        let json = serde_json::to_string(&opts).unwrap();
        let de: ExecuteCommandOptions = serde_json::from_str(&json).unwrap();
        assert_eq!(opts, de);
    }

    #[test]
    fn test_client_capabilities_roundtrip() {
        let caps = ClientCapabilities {
            text_document: None,
            workspace: None,
            window: None,
        };
        let json = serde_json::to_string(&caps).unwrap();
        let de: ClientCapabilities = serde_json::from_str(&json).unwrap();
        assert_eq!(caps, de);
    }

    #[test]
    fn test_execute_command_options_empty() {
        let opts = ExecuteCommandOptions { commands: vec![] };
        let json = serde_json::to_string(&opts).unwrap();
        let de: ExecuteCommandOptions = serde_json::from_str(&json).unwrap();
        assert_eq!(opts, de);
    }

    #[test]
    fn test_server_capabilities_semantic_tokens_and_inlay_hint() {
        let caps = ServerCapabilities {
            text_document_sync: None,
            hover_provider: None,
            completion_provider: None,
            signature_help_provider: None,
            definition_provider: None,
            declaration_provider: None,
            implementation_provider: None,
            references_provider: None,
            document_highlight_provider: None,
            document_symbol_provider: None,
            code_action_provider: None,
            code_lens_provider: None,
            document_formatting_provider: None,
            document_range_formatting_provider: None,
            rename_provider: None,
            folding_range_provider: None,
            execute_command_provider: None,
            selection_range_provider: None,
            semantic_tokens_provider: Some(SemanticTokensOptions {
                legend: SemanticTokensLegend {
                    token_types: vec!["function".to_string()],
                    token_modifiers: vec![],
                },
                range: Some(true),
                full: Some(SemanticTokensFullOptions { delta: Some(false) }),
            }),
            inlay_hint_provider: Some(true),
        };
        let json = serde_json::to_string(&caps).unwrap();
        let de: ServerCapabilities = serde_json::from_str(&json).unwrap();
        assert_eq!(caps, de);
    }

    #[test]
    fn test_initialize_result_with_all_capabilities_none() {
        let result = InitializeResult {
            capabilities: ServerCapabilities {
                text_document_sync: None,
                hover_provider: None,
                completion_provider: None,
                signature_help_provider: None,
                definition_provider: None,
                declaration_provider: None,
                implementation_provider: None,
                references_provider: None,
                document_highlight_provider: None,
                document_symbol_provider: None,
                code_action_provider: None,
                code_lens_provider: None,
                document_formatting_provider: None,
                document_range_formatting_provider: None,
                rename_provider: None,
                folding_range_provider: None,
                execute_command_provider: None,
                selection_range_provider: None,
                semantic_tokens_provider: None,
                inlay_hint_provider: None,
            },
        };
        let json = serde_json::to_string(&result).unwrap();
        assert_eq!(json, r#"{"capabilities":{}}"#);
        let de: InitializeResult = serde_json::from_str(&json).unwrap();
        assert_eq!(result, de);
    }
}
