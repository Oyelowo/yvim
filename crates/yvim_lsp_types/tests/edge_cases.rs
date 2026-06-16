//! Edge-case and error-path tests for `yvim_lsp_types`.
//!
//! These tests exercise invalid JSON, missing required fields, out-of-range
//! enum discriminants, and known serialization ambiguities in the current
//! implementation.

use serde::de::DeserializeOwned;
use yvim_lsp_types::*;

fn assert_deser_fails<T: DeserializeOwned>(json: &str) {
    let result = serde_json::from_str::<T>(json);
    assert!(
        result.is_err(),
        "expected deserialization to fail for {} from {}",
        std::any::type_name::<T>(),
        json
    );
}

#[test]
fn position_missing_field_fails() {
    assert_deser_fails::<Position>(r#"{"line":0}"#);
    assert_deser_fails::<Position>(r#"{"character":0}"#);
}

#[test]
fn range_missing_field_fails() {
    assert_deser_fails::<Range>(r#"{"start":{"line":0,"character":0}}"#);
    assert_deser_fails::<Range>(r#"{"end":{"line":0,"character":0}}"#);
}

#[test]
fn location_missing_field_fails() {
    assert_deser_fails::<Location>(
        r#"{"range":{"start":{"line":0,"character":0},"end":{"line":1,"character":0}}}"#,
    );
    assert_deser_fails::<Location>(r#"{"uri":"file:///x"}"#);
}

#[test]
fn text_document_identifier_missing_uri_fails() {
    assert_deser_fails::<TextDocumentIdentifier>("{}");
}

#[test]
fn versioned_text_document_identifier_missing_field_fails() {
    assert_deser_fails::<VersionedTextDocumentIdentifier>(r#"{"uri":"file:///x"}"#);
    assert_deser_fails::<VersionedTextDocumentIdentifier>(r#"{"version":1}"#);
}

#[test]
fn text_document_item_missing_field_fails() {
    assert_deser_fails::<TextDocumentItem>(r#"{"uri":"x","languageId":"rust","version":1}"#);
}

#[test]
fn text_edit_missing_field_fails() {
    assert_deser_fails::<TextEdit>(r#"{"newText":"x"}"#);
    assert_deser_fails::<TextEdit>(
        r#"{"range":{"start":{"line":0,"character":0},"end":{"line":1,"character":0}}}"#,
    );
}

#[test]
fn diagnostic_missing_message_fails() {
    assert_deser_fails::<Diagnostic>(
        r#"{"range":{"start":{"line":0,"character":0},"end":{"line":1,"character":0}}}"#,
    );
}

#[test]
fn workspace_folder_missing_field_fails() {
    assert_deser_fails::<WorkspaceFolder>(r#"{"uri":"file:///x"}"#);
    assert_deser_fails::<WorkspaceFolder>(r#"{"name":"x"}"#);
}

#[test]
fn text_document_sync_kind_invalid_fails() {
    assert_deser_fails::<TextDocumentSyncKind>("0");
    assert_deser_fails::<TextDocumentSyncKind>("3");
    assert_deser_fails::<TextDocumentSyncKind>("-1");
}

#[test]
fn completion_item_kind_invalid_fails() {
    assert_deser_fails::<CompletionItemKind>("0");
    assert_deser_fails::<CompletionItemKind>("26");
}

#[test]
fn diagnostic_severity_invalid_fails() {
    assert_deser_fails::<DiagnosticSeverity>("0");
    assert_deser_fails::<DiagnosticSeverity>("5");
}

#[test]
fn symbol_kind_invalid_fails() {
    assert_deser_fails::<SymbolKind>("0");
    assert_deser_fails::<SymbolKind>("27");
}

#[test]
fn request_id_invalid_types_fails() {
    assert_deser_fails::<RequestId>("null");
    assert_deser_fails::<RequestId>("1.5");
    assert_deser_fails::<RequestId>("{}");
    assert_deser_fails::<RequestId>("[]");
}

#[test]
fn json_rpc_message_missing_jsonrpc_fails() {
    assert_deser_fails::<JsonRpcMessage>(r#"{"id":1,"method":"x"}"#);
}

#[test]
fn json_rpc_message_payload_needs_id_or_method_fails() {
    assert_deser_fails::<JsonRpcMessage>(r#"{"jsonrpc":"2.0"}"#);
}

#[test]
fn json_rpc_request_requires_id() {
    assert_deser_fails::<JsonRpcRequest>(r#"{"method":"x"}"#);
}

#[test]
fn json_rpc_response_requires_id() {
    assert_deser_fails::<JsonRpcResponse>(r#"{"result":null}"#);
}

#[test]
fn json_rpc_notification_requires_method() {
    assert_deser_fails::<JsonRpcNotification>("{}");
}

#[test]
fn json_rpc_message_notification_without_id() {
    let msg: JsonRpcMessage =
        serde_json::from_str(r#"{"jsonrpc":"2.0","method":"initialized"}"#).unwrap();
    assert!(matches!(
        msg.payload,
        JsonRpcPayload::Notification(JsonRpcNotification { method, params: None })
        if method == "initialized"
    ));
}

#[test]
fn json_rpc_response_both_result_and_error_roundtrips() {
    let resp = JsonRpcResponse {
        id: RequestId::Number(1),
        result: Some(serde_json::json!("ok")),
        error: Some(JsonRpcError {
            code: -1,
            message: "oops".to_string(),
            data: None,
        }),
    };
    let json = serde_json::to_string(&resp).unwrap();
    assert!(json.contains("result"));
    assert!(json.contains("error"));
    let de: JsonRpcResponse = serde_json::from_str(&json).unwrap();
    assert_eq!(resp, de);
}

#[test]
fn text_edit_annotation_id_field_name() {
    let edit = TextEdit {
        range: Range::new(Position::new(0, 0), Position::new(0, 1)),
        new_text: "x".to_string(),
        annotation_id: Some("ann1".to_string()),
    };
    let json = serde_json::to_string(&edit).unwrap();
    assert!(json.contains("annotationId"));
    let de: TextEdit = serde_json::from_str(&json).unwrap();
    assert_eq!(edit, de);
}

#[test]
fn hover_contents_marked_string_string_is_ambiguous() {
    // A plain-string MarkedString serializes identically to the String
    // variant of HoverContents, so deserialization prefers the first
    // untagged variant (`HoverContents::String`).
    let original = HoverContents::MarkedString(MarkedString::String("x".to_string()));
    let json = serde_json::to_string(&original).unwrap();
    assert_eq!(json, "\"x\"");
    let de: HoverContents = serde_json::from_str(&json).unwrap();
    assert_ne!(original, de);
    assert_eq!(de, HoverContents::String("x".to_string()));
}

#[test]
fn document_change_delete_is_ambiguous() {
    // `DocumentChange` is untagged and `CreateFile` is listed first. Because
    // `CreateFile` and `DeleteFile` share the same JSON shape when options
    // are absent, a `DeleteFile` without options deserializes as `CreateFile`.
    let original = DocumentChange::Delete(DeleteFile {
        uri: "file:///x".to_string(),
        options: None,
    });
    let json = serde_json::to_string(&original).unwrap();
    let de: DocumentChange = serde_json::from_str(&json).unwrap();
    assert_ne!(original, de);
    assert!(matches!(de, DocumentChange::Create(_)));
}

#[test]
fn document_change_delete_with_options_is_still_ambiguous() {
    // Even with options, the only discriminating fields differ in name but
    // the untagged enum still tries `CreateFile` first and succeeds because
    // all its fields are optional.
    let original = DocumentChange::Delete(DeleteFile {
        uri: "file:///x".to_string(),
        options: Some(DeleteFileOptions {
            recursive: Some(true),
            ignore_if_not_exists: Some(false),
        }),
    });
    let json = serde_json::to_string(&original).unwrap();
    let de: DocumentChange = serde_json::from_str(&json).unwrap();
    assert_ne!(original, de);
}

#[test]
fn workspace_edit_empty_object_roundtrips() {
    let edit = WorkspaceEdit {
        changes: None,
        document_changes: None,
        change_annotations: None,
    };
    assert_eq!(serde_json::to_string(&edit).unwrap(), "{}");
    let de: WorkspaceEdit = serde_json::from_str("{}").unwrap();
    assert_eq!(edit, de);
}

#[test]
fn range_does_not_enforce_start_before_end() {
    // The type is a plain data container; callers must validate ordering.
    let r = Range::new(Position::new(5, 0), Position::new(0, 0));
    let json = serde_json::to_string(&r).unwrap();
    let de: Range = serde_json::from_str(&json).unwrap();
    assert_eq!(r, de);
}

#[test]
fn initialize_params_empty_capabilities_roundtrips() {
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
fn initialize_result_with_semantic_tokens_roundtrips() {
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
            semantic_tokens_provider: Some(SemanticTokensOptions {
                legend: SemanticTokensLegend {
                    token_types: vec!["type".to_string()],
                    token_modifiers: vec!["declaration".to_string()],
                },
                range: Some(false),
                full: Some(SemanticTokensFullOptions { delta: Some(true) }),
            }),
            inlay_hint_provider: Some(true),
        },
    };
    let json = serde_json::to_string(&result).unwrap();
    let de: InitializeResult = serde_json::from_str(&json).unwrap();
    assert_eq!(result, de);
}
