//! Property-based serde round-trip tests for the public LSP types.
//!
//! These tests use `quickcheck` to exercise serialization/deserialization over
//! a broad range of values, including empty strings, large `u32`s, unicode,
//! and optional field combinations.

use std::collections::HashMap;

use quickcheck::QuickCheck;
use serde::{Serialize, de::DeserializeOwned};
use serde_json::Value;
use yvim_lsp_types::*;

fn roundtrip<T>(value: &T) -> bool
where
    T: Serialize + DeserializeOwned + PartialEq + std::fmt::Debug,
{
    let json = serde_json::to_string(value).expect("serialize");
    let de: T = serde_json::from_str(&json).expect("deserialize");
    *value == de
}

fn qcheck<A: quickcheck::Testable>(f: A) {
    // Default quickcheck runs 100 tests; cap at 64 and rely on size limiting
    // helpers below to keep the suite fast.
    QuickCheck::new().tests(64).quickcheck(f);
}

fn cap<T>(v: Vec<T>) -> Vec<T> {
    v.into_iter().take(5).collect()
}

fn arb_position(line: u32, character: u32) -> Position {
    Position::new(line, character)
}

fn arb_range(a: u32, b: u32, c: u32, d: u32) -> Range {
    Range::new(Position::new(a, b), Position::new(c, d))
}

fn arb_text_edit(
    a: u32,
    b: u32,
    c: u32,
    d: u32,
    new_text: String,
    annotation_id: Option<String>,
) -> TextEdit {
    TextEdit {
        range: arb_range(a, b, c, d),
        new_text,
        annotation_id,
    }
}

fn arb_hover_contents(kind: u8, text: String, items: Vec<String>) -> HoverContents {
    match kind % 4 {
        0 => HoverContents::String(text),
        1 => HoverContents::MarkedString(MarkedString::LanguageString {
            language: if kind % 2 == 0 { "rust" } else { "python" }.to_string(),
            value: text,
        }),
        2 => HoverContents::Array(items.into_iter().map(MarkedString::String).collect()),
        3 => HoverContents::MarkupContent(MarkupContent {
            kind: if kind % 2 == 0 {
                "markdown"
            } else {
                "plaintext"
            }
            .to_string(),
            value: text,
        }),
        _ => unreachable!(),
    }
}

fn arb_markup_kind(seed: u8) -> String {
    if seed % 2 == 0 {
        "markdown".to_string()
    } else {
        "plaintext".to_string()
    }
}

fn arb_document_change(
    kind: u8,
    uri: String,
    old_uri: String,
    new_uri: String,
    version: i32,
    edits: Vec<TextEdit>,
    overwrite: Option<bool>,
    ignore_if_exists: Option<bool>,
) -> DocumentChange {
    match kind % 3 {
        0 => DocumentChange::Create(CreateFile {
            uri,
            options: Some(CreateFileOptions {
                overwrite,
                ignore_if_exists,
            }),
        }),
        1 => DocumentChange::Rename(RenameFile {
            old_uri,
            new_uri,
            options: Some(RenameFileOptions {
                overwrite,
                ignore_if_exists,
            }),
        }),
        2 => DocumentChange::Edit(TextDocumentEdit {
            text_document: VersionedTextDocumentIdentifier { uri, version },
            edits,
        }),
        _ => unreachable!(),
    }
}

#[test]
fn prop_position_roundtrip() {
    fn prop(line: u32, character: u32) -> bool {
        roundtrip(&arb_position(line, character))
    }
    qcheck(prop as fn(u32, u32) -> bool);
}

#[test]
fn prop_range_roundtrip() {
    fn prop(a: u32, b: u32, c: u32, d: u32) -> bool {
        roundtrip(&arb_range(a, b, c, d))
    }
    qcheck(prop as fn(u32, u32, u32, u32) -> bool);
}

#[test]
fn prop_location_roundtrip() {
    fn prop(uri: String, a: u32, b: u32, c: u32, d: u32) -> bool {
        roundtrip(&Location {
            uri,
            range: arb_range(a, b, c, d),
        })
    }
    qcheck(prop as fn(String, u32, u32, u32, u32) -> bool);
}

#[test]
fn prop_text_document_identifier_roundtrip() {
    fn prop(uri: String) -> bool {
        roundtrip(&TextDocumentIdentifier { uri })
    }
    qcheck(prop as fn(String) -> bool);
}

#[test]
fn prop_versioned_text_document_identifier_roundtrip() {
    fn prop(uri: String, version: i32) -> bool {
        roundtrip(&VersionedTextDocumentIdentifier { uri, version })
    }
    qcheck(prop as fn(String, i32) -> bool);
}

#[test]
fn prop_text_document_item_roundtrip() {
    fn prop(uri: String, language_id: String, version: i32, text: String) -> bool {
        roundtrip(&TextDocumentItem {
            uri,
            language_id,
            version,
            text,
        })
    }
    qcheck(prop as fn(String, String, i32, String) -> bool);
}

#[test]
fn prop_text_edit_roundtrip() {
    fn prop(
        a: u32,
        b: u32,
        c: u32,
        d: u32,
        new_text: String,
        annotation_id: Option<String>,
    ) -> bool {
        roundtrip(&arb_text_edit(a, b, c, d, new_text, annotation_id))
    }
    qcheck(prop as fn(u32, u32, u32, u32, String, Option<String>) -> bool);
}

#[test]
fn prop_workspace_folder_roundtrip() {
    fn prop(uri: String, name: String) -> bool {
        roundtrip(&WorkspaceFolder { uri, name })
    }
    qcheck(prop as fn(String, String) -> bool);
}

#[test]
fn prop_request_id_number_roundtrip() {
    fn prop(id: i64) -> bool {
        roundtrip(&RequestId::Number(id))
    }
    qcheck(prop as fn(i64) -> bool);
}

#[test]
fn prop_request_id_string_roundtrip() {
    fn prop(id: String) -> bool {
        roundtrip(&RequestId::String(id))
    }
    qcheck(prop as fn(String) -> bool);
}

#[test]
fn prop_json_rpc_error_roundtrip() {
    fn prop(code: i64, message: String, data: Option<String>) -> bool {
        roundtrip(&JsonRpcError {
            code,
            message,
            data: data.map(Value::String),
        })
    }
    qcheck(prop as fn(i64, String, Option<String>) -> bool);
}

#[test]
fn prop_diagnostic_roundtrip() {
    fn prop(
        a: u32,
        b: u32,
        c: u32,
        d: u32,
        severity: u8,
        code: Option<String>,
        source: Option<String>,
        message: String,
    ) -> bool {
        let severity = match severity % 5 {
            0 => None,
            1 => Some(DiagnosticSeverity::Error),
            2 => Some(DiagnosticSeverity::Warning),
            3 => Some(DiagnosticSeverity::Information),
            4 => Some(DiagnosticSeverity::Hint),
            _ => unreachable!(),
        };
        roundtrip(&Diagnostic {
            range: arb_range(a, b, c, d),
            severity,
            code: code.map(Value::String),
            source,
            message,
            related_information: None,
        })
    }
    qcheck(prop as fn(u32, u32, u32, u32, u8, Option<String>, Option<String>, String) -> bool);
}

#[test]
fn prop_diagnostic_severity_roundtrip() {
    fn prop(severity: u8) -> bool {
        let severity = match severity % 4 {
            0 => DiagnosticSeverity::Error,
            1 => DiagnosticSeverity::Warning,
            2 => DiagnosticSeverity::Information,
            3 => DiagnosticSeverity::Hint,
            _ => unreachable!(),
        };
        roundtrip(&severity)
    }
    qcheck(prop as fn(u8) -> bool);
}

#[test]
fn prop_diagnostic_related_information_roundtrip() {
    fn prop(uri: String, a: u32, b: u32, c: u32, d: u32, message: String) -> bool {
        roundtrip(&DiagnosticRelatedInformation {
            location: Location {
                uri,
                range: arb_range(a, b, c, d),
            },
            message,
        })
    }
    qcheck(prop as fn(String, u32, u32, u32, u32, String) -> bool);
}

#[test]
fn prop_completion_item_kind_roundtrip() {
    fn prop(kind: u8) -> bool {
        let kind = match kind % 25 {
            0 => CompletionItemKind::Text,
            1 => CompletionItemKind::Method,
            2 => CompletionItemKind::Function,
            3 => CompletionItemKind::Constructor,
            4 => CompletionItemKind::Field,
            5 => CompletionItemKind::Variable,
            6 => CompletionItemKind::Class,
            7 => CompletionItemKind::Interface,
            8 => CompletionItemKind::Module,
            9 => CompletionItemKind::Property,
            10 => CompletionItemKind::Unit,
            11 => CompletionItemKind::Value,
            12 => CompletionItemKind::Enum,
            13 => CompletionItemKind::Keyword,
            14 => CompletionItemKind::Snippet,
            15 => CompletionItemKind::Color,
            16 => CompletionItemKind::File,
            17 => CompletionItemKind::Reference,
            18 => CompletionItemKind::Folder,
            19 => CompletionItemKind::EnumMember,
            20 => CompletionItemKind::Constant,
            21 => CompletionItemKind::Struct,
            22 => CompletionItemKind::Event,
            23 => CompletionItemKind::Operator,
            24 => CompletionItemKind::TypeParameter,
            _ => unreachable!(),
        };
        roundtrip(&kind)
    }
    qcheck(prop as fn(u8) -> bool);
}

#[test]
fn prop_completion_item_roundtrip() {
    fn prop(
        label: String,
        kind: Option<u8>,
        detail: Option<String>,
        doc_kind: u8,
        doc_text: String,
        insert_text: Option<String>,
        sort_text: Option<String>,
        filter_text: Option<String>,
    ) -> bool {
        let kind = kind.map(|k| match k % 25 {
            0 => CompletionItemKind::Text,
            1 => CompletionItemKind::Method,
            2 => CompletionItemKind::Function,
            3 => CompletionItemKind::Constructor,
            4 => CompletionItemKind::Field,
            5 => CompletionItemKind::Variable,
            6 => CompletionItemKind::Class,
            7 => CompletionItemKind::Interface,
            8 => CompletionItemKind::Module,
            9 => CompletionItemKind::Property,
            10 => CompletionItemKind::Unit,
            11 => CompletionItemKind::Value,
            12 => CompletionItemKind::Enum,
            13 => CompletionItemKind::Keyword,
            14 => CompletionItemKind::Snippet,
            15 => CompletionItemKind::Color,
            16 => CompletionItemKind::File,
            17 => CompletionItemKind::Reference,
            18 => CompletionItemKind::Folder,
            19 => CompletionItemKind::EnumMember,
            20 => CompletionItemKind::Constant,
            21 => CompletionItemKind::Struct,
            22 => CompletionItemKind::Event,
            23 => CompletionItemKind::Operator,
            24 => CompletionItemKind::TypeParameter,
            _ => unreachable!(),
        });
        roundtrip(&CompletionItem {
            label,
            kind,
            detail,
            documentation: Some(arb_hover_contents(doc_kind, doc_text, vec![])),
            insert_text,
            text_edit: None,
            sort_text,
            filter_text,
        })
    }
    qcheck(
        prop as fn(
            String,
            Option<u8>,
            Option<String>,
            u8,
            String,
            Option<String>,
            Option<String>,
            Option<String>,
        ) -> bool,
    );
}

#[test]
fn prop_completion_list_roundtrip() {
    fn prop(is_incomplete: Option<bool>, labels: Vec<String>) -> bool {
        roundtrip(&CompletionList {
            is_incomplete,
            items: cap(labels)
                .into_iter()
                .map(|label| CompletionItem {
                    label,
                    kind: None,
                    detail: None,
                    documentation: None,
                    insert_text: None,
                    text_edit: None,
                    sort_text: None,
                    filter_text: None,
                })
                .collect(),
        })
    }
    qcheck(prop as fn(Option<bool>, Vec<String>) -> bool);
}

#[test]
fn prop_signature_help_roundtrip() {
    fn prop(label: String, active_signature: Option<u32>, active_parameter: Option<u32>) -> bool {
        roundtrip(&SignatureHelp {
            signatures: vec![SignatureInformation {
                label,
                documentation: None,
                parameters: None,
            }],
            active_signature,
            active_parameter,
        })
    }
    qcheck(prop as fn(String, Option<u32>, Option<u32>) -> bool);
}

#[test]
fn prop_signature_information_roundtrip() {
    fn prop(label: String, param_labels: Vec<String>) -> bool {
        roundtrip(&SignatureInformation {
            label,
            documentation: None,
            parameters: Some(
                cap(param_labels)
                    .into_iter()
                    .map(|label| ParameterInformation {
                        label,
                        documentation: None,
                    })
                    .collect(),
            ),
        })
    }
    qcheck(prop as fn(String, Vec<String>) -> bool);
}

#[test]
fn prop_parameter_information_roundtrip() {
    fn prop(label: String, doc: Option<String>) -> bool {
        roundtrip(&ParameterInformation {
            label,
            documentation: doc.map(|value| {
                HoverContents::MarkupContent(MarkupContent {
                    kind: "markdown".to_string(),
                    value,
                })
            }),
        })
    }
    qcheck(prop as fn(String, Option<String>) -> bool);
}

#[test]
fn prop_hover_roundtrip() {
    fn prop(
        kind: u8,
        text: String,
        items: Vec<String>,
        a: u32,
        b: u32,
        c: u32,
        d: u32,
        has_range: bool,
    ) -> bool {
        let contents = arb_hover_contents(kind, text, cap(items));
        let range = if has_range {
            Some(arb_range(a, b, c, d))
        } else {
            None
        };
        roundtrip(&Hover { contents, range })
    }
    qcheck(prop as fn(u8, String, Vec<String>, u32, u32, u32, u32, bool) -> bool);
}

#[test]
fn prop_marked_string_roundtrip() {
    fn prop(kind: u8, text: String, language: String, value: String) -> bool {
        let ms = if kind % 2 == 0 {
            MarkedString::String(text)
        } else {
            MarkedString::LanguageString { language, value }
        };
        roundtrip(&ms)
    }
    qcheck(prop as fn(u8, String, String, String) -> bool);
}

#[test]
fn prop_markup_content_roundtrip() {
    fn prop(kind: u8, value: String) -> bool {
        roundtrip(&MarkupContent {
            kind: arb_markup_kind(kind),
            value,
        })
    }
    qcheck(prop as fn(u8, String) -> bool);
}

#[test]
fn prop_code_action_roundtrip() {
    fn prop(title: String, kind: Option<String>, has_diagnostics: bool) -> bool {
        roundtrip(&CodeAction {
            title,
            kind,
            diagnostics: if has_diagnostics { Some(vec![]) } else { None },
            edit: None,
            command: None,
        })
    }
    qcheck(prop as fn(String, Option<String>, bool) -> bool);
}

#[test]
fn prop_command_roundtrip() {
    fn prop(title: String, command: String, args: Vec<String>) -> bool {
        let args = if args.is_empty() {
            None
        } else {
            Some(cap(args).into_iter().map(Value::String).collect())
        };
        roundtrip(&Command {
            title,
            command,
            arguments: args,
        })
    }
    qcheck(prop as fn(String, String, Vec<String>) -> bool);
}

#[test]
fn prop_symbol_kind_roundtrip() {
    fn prop(kind: u8) -> bool {
        let kind = match kind % 26 {
            0 => SymbolKind::File,
            1 => SymbolKind::Module,
            2 => SymbolKind::Namespace,
            3 => SymbolKind::Package,
            4 => SymbolKind::Class,
            5 => SymbolKind::Method,
            6 => SymbolKind::Property,
            7 => SymbolKind::Field,
            8 => SymbolKind::Constructor,
            9 => SymbolKind::Enum,
            10 => SymbolKind::Interface,
            11 => SymbolKind::Function,
            12 => SymbolKind::Variable,
            13 => SymbolKind::Constant,
            14 => SymbolKind::String,
            15 => SymbolKind::Number,
            16 => SymbolKind::Boolean,
            17 => SymbolKind::Array,
            18 => SymbolKind::Object,
            19 => SymbolKind::Key,
            20 => SymbolKind::Null,
            21 => SymbolKind::EnumMember,
            22 => SymbolKind::Struct,
            23 => SymbolKind::Event,
            24 => SymbolKind::Operator,
            25 => SymbolKind::TypeParameter,
            _ => unreachable!(),
        };
        roundtrip(&kind)
    }
    qcheck(prop as fn(u8) -> bool);
}

#[test]
fn prop_workspace_edit_changes_roundtrip() {
    fn prop(changes: Vec<(String, Vec<(u32, u32, u32, u32, String, Option<String>)>)>) -> bool {
        let changes: HashMap<String, Vec<TextEdit>> = cap(changes)
            .into_iter()
            .map(|(uri, edits)| {
                (
                    uri,
                    cap(edits)
                        .into_iter()
                        .map(|(a, b, c, d, text, ann)| arb_text_edit(a, b, c, d, text, ann))
                        .collect(),
                )
            })
            .collect();
        roundtrip(&WorkspaceEdit {
            changes: if changes.is_empty() {
                None
            } else {
                Some(changes)
            },
            document_changes: None,
            change_annotations: None,
        })
    }
    qcheck(prop as fn(Vec<(String, Vec<(u32, u32, u32, u32, String, Option<String>)>)>) -> bool);
}

#[test]
fn prop_workspace_edit_document_changes_roundtrip() {
    fn prop(
        changes: Vec<(
            u8,
            String,
            String,
            String,
            i32,
            Vec<(u32, u32, u32, u32, String, Option<String>)>,
            Option<bool>,
            Option<bool>,
        )>,
    ) -> bool {
        let document_changes: Vec<DocumentChange> = cap(changes)
            .into_iter()
            .map(
                |(kind, uri, old_uri, new_uri, version, edits, overwrite, ignore_if_exists)| {
                    let edits = cap(edits)
                        .into_iter()
                        .map(|(a, b, c, d, text, ann)| arb_text_edit(a, b, c, d, text, ann))
                        .collect();
                    arb_document_change(
                        kind,
                        uri,
                        old_uri,
                        new_uri,
                        version,
                        edits,
                        overwrite,
                        ignore_if_exists,
                    )
                },
            )
            .collect();
        roundtrip(&WorkspaceEdit {
            changes: None,
            document_changes: if document_changes.is_empty() {
                None
            } else {
                Some(document_changes)
            },
            change_annotations: None,
        })
    }
    qcheck(
        prop as fn(
            Vec<(
                u8,
                String,
                String,
                String,
                i32,
                Vec<(u32, u32, u32, u32, String, Option<String>)>,
                Option<bool>,
                Option<bool>,
            )>,
        ) -> bool,
    );
}

#[test]
fn prop_change_annotation_roundtrip() {
    fn prop(label: String, needs_confirmation: Option<bool>, description: Option<String>) -> bool {
        roundtrip(&ChangeAnnotation {
            label,
            needs_confirmation,
            description,
        })
    }
    qcheck(prop as fn(String, Option<bool>, Option<String>) -> bool);
}

#[test]
fn prop_text_document_edit_roundtrip() {
    fn prop(
        uri: String,
        version: i32,
        edits: Vec<(u32, u32, u32, u32, String, Option<String>)>,
    ) -> bool {
        let edits = cap(edits)
            .into_iter()
            .map(|(a, b, c, d, text, ann)| arb_text_edit(a, b, c, d, text, ann))
            .collect();
        roundtrip(&TextDocumentEdit {
            text_document: VersionedTextDocumentIdentifier { uri, version },
            edits,
        })
    }
    qcheck(prop as fn(String, i32, Vec<(u32, u32, u32, u32, String, Option<String>)>) -> bool);
}

#[test]
fn prop_create_file_roundtrip() {
    fn prop(uri: String, overwrite: Option<bool>, ignore_if_exists: Option<bool>) -> bool {
        roundtrip(&CreateFile {
            uri,
            options: Some(CreateFileOptions {
                overwrite,
                ignore_if_exists,
            }),
        })
    }
    qcheck(prop as fn(String, Option<bool>, Option<bool>) -> bool);
}

#[test]
fn prop_rename_file_roundtrip() {
    fn prop(
        old_uri: String,
        new_uri: String,
        overwrite: Option<bool>,
        ignore_if_exists: Option<bool>,
    ) -> bool {
        roundtrip(&RenameFile {
            old_uri,
            new_uri,
            options: Some(RenameFileOptions {
                overwrite,
                ignore_if_exists,
            }),
        })
    }
    qcheck(prop as fn(String, String, Option<bool>, Option<bool>) -> bool);
}

#[test]
fn prop_delete_file_roundtrip() {
    fn prop(uri: String, recursive: Option<bool>, ignore_if_not_exists: Option<bool>) -> bool {
        roundtrip(&DeleteFile {
            uri,
            options: Some(DeleteFileOptions {
                recursive,
                ignore_if_not_exists,
            }),
        })
    }
    qcheck(prop as fn(String, Option<bool>, Option<bool>) -> bool);
}

#[test]
fn prop_json_rpc_request_roundtrip() {
    fn prop(id: i64, method: String, params: Option<String>) -> bool {
        roundtrip(&JsonRpcRequest {
            id: RequestId::Number(id),
            method,
            params: params.map(Value::String),
        })
    }
    qcheck(prop as fn(i64, String, Option<String>) -> bool);
}

#[test]
fn prop_json_rpc_response_roundtrip() {
    fn prop(id: i64, result: Option<String>, has_error: bool) -> bool {
        roundtrip(&JsonRpcResponse {
            id: RequestId::Number(id),
            result: result.map(Value::String),
            error: if has_error {
                Some(JsonRpcError {
                    code: -1,
                    message: "err".to_string(),
                    data: None,
                })
            } else {
                None
            },
        })
    }
    qcheck(prop as fn(i64, Option<String>, bool) -> bool);
}

#[test]
fn prop_json_rpc_notification_roundtrip() {
    fn prop(method: String, params: Option<String>) -> bool {
        roundtrip(&JsonRpcNotification {
            method,
            params: params.map(Value::String),
        })
    }
    qcheck(prop as fn(String, Option<String>) -> bool);
}

#[test]
fn prop_json_rpc_message_request_roundtrip() {
    fn prop(id: i64, method: String, params: Option<String>) -> bool {
        roundtrip(&JsonRpcMessage {
            jsonrpc: "2.0".to_string(),
            payload: JsonRpcPayload::Request(JsonRpcRequest {
                id: RequestId::Number(id),
                method,
                params: params.map(Value::String),
            }),
        })
    }
    qcheck(prop as fn(i64, String, Option<String>) -> bool);
}

#[test]
fn prop_json_rpc_message_response_roundtrip() {
    fn prop(id: i64, result: Option<String>) -> bool {
        roundtrip(&JsonRpcMessage {
            jsonrpc: "2.0".to_string(),
            payload: JsonRpcPayload::Response(JsonRpcResponse {
                id: RequestId::Number(id),
                result: result.map(Value::String),
                error: None,
            }),
        })
    }
    qcheck(prop as fn(i64, Option<String>) -> bool);
}

#[test]
fn prop_json_rpc_message_notification_roundtrip() {
    fn prop(method: String, params: Option<String>) -> bool {
        roundtrip(&JsonRpcMessage {
            jsonrpc: "2.0".to_string(),
            payload: JsonRpcPayload::Notification(JsonRpcNotification {
                method,
                params: params.map(Value::String),
            }),
        })
    }
    qcheck(prop as fn(String, Option<String>) -> bool);
}
