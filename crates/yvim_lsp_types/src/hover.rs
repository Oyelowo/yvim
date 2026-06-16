//! Hover types for the Language Server Protocol.

use serde::{Deserialize, Serialize};

use crate::basic::Range;

/// The result of a hover request.
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct Hover {
    pub contents: HoverContents,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub range: Option<Range>,
}

/// The content of a hover result.
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
#[serde(untagged)]
pub enum HoverContents {
    String(String),
    MarkedString(MarkedString),
    Array(Vec<MarkedString>),
    MarkupContent(MarkupContent),
}

/// A `MarkedString` can be used to render Markdown or plain text.
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
#[serde(untagged)]
pub enum MarkedString {
    String(String),
    LanguageString { language: String, value: String },
}

/// A `MarkupContent` literal represents a string value with an associated markup kind.
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct MarkupContent {
    pub kind: String,
    pub value: String,
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::basic::Position;

    #[test]
    fn test_hover_roundtrip() {
        let hover = Hover {
            contents: HoverContents::String("hello".to_string()),
            range: None,
        };
        let json = serde_json::to_string(&hover).unwrap();
        let de: Hover = serde_json::from_str(&json).unwrap();
        assert_eq!(hover, de);
    }

    #[test]
    fn test_hover_with_range() {
        let hover = Hover {
            contents: HoverContents::MarkupContent(MarkupContent {
                kind: "markdown".to_string(),
                value: "# Title".to_string(),
            }),
            range: Some(Range::new(Position::new(0, 0), Position::new(0, 5))),
        };
        let json = serde_json::to_string(&hover).unwrap();
        let de: Hover = serde_json::from_str(&json).unwrap();
        assert_eq!(hover, de);
    }

    #[test]
    fn test_hover_contents_string() {
        let contents = HoverContents::String("plain text".to_string());
        let json = serde_json::to_string(&contents).unwrap();
        assert_eq!(json, "\"plain text\"");
        let de: HoverContents = serde_json::from_str(&json).unwrap();
        assert_eq!(contents, de);
    }

    #[test]
    fn test_hover_contents_marked_string() {
        let contents = HoverContents::MarkedString(MarkedString::LanguageString {
            language: "rust".to_string(),
            value: "fn main() {}".to_string(),
        });
        let json = serde_json::to_string(&contents).unwrap();
        let de: HoverContents = serde_json::from_str(&json).unwrap();
        assert_eq!(contents, de);
    }

    #[test]
    fn test_hover_contents_array() {
        let contents = HoverContents::Array(vec![
            MarkedString::String("line 1".to_string()),
            MarkedString::String("line 2".to_string()),
        ]);
        let json = serde_json::to_string(&contents).unwrap();
        let de: HoverContents = serde_json::from_str(&json).unwrap();
        assert_eq!(contents, de);
    }

    #[test]
    fn test_hover_contents_markup_content() {
        let contents = HoverContents::MarkupContent(MarkupContent {
            kind: "plaintext".to_string(),
            value: "docs".to_string(),
        });
        let json = serde_json::to_string(&contents).unwrap();
        let de: HoverContents = serde_json::from_str(&json).unwrap();
        assert_eq!(contents, de);
    }

    #[test]
    fn test_marked_string_plain() {
        let ms = MarkedString::String("text".to_string());
        let json = serde_json::to_string(&ms).unwrap();
        assert_eq!(json, "\"text\"");
        let de: MarkedString = serde_json::from_str(&json).unwrap();
        assert_eq!(ms, de);
    }

    #[test]
    fn test_marked_string_language() {
        let ms = MarkedString::LanguageString {
            language: "rust".to_string(),
            value: "let x = 1;".to_string(),
        };
        let json = serde_json::to_string(&ms).unwrap();
        let de: MarkedString = serde_json::from_str(&json).unwrap();
        assert_eq!(ms, de);
    }

    #[test]
    fn test_markup_content_roundtrip() {
        let mc = MarkupContent {
            kind: "plaintext".to_string(),
            value: "hello world".to_string(),
        };
        let json = serde_json::to_string(&mc).unwrap();
        let de: MarkupContent = serde_json::from_str(&json).unwrap();
        assert_eq!(mc, de);
    }

    #[test]
    fn test_markup_content_markdown() {
        let mc = MarkupContent {
            kind: "markdown".to_string(),
            value: "**bold**".to_string(),
        };
        let json = serde_json::to_string(&mc).unwrap();
        let de: MarkupContent = serde_json::from_str(&json).unwrap();
        assert_eq!(mc, de);
    }
}
