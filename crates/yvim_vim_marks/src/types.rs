//! Core types and validation for the Vim mark system.

/// A position in a specific buffer.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct MarkPosition {
    pub line: usize, // 0-indexed
    pub col: usize,  // 0-indexed byte column
}

/// A mark: either local to a buffer or global across all buffers.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct Mark {
    pub buffer_id: u64,
    pub pos: MarkPosition,
    pub global: bool,
}

#[derive(thiserror::Error, Clone, Copy, Debug, PartialEq, Eq)]
pub enum MarkError {
    #[error("Invalid mark name: {0}")]
    InvalidMarkName(char),
    #[error("Mark not set: {0}")]
    MarkNotFound(char),
}

/// Valid local marks: a-z.
pub(crate) fn is_valid_local_mark(c: char) -> bool {
    c.is_ascii_lowercase()
}

/// Valid global marks: A-Z.
pub(crate) fn is_valid_global_mark(c: char) -> bool {
    c.is_ascii_uppercase()
}

/// Marks that are set automatically by vim.
pub(crate) fn is_special_auto_mark(c: char) -> bool {
    matches!(
        c,
        '^' | '.' | '<' | '>' | '[' | ']' | '(' | ')' | '{' | '}' | '`'
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_local_marks_only_lowercase_ascii() {
        for c in 'a'..='z' {
            assert!(is_valid_local_mark(c), "{c} should be a valid local mark");
        }
        for c in 'A'..='Z' {
            assert!(!is_valid_local_mark(c), "{c} should not be a local mark");
        }
        for c in '0'..='9' {
            assert!(!is_valid_local_mark(c), "{c} should not be a local mark");
        }
        assert!(!is_valid_local_mark('é'));
        assert!(!is_valid_local_mark(' '));
    }

    #[test]
    fn test_global_marks_only_uppercase_ascii() {
        for c in 'A'..='Z' {
            assert!(is_valid_global_mark(c), "{c} should be a valid global mark");
        }
        for c in 'a'..='z' {
            assert!(!is_valid_global_mark(c), "{c} should not be a global mark");
        }
        assert!(!is_valid_global_mark('1'));
    }

    #[test]
    fn test_special_marks_exact_set() {
        let special: std::collections::HashSet<char> = "^.<[]>(){ }`"
            .chars()
            .filter(|c| !c.is_whitespace())
            .collect();
        for &c in &special {
            assert!(is_special_auto_mark(c), "{c} should be special");
        }
        // A few non-special characters.
        for c in ['a', 'A', '1', '\'', '"', '/', '?'] {
            assert!(!is_special_auto_mark(c), "{c} should not be special");
        }
    }

    #[test]
    fn test_mark_error_display() {
        assert_eq!(
            MarkError::InvalidMarkName('!').to_string(),
            "Invalid mark name: !"
        );
        assert_eq!(MarkError::MarkNotFound('z').to_string(), "Mark not set: z");
    }

    #[test]
    fn test_mark_position_equality() {
        let a = MarkPosition { line: 1, col: 2 };
        let b = MarkPosition { line: 1, col: 2 };
        let c = MarkPosition { line: 2, col: 1 };
        assert_eq!(a, b);
        assert_ne!(a, c);
    }
}
