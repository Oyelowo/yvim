//! Diagnostic types for the Language Server Protocol.

use serde::{Deserialize, Serialize};

use crate::basic::{Location, Range};

/// A diagnostic, such as a compiler error or warning.
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct Diagnostic {
    pub range: Range,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub severity: Option<DiagnosticSeverity>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub code: Option<serde_json::Value>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub source: Option<String>,
    pub message: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub related_information: Option<Vec<DiagnosticRelatedInformation>>,
}

/// The severity of a diagnostic.
#[derive(Clone, Copy, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub enum DiagnosticSeverity {
    Error = 1,
    Warning = 2,
    Information = 3,
    Hint = 4,
}

/// Related diagnostic information that points to additional code locations.
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct DiagnosticRelatedInformation {
    pub location: Location,
    pub message: String,
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::basic::Position;

    #[test]
    fn test_diagnostic_roundtrip() {
        let diag = Diagnostic {
            range: Range::new(Position::new(0, 0), Position::new(0, 5)),
            severity: Some(DiagnosticSeverity::Error),
            code: Some(serde_json::json!("E0001")),
            source: Some("rustc".to_string()),
            message: "expected type".to_string(),
            related_information: None,
        };
        let json = serde_json::to_string(&diag).unwrap();
        let de: Diagnostic = serde_json::from_str(&json).unwrap();
        assert_eq!(diag, de);
    }

    #[test]
    fn test_diagnostic_minimal() {
        let diag = Diagnostic {
            range: Range::new(Position::new(0, 0), Position::new(0, 1)),
            severity: None,
            code: None,
            source: None,
            message: "minimal".to_string(),
            related_information: None,
        };
        let json = serde_json::to_string(&diag).unwrap();
        assert!(!json.contains("severity"));
        assert!(!json.contains("code"));
        assert!(!json.contains("source"));
        assert!(!json.contains("relatedInformation"));
        let de: Diagnostic = serde_json::from_str(&json).unwrap();
        assert_eq!(diag, de);
    }

    #[test]
    fn test_diagnostic_with_related_information() {
        let diag = Diagnostic {
            range: Range::new(Position::new(0, 0), Position::new(0, 5)),
            severity: Some(DiagnosticSeverity::Warning),
            code: None,
            source: Some("clippy".to_string()),
            message: "unused variable".to_string(),
            related_information: Some(vec![DiagnosticRelatedInformation {
                location: Location {
                    uri: "file:///tmp/other.rs".to_string(),
                    range: Range::new(Position::new(5, 0), Position::new(5, 3)),
                },
                message: "defined here".to_string(),
            }]),
        };
        let json = serde_json::to_string(&diag).unwrap();
        let de: Diagnostic = serde_json::from_str(&json).unwrap();
        assert_eq!(diag, de);
    }

    #[test]
    fn test_diagnostic_severity_values() {
        assert_eq!(DiagnosticSeverity::Error as i32, 1);
        assert_eq!(DiagnosticSeverity::Warning as i32, 2);
        assert_eq!(DiagnosticSeverity::Information as i32, 3);
        assert_eq!(DiagnosticSeverity::Hint as i32, 4);
    }

    #[test]
    fn test_diagnostic_severity_roundtrip() {
        for sev in [
            DiagnosticSeverity::Error,
            DiagnosticSeverity::Warning,
            DiagnosticSeverity::Information,
            DiagnosticSeverity::Hint,
        ] {
            let json = serde_json::to_string(&sev).unwrap();
            let de: DiagnosticSeverity = serde_json::from_str(&json).unwrap();
            assert_eq!(sev, de);
        }
    }

    #[test]
    fn test_diagnostic_related_information_roundtrip() {
        let info = DiagnosticRelatedInformation {
            location: Location {
                uri: "file:///tmp/test.rs".to_string(),
                range: Range::new(Position::new(1, 0), Position::new(1, 5)),
            },
            message: "related".to_string(),
        };
        let json = serde_json::to_string(&info).unwrap();
        let de: DiagnosticRelatedInformation = serde_json::from_str(&json).unwrap();
        assert_eq!(info, de);
    }

    #[test]
    fn test_diagnostic_code_number() {
        let diag = Diagnostic {
            range: Range::new(Position::new(0, 0), Position::new(0, 1)),
            severity: None,
            code: Some(serde_json::json!(42)),
            source: None,
            message: "msg".to_string(),
            related_information: None,
        };
        let json = serde_json::to_string(&diag).unwrap();
        let de: Diagnostic = serde_json::from_str(&json).unwrap();
        assert_eq!(diag, de);
    }
}
