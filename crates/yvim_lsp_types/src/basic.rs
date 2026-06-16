//! Basic LSP types for text documents, positions, ranges, and edits.

use serde::{Deserialize, Serialize};

/// A text document item used during `textDocument/didOpen`.
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct TextDocumentItem {
    pub uri: String,
    pub language_id: String,
    pub version: i32,
    pub text: String,
}

/// Identifies a specific version of a text document.
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct VersionedTextDocumentIdentifier {
    pub uri: String,
    pub version: i32,
}

/// Identifies a text document by URI.
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct TextDocumentIdentifier {
    pub uri: String,
}

/// Position in a text document expressed as zero-based line and character offset.
#[derive(Clone, Copy, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct Position {
    pub line: u32,
    pub character: u32,
}

impl Position {
    /// Creates a new `Position`.
    pub const fn new(line: u32, character: u32) -> Self {
        Self { line, character }
    }
}

/// A range in a text document expressed as start and end positions.
#[derive(Clone, Copy, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct Range {
    pub start: Position,
    pub end: Position,
}

impl Range {
    /// Creates a new `Range`.
    pub const fn new(start: Position, end: Position) -> Self {
        Self { start, end }
    }
}

/// Represents a location inside a resource, such as a line inside a text file.
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct Location {
    pub uri: String,
    pub range: Range,
}

/// A text edit applicable to a text document.
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct TextEdit {
    pub range: Range,
    pub new_text: String,
    #[serde(rename = "annotationId", skip_serializing_if = "Option::is_none")]
    pub annotation_id: Option<String>,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_position_new() {
        let p = Position::new(10, 5);
        assert_eq!(p.line, 10);
        assert_eq!(p.character, 5);
    }

    #[test]
    fn test_position_zero() {
        let p = Position::new(0, 0);
        assert_eq!(p.line, 0);
        assert_eq!(p.character, 0);
    }

    #[test]
    fn test_position_serde_roundtrip() {
        let p = Position::new(42, 7);
        let json = serde_json::to_string(&p).unwrap();
        let de: Position = serde_json::from_str(&json).unwrap();
        assert_eq!(p, de);
    }

    #[test]
    fn test_position_serde_shape() {
        let p = Position::new(1, 2);
        let json = serde_json::to_string(&p).unwrap();
        assert_eq!(json, r#"{"line":1,"character":2}"#);
    }

    #[test]
    fn test_range_new() {
        let r = Range::new(Position::new(0, 0), Position::new(0, 5));
        assert_eq!(r.start, Position::new(0, 0));
        assert_eq!(r.end, Position::new(0, 5));
    }

    #[test]
    fn test_range_serde_roundtrip() {
        let r = Range::new(Position::new(1, 2), Position::new(3, 4));
        let json = serde_json::to_string(&r).unwrap();
        let de: Range = serde_json::from_str(&json).unwrap();
        assert_eq!(r, de);
    }

    #[test]
    fn test_location_roundtrip() {
        let loc = Location {
            uri: "file:///tmp/test.rs".to_string(),
            range: Range::new(Position::new(0, 0), Position::new(0, 10)),
        };
        let json = serde_json::to_string(&loc).unwrap();
        let de: Location = serde_json::from_str(&json).unwrap();
        assert_eq!(loc, de);
    }

    #[test]
    fn test_text_edit_roundtrip() {
        let edit = TextEdit {
            range: Range::new(Position::new(1, 0), Position::new(2, 0)),
            new_text: "hello".to_string(),
            annotation_id: None,
        };
        let json = serde_json::to_string(&edit).unwrap();
        let de: TextEdit = serde_json::from_str(&json).unwrap();
        assert_eq!(edit, de);
    }

    #[test]
    fn test_text_edit_empty_new_text() {
        let edit = TextEdit {
            range: Range::new(Position::new(0, 0), Position::new(0, 3)),
            new_text: String::new(),
            annotation_id: None,
        };
        let json = serde_json::to_string(&edit).unwrap();
        let de: TextEdit = serde_json::from_str(&json).unwrap();
        assert_eq!(edit, de);
    }

    #[test]
    fn test_text_document_item_roundtrip() {
        let item = TextDocumentItem {
            uri: "file:///tmp/test.rs".to_string(),
            language_id: "rust".to_string(),
            version: 1,
            text: "fn main() {}".to_string(),
        };
        let json = serde_json::to_string(&item).unwrap();
        let de: TextDocumentItem = serde_json::from_str(&json).unwrap();
        assert_eq!(item, de);
    }

    #[test]
    fn test_versioned_text_document_identifier_roundtrip() {
        let id = VersionedTextDocumentIdentifier {
            uri: "file:///tmp/test.rs".to_string(),
            version: 3,
        };
        let json = serde_json::to_string(&id).unwrap();
        let de: VersionedTextDocumentIdentifier = serde_json::from_str(&json).unwrap();
        assert_eq!(id, de);
    }

    #[test]
    fn test_text_document_identifier_roundtrip() {
        let id = TextDocumentIdentifier {
            uri: "file:///tmp/test.rs".to_string(),
        };
        let json = serde_json::to_string(&id).unwrap();
        let de: TextDocumentIdentifier = serde_json::from_str(&json).unwrap();
        assert_eq!(id, de);
    }
}
