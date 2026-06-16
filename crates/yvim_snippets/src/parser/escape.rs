//! Text unescaping helpers for snippet parsing.

/// Unescape `\$`, `\\`, and `\}` in a raw text fragment.
pub(crate) fn unescape_text(text: &str) -> String {
    let mut result = String::with_capacity(text.len());
    let mut chars = text.chars();
    while let Some(ch) = chars.next() {
        if ch == '\\' {
            match chars.next() {
                Some('\\') => result.push('\\'),
                Some('$') => result.push('$'),
                Some('}') => result.push('}'),
                Some(c) => {
                    result.push('\\');
                    result.push(c);
                }
                None => result.push('\\'),
            }
        } else {
            result.push(ch);
        }
    }
    result
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn unescape_dollar() {
        assert_eq!(unescape_text("\\$"), "$");
    }

    #[test]
    fn unescape_backslash() {
        assert_eq!(unescape_text("\\\\"), "\\");
    }

    #[test]
    fn unescape_brace() {
        assert_eq!(unescape_text("\\}"), "}");
    }

    #[test]
    fn unknown_escape_preserved() {
        assert_eq!(unescape_text("\\a"), "\\a");
    }

    #[test]
    fn trailing_backslash_preserved() {
        assert_eq!(unescape_text("foo\\"), "foo\\");
    }
}
