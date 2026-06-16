//! LSP snippet parser.
//!
//! Supports:
//! - `$1`, `${1}` — tab stops
//! - `${1:placeholder}` — tab stops with placeholder text
//! - `${1|a,b,c|}` — choices
//! - `$TM_FILENAME`, `${TM_FILENAME}` — variables
//! - `${TM_FILENAME:default}` — variables with defaults
//! - `${TM_FILENAME/(.*)/$1/}` — variable transforms
//!
//! Nested placeholders and mirrored tab stops are fully supported.

use crate::error::Result;

pub mod ast;
pub(crate) mod choice;
pub mod escape;
mod tokenize;
pub(crate) mod transform;
pub(crate) mod validation;

pub use ast::{Element, Snippet, Transform};

impl Snippet {
    /// Parse a snippet string into a structured representation.
    ///
    /// # Errors
    ///
    /// Returns [`crate::Error`] variants for malformed snippet syntax.
    pub fn parse(input: &str) -> Result<Self> {
        let parser = tokenize::Parser::new(input);
        let elements = parser.parse()?;
        let snippet = Self::new(elements);
        validation::validate(&snippet)?;
        Ok(snippet)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn text(s: &str) -> Element {
        Element::Text(s.into())
    }

    #[test]
    fn test_plain_text() {
        let s = Snippet::parse("hello world").unwrap();
        assert_eq!(s.elements, vec![text("hello world")]);
    }

    #[test]
    fn test_simple_tab_stop() {
        let s = Snippet::parse("foo$1bar").unwrap();
        assert_eq!(s.elements.len(), 3);
        assert!(matches!(&s.elements[1], Element::TabStop { id: 1, .. }));
    }

    #[test]
    fn test_tab_stop_with_placeholder() {
        let s = Snippet::parse("${1:placeholder}").unwrap();
        assert_eq!(s.elements.len(), 1);
        if let Element::TabStop { id, placeholder } = &s.elements[0] {
            assert_eq!(*id, 1);
            assert_eq!(*placeholder, vec![text("placeholder")]);
        } else {
            panic!("expected TabStop");
        }
    }

    #[test]
    fn test_choice() {
        let s = Snippet::parse("${1|a,b,c|}").unwrap();
        if let Element::Choice { id, options } = &s.elements[0] {
            assert_eq!(*id, 1);
            assert_eq!(
                options,
                &vec!["a".to_string(), "b".to_string(), "c".to_string()]
            );
        } else {
            panic!("expected Choice");
        }
    }

    #[test]
    fn test_empty_choice_error() {
        assert!(matches!(
            Snippet::parse("${1||}"),
            Err(crate::Error::EmptyChoice(_))
        ));
    }

    #[test]
    fn test_variable() {
        let s = Snippet::parse("$TM_FILENAME").unwrap();
        if let Element::Variable {
            name,
            default,
            transform,
        } = &s.elements[0]
        {
            assert_eq!(name, "TM_FILENAME");
            assert!(default.is_none());
            assert!(transform.is_none());
        } else {
            panic!("expected Variable");
        }
    }

    #[test]
    fn test_variable_with_default() {
        let s = Snippet::parse("${TM_FILENAME:untitled}").unwrap();
        if let Element::Variable {
            name,
            default,
            transform,
        } = &s.elements[0]
        {
            assert_eq!(name, "TM_FILENAME");
            assert_eq!(default.as_ref().unwrap(), &vec![text("untitled")]);
            assert!(transform.is_none());
        } else {
            panic!("expected Variable");
        }
    }

    #[test]
    fn test_nested_placeholder() {
        let s = Snippet::parse("${1:foo ${2:bar}}").unwrap();
        if let Element::TabStop { id, placeholder } = &s.elements[0] {
            assert_eq!(*id, 1);
            assert_eq!(placeholder.len(), 2);
            assert_eq!(placeholder[0], text("foo "));
            assert!(matches!(&placeholder[1], Element::TabStop { id: 2, .. }));
        } else {
            panic!("expected TabStop");
        }
    }

    #[test]
    fn test_escaped_dollar() {
        let s = Snippet::parse("price: \\$5").unwrap();
        assert_eq!(s.elements, vec![text("price: $5")]);
    }

    #[test]
    fn test_transform() {
        let s = Snippet::parse("${TM_FILENAME/(.*)/$1/}").unwrap();
        if let Element::Variable {
            transform: Some(t), ..
        } = &s.elements[0]
        {
            assert_eq!(t.regex, "(.*)");
            assert_eq!(t.replacement, "$1");
            assert_eq!(t.options, "");
        } else {
            panic!("expected Variable with transform");
        }
    }

    #[test]
    fn test_zero_tab_stop() {
        let s = Snippet::parse("$0").unwrap();
        if let Element::TabStop { id: 0, .. } = &s.elements[0] {
            // ok
        } else {
            panic!("expected tab stop 0");
        }
    }

    #[test]
    fn test_unexpected_eof() {
        assert!(matches!(
            Snippet::parse("${1:foo"),
            Err(crate::Error::UnexpectedEof(_))
        ));
    }

    #[test]
    fn test_empty_string() {
        let s = Snippet::parse("").unwrap();
        assert!(s.elements.is_empty());
    }

    #[test]
    fn test_dollar_only() {
        assert!(matches!(
            Snippet::parse("$"),
            Err(crate::Error::InvalidSyntax(_, _))
        ));
    }

    #[test]
    fn test_empty_braces() {
        assert!(matches!(
            Snippet::parse("${}"),
            Err(crate::Error::InvalidSyntax(_, _))
        ));
    }

    #[test]
    fn test_invalid_character_after_dollar() {
        assert!(matches!(
            Snippet::parse("$@"),
            Err(crate::Error::InvalidSyntax(_, _))
        ));
    }

    #[test]
    fn test_closing_brace_is_plain_text_outside_construct() {
        let s = Snippet::parse("foo } bar").unwrap();
        assert_eq!(s.elements, vec![text("foo } bar")]);
    }

    #[test]
    fn test_large_tab_stop_number() {
        let s = Snippet::parse("$4294967295").unwrap();
        assert!(matches!(
            &s.elements[0],
            Element::TabStop { id: 4294967295, .. }
        ));
    }

    #[test]
    fn test_tab_stop_overflow_rejected() {
        assert!(matches!(
            Snippet::parse("$4294967296"),
            Err(crate::Error::InvalidTabStop(_, _))
        ));
    }

    #[test]
    fn test_zero_placeholder() {
        let s = Snippet::parse("${0:final}").unwrap();
        if let Element::TabStop { id, placeholder } = &s.elements[0] {
            assert_eq!(*id, 0);
            assert_eq!(*placeholder, vec![text("final")]);
        } else {
            panic!("expected TabStop");
        }
    }

    #[test]
    fn test_choice_single_option() {
        let s = Snippet::parse("${1|only|}").unwrap();
        if let Element::Choice { id, options } = &s.elements[0] {
            assert_eq!(*id, 1);
            assert_eq!(options, &vec!["only".to_string()]);
        } else {
            panic!("expected Choice");
        }
    }

    #[test]
    fn test_choice_escaped_pipe() {
        let s = Snippet::parse("${1|a\\|b,c|}").unwrap();
        if let Element::Choice { options, .. } = &s.elements[0] {
            assert_eq!(options, &vec!["a|b".to_string(), "c".to_string()]);
        } else {
            panic!("expected Choice");
        }
    }

    #[test]
    fn test_choice_missing_closing_brace() {
        assert!(matches!(
            Snippet::parse("${1|a,b"),
            Err(crate::Error::UnexpectedEof(_))
        ));
    }

    #[test]
    fn test_choice_not_closed_by_brace() {
        assert!(matches!(
            Snippet::parse("${1|a,b}"),
            Err(crate::Error::UnexpectedEof(_))
        ));
    }

    #[test]
    fn test_variable_transform_empty_replacement() {
        let s = Snippet::parse("${TM_FILENAME/foo//}").unwrap();
        if let Element::Variable {
            transform: Some(t), ..
        } = &s.elements[0]
        {
            assert_eq!(t.regex, "foo");
            assert_eq!(t.replacement, "");
            assert_eq!(t.options, "");
        } else {
            panic!("expected Variable with transform");
        }
    }

    #[test]
    fn test_variable_transform_with_options() {
        let s = Snippet::parse("${TM_FILENAME/a/b/gi}").unwrap();
        if let Element::Variable {
            transform: Some(t), ..
        } = &s.elements[0]
        {
            assert_eq!(t.regex, "a");
            assert_eq!(t.replacement, "b");
            assert_eq!(t.options, "gi");
        } else {
            panic!("expected Variable with transform");
        }
    }

    #[test]
    fn test_variable_transform_escaped_slash() {
        let s = Snippet::parse("${TM_FILENAME/\\//\\//g}").unwrap();
        if let Element::Variable {
            transform: Some(t), ..
        } = &s.elements[0]
        {
            assert_eq!(t.regex, "/");
            assert_eq!(t.replacement, "/");
            assert_eq!(t.options, "g");
        } else {
            panic!("expected Variable with transform");
        }
    }

    #[test]
    fn test_multiple_tab_stops() {
        let s = Snippet::parse("$1 $2 $3").unwrap();
        assert_eq!(s.elements.len(), 5);
        assert!(matches!(&s.elements[0], Element::TabStop { id: 1, .. }));
        assert!(matches!(&s.elements[2], Element::TabStop { id: 2, .. }));
        assert!(matches!(&s.elements[4], Element::TabStop { id: 3, .. }));
    }

    #[test]
    fn test_adjacent_tab_stops() {
        let s = Snippet::parse("$1$2").unwrap();
        assert_eq!(s.elements.len(), 2);
    }

    #[test]
    fn test_escaped_backslash() {
        // Two backslashes collapse to one; the following '}' is plain text.
        let s = Snippet::parse("path: \\\\\\}").unwrap();
        assert_eq!(s.elements, vec![text("path: \\}")]);
    }

    #[test]
    fn test_escaped_brace_in_text() {
        let s = Snippet::parse("\\}").unwrap();
        assert_eq!(s.elements, vec![text("}")]);
    }

    #[test]
    fn test_backslash_before_non_special_preserved() {
        let s = Snippet::parse("\\a").unwrap();
        assert_eq!(s.elements, vec![text("\\a")]);
    }

    #[test]
    fn test_invalid_syntax_after_tab_stop() {
        assert!(matches!(
            Snippet::parse("${1@}"),
            Err(crate::Error::InvalidSyntax(_, _))
        ));
    }

    #[test]
    fn test_default_with_nested_variable() {
        let s = Snippet::parse("${TM_FILENAME:${TM_LINE_INDEX:0}}").unwrap();
        if let Element::Variable {
            default: Some(def), ..
        } = &s.elements[0]
        {
            assert_eq!(def.len(), 1);
            assert!(matches!(&def[0], Element::Variable { name, .. } if name == "TM_LINE_INDEX"));
        } else {
            panic!("expected Variable with default");
        }
    }

    #[test]
    fn test_placeholder_with_choice() {
        let s = Snippet::parse("${1:${2|a,b|}}").unwrap();
        if let Element::TabStop { id: 1, placeholder } = &s.elements[0] {
            assert_eq!(placeholder.len(), 1);
            assert!(matches!(&placeholder[0], Element::Choice { id: 2, .. }));
        } else {
            panic!("expected TabStop");
        }
    }

    #[test]
    fn test_mirrored_tab_stop_parse() {
        let s = Snippet::parse("${1:foo} $1").unwrap();
        assert_eq!(s.elements.len(), 3);
        assert!(matches!(&s.elements[0], Element::TabStop { id: 1, .. }));
        assert_eq!(s.elements[1], text(" "));
        assert!(matches!(&s.elements[2], Element::TabStop { id: 1, .. }));
    }

    #[test]
    fn test_braced_variable_without_default() {
        let s = Snippet::parse("${TM_FILENAME}").unwrap();
        assert!(matches!(
            &s.elements[0],
            Element::Variable {
                name,
                default: None,
                transform: None,
            } if name == "TM_FILENAME"
        ));
    }

    #[test]
    fn test_leading_zero_tab_stop() {
        let s = Snippet::parse("$01").unwrap();
        assert!(matches!(&s.elements[0], Element::TabStop { id: 1, .. }));
    }

    #[test]
    fn test_newline_in_text() {
        let s = Snippet::parse("line1\nline2").unwrap();
        assert_eq!(s.elements, vec![text("line1\nline2")]);
    }

    #[test]
    fn test_unicode_in_text() {
        let s = Snippet::parse("héllo 世界").unwrap();
        assert_eq!(s.elements, vec![text("héllo 世界")]);
    }

    #[test]
    fn test_parse_never_panics_on_arbitrary_input() {
        // Regression guard: random strings must not panic.
        let inputs = [
            "${${${",
            "$1$2$3$",
            "\\\\\\\\$",
            "${TM_X:/$/$/$/$}",
            "${1|||}",
        ];
        for input in &inputs {
            let _ = Snippet::parse(input);
        }
    }
}
