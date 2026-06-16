use thiserror::Error;

/// Errors from the tree-sitter wrapper.
#[derive(Debug, Error)]
pub enum TreesitterError {
    /// Grammar not available.
    #[error("grammar not available for {0}")]
    GrammarUnavailable(String),
    /// Parse error.
    #[error("parse error: {0}")]
    ParseError(String),
    /// Query error.
    #[error("query error: {0}")]
    QueryError(String),
    /// No parser configured.
    #[error("no parser configured")]
    NoParser,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn grammar_unavailable_display() {
        let err = TreesitterError::GrammarUnavailable("weird.xyz".to_string());
        assert_eq!(err.to_string(), "grammar not available for weird.xyz");
    }

    #[test]
    fn parse_error_display() {
        let err = TreesitterError::ParseError("unexpected token".to_string());
        assert!(err.to_string().contains("parse error: unexpected token"));
    }

    #[test]
    fn query_error_display() {
        let err = TreesitterError::QueryError("bad pattern".to_string());
        assert!(err.to_string().contains("query error: bad pattern"));
    }

    #[test]
    fn no_parser_display() {
        let err = TreesitterError::NoParser;
        assert_eq!(err.to_string(), "no parser configured");
    }

    #[test]
    fn error_implements_std_error() {
        let err = TreesitterError::NoParser;
        // The `thiserror` derive implements `std::error::Error`.
        assert!(std::error::Error::source(&err).is_none());
    }
}
