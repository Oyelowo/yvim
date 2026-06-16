//! Completion and signature help types.

use serde::{Deserialize, Serialize};

use crate::basic::TextEdit;
use crate::hover::HoverContents;

/// A completion item represents a text snippet that completes the current word.
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct CompletionItem {
    pub label: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub kind: Option<CompletionItemKind>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub detail: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub documentation: Option<HoverContents>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub insert_text: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub text_edit: Option<TextEdit>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub sort_text: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub filter_text: Option<String>,
}

/// The kind of a completion entry.
#[derive(Clone, Copy, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub enum CompletionItemKind {
    Text = 1,
    Method = 2,
    Function = 3,
    Constructor = 4,
    Field = 5,
    Variable = 6,
    Class = 7,
    Interface = 8,
    Module = 9,
    Property = 10,
    Unit = 11,
    Value = 12,
    Enum = 13,
    Keyword = 14,
    Snippet = 15,
    Color = 16,
    File = 17,
    Reference = 18,
    Folder = 19,
    EnumMember = 20,
    Constant = 21,
    Struct = 22,
    Event = 23,
    Operator = 24,
    TypeParameter = 25,
}

/// Represents a collection of completion items to be presented in the editor.
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct CompletionList {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub is_incomplete: Option<bool>,
    pub items: Vec<CompletionItem>,
}

/// Signature help represents the signature of something callable.
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct SignatureHelp {
    pub signatures: Vec<SignatureInformation>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub active_signature: Option<u32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub active_parameter: Option<u32>,
}

/// Represents the signature of something callable.
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct SignatureInformation {
    pub label: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub documentation: Option<HoverContents>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub parameters: Option<Vec<ParameterInformation>>,
}

/// Represents a parameter of a callable-signature.
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct ParameterInformation {
    pub label: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub documentation: Option<HoverContents>,
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::basic::{Position, Range};

    #[test]
    fn test_completion_item_full_roundtrip() {
        let item = CompletionItem {
            label: "my_function".to_string(),
            kind: Some(CompletionItemKind::Function),
            detail: Some("detail".to_string()),
            documentation: Some(HoverContents::String("docs".to_string())),
            insert_text: Some("my_function()".to_string()),
            text_edit: Some(TextEdit {
                range: Range::new(Position::new(0, 0), Position::new(0, 3)),
                new_text: "my_function()".to_string(),
                annotation_id: None,
            }),
            sort_text: Some("1".to_string()),
            filter_text: Some("mf".to_string()),
        };
        let json = serde_json::to_string(&item).unwrap();
        let de: CompletionItem = serde_json::from_str(&json).unwrap();
        assert_eq!(item, de);
    }

    #[test]
    fn test_completion_item_minimal() {
        let item = CompletionItem {
            label: "x".to_string(),
            kind: None,
            detail: None,
            documentation: None,
            insert_text: None,
            text_edit: None,
            sort_text: None,
            filter_text: None,
        };
        let json = serde_json::to_string(&item).unwrap();
        assert!(!json.contains("kind"));
        assert!(!json.contains("detail"));
        assert!(!json.contains("documentation"));
        assert!(!json.contains("insertText"));
        assert!(!json.contains("textEdit"));
        assert!(!json.contains("sortText"));
        assert!(!json.contains("filterText"));
        let de: CompletionItem = serde_json::from_str(&json).unwrap();
        assert_eq!(item, de);
    }

    #[test]
    fn test_completion_item_kind_values() {
        assert_eq!(CompletionItemKind::Text as i32, 1);
        assert_eq!(CompletionItemKind::Method as i32, 2);
        assert_eq!(CompletionItemKind::Function as i32, 3);
        assert_eq!(CompletionItemKind::TypeParameter as i32, 25);
    }

    #[test]
    fn test_completion_item_kind_roundtrip() {
        for kind in [
            CompletionItemKind::Text,
            CompletionItemKind::Function,
            CompletionItemKind::Variable,
            CompletionItemKind::TypeParameter,
        ] {
            let json = serde_json::to_string(&kind).unwrap();
            let de: CompletionItemKind = serde_json::from_str(&json).unwrap();
            assert_eq!(kind, de);
        }
    }

    #[test]
    fn test_completion_list_roundtrip() {
        let list = CompletionList {
            is_incomplete: Some(true),
            items: vec![CompletionItem {
                label: "foo".to_string(),
                kind: None,
                detail: None,
                documentation: None,
                insert_text: None,
                text_edit: None,
                sort_text: None,
                filter_text: None,
            }],
        };
        let json = serde_json::to_string(&list).unwrap();
        let de: CompletionList = serde_json::from_str(&json).unwrap();
        assert_eq!(list, de);
    }

    #[test]
    fn test_completion_list_empty() {
        let list = CompletionList {
            is_incomplete: None,
            items: vec![],
        };
        let json = serde_json::to_string(&list).unwrap();
        let de: CompletionList = serde_json::from_str(&json).unwrap();
        assert_eq!(list, de);
    }

    #[test]
    fn test_signature_help_roundtrip() {
        let help = SignatureHelp {
            signatures: vec![SignatureInformation {
                label: "fn foo()".to_string(),
                documentation: Some(HoverContents::String("docs".to_string())),
                parameters: Some(vec![ParameterInformation {
                    label: "x: i32".to_string(),
                    documentation: None,
                }]),
            }],
            active_signature: Some(0),
            active_parameter: Some(0),
        };
        let json = serde_json::to_string(&help).unwrap();
        let de: SignatureHelp = serde_json::from_str(&json).unwrap();
        assert_eq!(help, de);
    }

    #[test]
    fn test_signature_help_minimal() {
        let help = SignatureHelp {
            signatures: vec![SignatureInformation {
                label: "fn bar()".to_string(),
                documentation: None,
                parameters: None,
            }],
            active_signature: None,
            active_parameter: None,
        };
        let json = serde_json::to_string(&help).unwrap();
        let de: SignatureHelp = serde_json::from_str(&json).unwrap();
        assert_eq!(help, de);
    }

    #[test]
    fn test_signature_information_roundtrip() {
        let info = SignatureInformation {
            label: "fn bar()".to_string(),
            documentation: None,
            parameters: None,
        };
        let json = serde_json::to_string(&info).unwrap();
        let de: SignatureInformation = serde_json::from_str(&json).unwrap();
        assert_eq!(info, de);
    }

    #[test]
    fn test_parameter_information_roundtrip() {
        let param = ParameterInformation {
            label: "arg".to_string(),
            documentation: Some(HoverContents::MarkupContent(crate::hover::MarkupContent {
                kind: "markdown".to_string(),
                value: "argument".to_string(),
            })),
        };
        let json = serde_json::to_string(&param).unwrap();
        let de: ParameterInformation = serde_json::from_str(&json).unwrap();
        assert_eq!(param, de);
    }

    #[test]
    fn test_parameter_information_minimal() {
        let param = ParameterInformation {
            label: "x".to_string(),
            documentation: None,
        };
        let json = serde_json::to_string(&param).unwrap();
        let de: ParameterInformation = serde_json::from_str(&json).unwrap();
        assert_eq!(param, de);
    }
}
