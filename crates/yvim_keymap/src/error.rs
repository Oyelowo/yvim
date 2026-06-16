//! Error types for keymap parsing and lookup.

/// Errors that can occur while parsing or resolving key sequences.
#[derive(thiserror::Error, Clone, Debug, PartialEq, Eq)]
pub enum KeymapError {
    /// A special key sequence was not closed.
    #[error("unclosed special key in sequence: {0}")]
    UnclosedSpecial(String),
    /// An unknown special key was encountered.
    #[error("unknown special key: {0}")]
    UnknownKey(String),
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn unclosed_special_display() {
        let err = KeymapError::UnclosedSpecial("<C-x".into());
        assert_eq!(err.to_string(), "unclosed special key in sequence: <C-x");
    }

    #[test]
    fn unknown_key_display() {
        let err = KeymapError::UnknownKey("Foo".into());
        assert_eq!(err.to_string(), "unknown special key: Foo");
    }

    #[test]
    fn error_equality() {
        let a = KeymapError::UnknownKey("x".into());
        let b = KeymapError::UnknownKey("x".into());
        let c = KeymapError::UnknownKey("y".into());
        assert_eq!(a, b);
        assert_ne!(a, c);
    }
}
