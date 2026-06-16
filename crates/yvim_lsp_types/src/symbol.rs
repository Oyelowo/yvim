//! Symbol, code action, and command types.

use serde::{Deserialize, Serialize};

use crate::basic::Range;
use crate::diagnostic::Diagnostic;

/// A code action represents a change that can be performed in code.
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct CodeAction {
    pub title: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub kind: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub diagnostics: Option<Vec<Diagnostic>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub edit: Option<crate::workspace::WorkspaceEdit>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub command: Option<Command>,
}

/// Represents a reference to a command.
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct Command {
    pub title: String,
    pub command: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub arguments: Option<Vec<serde_json::Value>>,
}

/// Represents programming constructs like variables, classes, interfaces etc.
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct DocumentSymbol {
    pub name: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub detail: Option<String>,
    pub kind: SymbolKind,
    pub range: Range,
    pub selection_range: Range,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub children: Option<Vec<DocumentSymbol>>,
}

/// A symbol kind.
#[derive(Clone, Copy, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub enum SymbolKind {
    File = 1,
    Module = 2,
    Namespace = 3,
    Package = 4,
    Class = 5,
    Method = 6,
    Property = 7,
    Field = 8,
    Constructor = 9,
    Enum = 10,
    Interface = 11,
    Function = 12,
    Variable = 13,
    Constant = 14,
    String = 15,
    Number = 16,
    Boolean = 17,
    Array = 18,
    Object = 19,
    Key = 20,
    Null = 21,
    EnumMember = 22,
    Struct = 23,
    Event = 24,
    Operator = 25,
    TypeParameter = 26,
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::basic::Position;

    #[test]
    fn test_code_action_roundtrip() {
        let action = CodeAction {
            title: "Fix it".to_string(),
            kind: Some("quickfix".to_string()),
            diagnostics: None,
            edit: None,
            command: None,
        };
        let json = serde_json::to_string(&action).unwrap();
        let de: CodeAction = serde_json::from_str(&json).unwrap();
        assert_eq!(action, de);
    }

    #[test]
    fn test_code_action_with_diagnostics() {
        let action = CodeAction {
            title: "Fix it".to_string(),
            kind: Some("quickfix".to_string()),
            diagnostics: Some(vec![Diagnostic {
                range: Range::new(Position::new(0, 0), Position::new(0, 3)),
                severity: Some(crate::diagnostic::DiagnosticSeverity::Error),
                code: None,
                source: None,
                message: "error".to_string(),
                related_information: None,
            }]),
            edit: None,
            command: None,
        };
        let json = serde_json::to_string(&action).unwrap();
        let de: CodeAction = serde_json::from_str(&json).unwrap();
        assert_eq!(action, de);
    }

    #[test]
    fn test_command_roundtrip() {
        let cmd = Command {
            title: "Run test".to_string(),
            command: "rust-analyzer.runSingle".to_string(),
            arguments: Some(vec![serde_json::json!("arg1")]),
        };
        let json = serde_json::to_string(&cmd).unwrap();
        let de: Command = serde_json::from_str(&json).unwrap();
        assert_eq!(cmd, de);
    }

    #[test]
    fn test_command_no_arguments() {
        let cmd = Command {
            title: "Format".to_string(),
            command: "editor.action.format".to_string(),
            arguments: None,
        };
        let json = serde_json::to_string(&cmd).unwrap();
        assert!(!json.contains("arguments"));
        let de: Command = serde_json::from_str(&json).unwrap();
        assert_eq!(cmd, de);
    }

    #[test]
    fn test_document_symbol_roundtrip() {
        let sym = DocumentSymbol {
            name: "my_func".to_string(),
            detail: Some("fn my_func()".to_string()),
            kind: SymbolKind::Function,
            range: Range::new(Position::new(0, 0), Position::new(0, 10)),
            selection_range: Range::new(Position::new(0, 3), Position::new(0, 10)),
            children: None,
        };
        let json = serde_json::to_string(&sym).unwrap();
        let de: DocumentSymbol = serde_json::from_str(&json).unwrap();
        assert_eq!(sym, de);
    }

    #[test]
    fn test_document_symbol_with_children() {
        let sym = DocumentSymbol {
            name: "module".to_string(),
            detail: None,
            kind: SymbolKind::Module,
            range: Range::new(Position::new(0, 0), Position::new(10, 0)),
            selection_range: Range::new(Position::new(0, 0), Position::new(0, 6)),
            children: Some(vec![DocumentSymbol {
                name: "child".to_string(),
                detail: None,
                kind: SymbolKind::Variable,
                range: Range::new(Position::new(1, 0), Position::new(1, 5)),
                selection_range: Range::new(Position::new(1, 0), Position::new(1, 5)),
                children: None,
            }]),
        };
        let json = serde_json::to_string(&sym).unwrap();
        let de: DocumentSymbol = serde_json::from_str(&json).unwrap();
        assert_eq!(sym, de);
    }

    #[test]
    fn test_symbol_kind_values() {
        assert_eq!(SymbolKind::File as i32, 1);
        assert_eq!(SymbolKind::TypeParameter as i32, 26);
    }

    #[test]
    fn test_symbol_kind_roundtrip() {
        for kind in [
            SymbolKind::File,
            SymbolKind::Function,
            SymbolKind::Variable,
            SymbolKind::TypeParameter,
        ] {
            let json = serde_json::to_string(&kind).unwrap();
            let de: SymbolKind = serde_json::from_str(&json).unwrap();
            assert_eq!(kind, de);
        }
    }

    #[test]
    fn test_symbol_kind_all_variants() {
        let kinds = [
            SymbolKind::File,
            SymbolKind::Module,
            SymbolKind::Namespace,
            SymbolKind::Package,
            SymbolKind::Class,
            SymbolKind::Method,
            SymbolKind::Property,
            SymbolKind::Field,
            SymbolKind::Constructor,
            SymbolKind::Enum,
            SymbolKind::Interface,
            SymbolKind::Function,
            SymbolKind::Variable,
            SymbolKind::Constant,
            SymbolKind::String,
            SymbolKind::Number,
            SymbolKind::Boolean,
            SymbolKind::Array,
            SymbolKind::Object,
            SymbolKind::Key,
            SymbolKind::Null,
            SymbolKind::EnumMember,
            SymbolKind::Struct,
            SymbolKind::Event,
            SymbolKind::Operator,
            SymbolKind::TypeParameter,
        ];
        for (i, kind) in kinds.iter().enumerate() {
            assert_eq!(*kind as i32, (i + 1) as i32);
        }
    }
}
