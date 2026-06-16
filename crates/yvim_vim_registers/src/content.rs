//! Register content representation and operations.

use crate::types::RegisterType;

/// Content stored in a register.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RegisterContent {
    pub(crate) lines: Vec<String>,
    pub reg_type: RegisterType,
}

impl RegisterContent {
    pub fn empty() -> Self {
        Self {
            lines: vec![String::new()],
            reg_type: RegisterType::Charwise,
        }
    }

    pub fn from_str(text: &str, reg_type: RegisterType) -> Self {
        // Split on '\n' only (do not use `lines()`), so that other line endings
        // such as '\r\n' or bare '\r' are preserved verbatim and round-trip
        // through `to_text()`.
        let lines: Vec<String> = text.split('\n').map(|s| s.to_string()).collect();
        // `split('\n')` already includes the final empty segment when `text`
        // ends with '\n', so the trailing segment is preserved for charwise
        // content (e.g. "hello\n") and linewise line counts (e.g. "a\n" is one
        // line).
        let lines = if lines.is_empty() {
            vec![String::new()]
        } else {
            lines
        };
        Self { lines, reg_type }
    }

    pub fn to_text(&self) -> String {
        match self.reg_type {
            RegisterType::Charwise | RegisterType::Blockwise { .. } => self.lines.join("\n"),
            RegisterType::Linewise => {
                let mut s = self.lines.join("\n");
                if !s.is_empty() && !s.ends_with('\n') {
                    s.push('\n');
                }
                s
            }
        }
    }

    pub fn is_empty(&self) -> bool {
        self.lines.is_empty() || (self.lines.len() == 1 && self.lines[0].is_empty())
    }

    pub fn append(&mut self, other: &RegisterContent) {
        if other.is_empty() {
            return;
        }
        if self.is_empty() {
            *self = other.clone();
            return;
        }
        match (self.reg_type, other.reg_type) {
            (RegisterType::Charwise, RegisterType::Charwise) => {
                if let Some(last) = self.lines.last_mut() {
                    last.push_str(&other.lines[0]);
                }
                self.lines.extend(other.lines[1..].iter().cloned());
            }
            (RegisterType::Linewise, RegisterType::Linewise) => {
                self.lines.extend(other.lines.iter().cloned());
            }
            (RegisterType::Blockwise { width: w1 }, RegisterType::Blockwise { width: w2 }) => {
                let width = w1.max(w2);
                self.reg_type = RegisterType::Blockwise { width };
                for (i, line) in other.lines.iter().enumerate() {
                    if i < self.lines.len() {
                        self.lines[i].push_str(line);
                    } else {
                        self.lines.push(line.clone());
                    }
                }
            }
            _ => {
                self.reg_type = RegisterType::Charwise;
                if let Some(last) = self.lines.last_mut() {
                    last.push_str(&other.lines[0]);
                }
                self.lines.extend(other.lines[1..].iter().cloned());
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_empty_content() {
        let content = RegisterContent::empty();
        assert!(content.is_empty());
        assert_eq!(content.to_text(), "");
    }

    #[test]
    fn test_from_str_charwise() {
        let content = RegisterContent::from_str("hello\nworld", RegisterType::Charwise);
        assert_eq!(content.lines, vec!["hello", "world"]);
        assert_eq!(content.to_text(), "hello\nworld");
    }

    #[test]
    fn test_from_str_linewise() {
        let content = RegisterContent::from_str("line1\nline2", RegisterType::Linewise);
        let s = content.to_text();
        assert!(s.ends_with('\n'));
        assert_eq!(s, "line1\nline2\n");
    }

    #[test]
    fn test_from_str_empty() {
        let content = RegisterContent::from_str("", RegisterType::Charwise);
        assert_eq!(content.lines, vec![""]);
    }

    #[test]
    fn test_from_str_preserves_trailing_newline() {
        // Charwise content ending in '\n' must keep that newline.
        let content = RegisterContent::from_str("hello\n", RegisterType::Charwise);
        assert_eq!(content.lines, vec!["hello", ""]);
        assert_eq!(content.to_text(), "hello\n");
    }

    #[test]
    fn test_from_str_linewise_trailing_newline() {
        // "a\n" represents one linewise line.
        let content = RegisterContent::from_str("a\n", RegisterType::Linewise);
        assert_eq!(content.lines, vec!["a", ""]);
        assert_eq!(content.to_text(), "a\n");
    }

    #[test]
    fn test_from_str_only_newline() {
        let content = RegisterContent::from_str("\n", RegisterType::Charwise);
        assert_eq!(content.lines, vec!["", ""]);
        assert_eq!(content.to_text(), "\n");
    }

    #[test]
    fn test_append_charwise() {
        let mut c1 = RegisterContent::from_str("hello", RegisterType::Charwise);
        let c2 = RegisterContent::from_str(" world", RegisterType::Charwise);
        c1.append(&c2);
        assert_eq!(c1.to_text(), "hello world");
    }

    #[test]
    fn test_append_linewise() {
        let mut c1 = RegisterContent::from_str("a\nb", RegisterType::Linewise);
        let c2 = RegisterContent::from_str("c\nd", RegisterType::Linewise);
        c1.append(&c2);
        assert_eq!(c1.lines, vec!["a", "b", "c", "d"]);
    }

    #[test]
    fn test_append_blockwise() {
        let mut c1 = RegisterContent::from_str("abc\nde", RegisterType::Blockwise { width: 3 });
        let c2 = RegisterContent::from_str("xyz\nw", RegisterType::Blockwise { width: 3 });
        c1.append(&c2);
        assert_eq!(c1.lines, vec!["abcxyz", "dew"]);
        assert_eq!(c1.reg_type, RegisterType::Blockwise { width: 3 });
    }

    #[test]
    fn test_append_mixed_falls_back_to_charwise() {
        let mut c1 = RegisterContent::from_str("hello", RegisterType::Charwise);
        let c2 = RegisterContent::from_str("world", RegisterType::Linewise);
        c1.append(&c2);
        assert_eq!(c1.reg_type, RegisterType::Charwise);
    }

    #[test]
    fn test_append_empty_noop() {
        let mut c1 = RegisterContent::from_str("hello", RegisterType::Charwise);
        let c2 = RegisterContent::empty();
        c1.append(&c2);
        assert_eq!(c1.to_text(), "hello");
    }

    #[test]
    fn test_append_to_empty_replaces() {
        let mut c1 = RegisterContent::empty();
        let c2 = RegisterContent::from_str("hello", RegisterType::Charwise);
        c1.append(&c2);
        assert_eq!(c1.to_text(), "hello");
    }

    #[test]
    fn test_is_empty_not_all_blank_lines() {
        // Multiple blank lines are still considered non-empty content.
        let content = RegisterContent::from_str("\n", RegisterType::Charwise);
        assert!(!content.is_empty());
    }

    #[test]
    fn test_to_text_empty_linewise() {
        let content = RegisterContent::empty();
        assert_eq!(content.reg_type, RegisterType::Charwise);
        assert_eq!(content.to_text(), "");

        let linewise_empty = RegisterContent::from_str("", RegisterType::Linewise);
        assert_eq!(linewise_empty.to_text(), "");
    }

    #[test]
    fn test_to_text_linewise_single_line() {
        let content = RegisterContent::from_str("single", RegisterType::Linewise);
        assert_eq!(content.to_text(), "single\n");
    }

    #[test]
    fn test_to_text_blockwise() {
        let content = RegisterContent::from_str("abc\nde", RegisterType::Blockwise { width: 3 });
        assert_eq!(content.to_text(), "abc\nde");
    }

    #[test]
    fn test_from_str_crlf_preserved() {
        // Splitting on '\n' only keeps '\r' characters in the lines, so the
        // original text round-trips exactly.
        let content = RegisterContent::from_str("line1\r\nline2\r\n", RegisterType::Charwise);
        assert_eq!(content.lines, vec!["line1\r", "line2\r", ""]);
        assert_eq!(content.to_text(), "line1\r\nline2\r\n");
    }

    #[test]
    fn test_from_str_cr_preserved() {
        let content = RegisterContent::from_str("a\rb\r", RegisterType::Charwise);
        assert_eq!(content.lines, vec!["a\rb\r"]);
        assert_eq!(content.to_text(), "a\rb\r");
    }

    #[test]
    fn test_append_charwise_multiline_self() {
        let mut c1 = RegisterContent::from_str("a\nb", RegisterType::Charwise);
        let c2 = RegisterContent::from_str("c", RegisterType::Charwise);
        c1.append(&c2);
        assert_eq!(c1.lines, vec!["a", "bc"]);
        assert_eq!(c1.to_text(), "a\nbc");
    }

    #[test]
    fn test_append_linewise_to_empty() {
        let mut c1 = RegisterContent::empty();
        let c2 = RegisterContent::from_str("a\nb", RegisterType::Linewise);
        c1.append(&c2);
        assert_eq!(c1.reg_type, RegisterType::Linewise);
        assert_eq!(c1.lines, vec!["a", "b"]);
    }

    #[test]
    fn test_append_blockwise_unequal_widths() {
        let mut c1 = RegisterContent::from_str("abc\nde", RegisterType::Blockwise { width: 3 });
        let c2 = RegisterContent::from_str("x\nyz", RegisterType::Blockwise { width: 2 });
        c1.append(&c2);
        assert_eq!(c1.lines, vec!["abcx", "deyz"]);
        assert_eq!(c1.reg_type, RegisterType::Blockwise { width: 3 });
    }

    #[test]
    fn test_append_blockwise_other_has_more_lines() {
        // When `other` has more lines than `self`, the extra lines are appended
        // verbatim. This documents the current simple blockwise behaviour.
        let mut c1 = RegisterContent::from_str("abc", RegisterType::Blockwise { width: 3 });
        let c2 = RegisterContent::from_str("x\ny\nz", RegisterType::Blockwise { width: 1 });
        c1.append(&c2);
        assert_eq!(c1.lines, vec!["abcx", "y", "z"]);
    }

    #[test]
    fn test_append_mixed_linewise_then_charwise() {
        let mut c1 = RegisterContent::from_str("line1\nline2", RegisterType::Linewise);
        let c2 = RegisterContent::from_str("tail", RegisterType::Charwise);
        c1.append(&c2);
        assert_eq!(c1.reg_type, RegisterType::Charwise);
        assert_eq!(c1.to_text(), "line1\nline2tail");
    }

    quickcheck::quickcheck! {
        fn prop_from_str_charwise_roundtrips(text: String) -> bool {
            let content = RegisterContent::from_str(&text, RegisterType::Charwise);
            content.to_text() == text
        }

        fn prop_from_str_blockwise_roundtrips(text: String) -> bool {
            let content = RegisterContent::from_str(&text, RegisterType::Blockwise { width: 1 });
            content.to_text() == text
        }

        fn prop_empty_is_neutral_for_append(text: String, reg_type: u8) -> bool {
            let reg_type = match reg_type % 3 {
                0 => RegisterType::Charwise,
                1 => RegisterType::Linewise,
                _ => RegisterType::Blockwise { width: 1 },
            };
            let content = RegisterContent::from_str(&text, reg_type);

            let mut appended_to_empty = RegisterContent::empty();
            appended_to_empty.append(&content);
            let left_ok = if content.is_empty() {
                appended_to_empty.is_empty()
            } else {
                appended_to_empty == content
            };

            let mut appended_from_empty = content.clone();
            appended_from_empty.append(&RegisterContent::empty());
            let right_ok = appended_from_empty == content;

            left_ok && right_ok
        }
    }
}
