use super::Parser;
use crate::parser::ast::Element;

fn parse(input: &str) -> Vec<Element> {
    Parser::new(input).parse().unwrap()
}

fn text(s: &str) -> Element {
    Element::Text(s.into())
}

#[test]
fn escaped_dollar_in_placeholder() {
    let elements = parse("${1:price \\$5}");
    assert_eq!(
        elements,
        vec![Element::TabStop {
            id: 1,
            placeholder: vec![text("price $5")],
        }]
    );
}

#[test]
fn escaped_backslash_before_dollar() {
    // Two backslashes = literal backslash, so $ is a real tab stop.
    let elements = parse("${1:a\\\\$2}");
    assert_eq!(elements.len(), 1);
    if let Element::TabStop { placeholder, .. } = &elements[0] {
        assert_eq!(placeholder.len(), 2);
        assert_eq!(placeholder[0], text("a\\"));
        assert!(matches!(&placeholder[1], Element::TabStop { id: 2, .. }));
    } else {
        panic!("expected TabStop");
    }
}

#[test]
fn escaped_brace_in_placeholder() {
    let elements = parse("${1:foo \\} bar}");
    assert_eq!(
        elements,
        vec![Element::TabStop {
            id: 1,
            placeholder: vec![text("foo } bar")],
        }]
    );
}

#[test]
fn choice_with_escaped_separator() {
    let elements = parse("${1|a\\,b,c|}");
    if let Element::Choice { options, .. } = &elements[0] {
        assert_eq!(options, &vec!["a,b".to_string(), "c".to_string()]);
    } else {
        panic!("expected Choice");
    }
}

#[test]
fn tab_stop_transform_rejected() {
    let result = Parser::new("${1/(.*)/$1/}").parse();
    assert!(matches!(result, Err(crate::Error::InvalidSyntax(_, _))));
}

#[test]
fn escaped_pipe_in_choice() {
    let elements = parse("${1|a\\|b|}");
    if let Element::Choice { options, .. } = &elements[0] {
        assert_eq!(options, &vec!["a|b".to_string()]);
    } else {
        panic!("expected Choice");
    }
}

#[test]
fn choice_with_two_escaped_commas() {
    let elements = parse("${1|a\\,b\\,c,d|}");
    if let Element::Choice { options, .. } = &elements[0] {
        assert_eq!(options, &vec!["a,b,c".to_string(), "d".to_string()]);
    } else {
        panic!("expected Choice");
    }
}

#[test]
fn choice_empty_error_position() {
    let result = Parser::new("${1||}").parse();
    assert!(matches!(result, Err(crate::Error::EmptyChoice(pos)) if pos > 0));
}

#[test]
fn transform_escaped_chars() {
    let elements = parse("${TM_FILENAME/a\\/b/c\\/d/e\\/f}");
    if let Element::Variable {
        transform: Some(t), ..
    } = &elements[0]
    {
        assert_eq!(t.regex, "a/b");
        assert_eq!(t.replacement, "c/d");
        // Only '}' and '\\' are unescaped when parsing the options segment.
        assert_eq!(t.options, "e\\/f");
    } else {
        panic!("expected Variable with transform");
    }
}

#[test]
fn empty_input() {
    let elements = parse("");
    assert!(elements.is_empty());
}

#[test]
fn text_with_only_backslash() {
    let elements = parse("\\");
    assert_eq!(elements, vec![text("\\")]);
}

#[test]
fn dollar_at_end() {
    let result = Parser::new("foo$").parse();
    assert!(matches!(result, Err(crate::Error::InvalidSyntax(_, _))));
}

#[test]
fn brace_with_invalid_char() {
    let result = Parser::new("${@}").parse();
    assert!(matches!(result, Err(crate::Error::InvalidSyntax(_, _))));
}

#[test]
fn unclosed_brace_after_number() {
    let result = Parser::new("${1").parse();
    assert!(matches!(result, Err(crate::Error::InvalidSyntax(_, _))));
}

#[test]
fn unclosed_brace_after_variable() {
    let result = Parser::new("${TM_FILENAME").parse();
    assert!(matches!(result, Err(crate::Error::InvalidSyntax(_, _))));
}

#[test]
fn escaped_dollar_at_end_of_placeholder() {
    let elements = parse("${1:price \\$}");
    if let Element::TabStop { placeholder, .. } = &elements[0] {
        assert_eq!(placeholder, &vec![text("price $")]);
    } else {
        panic!("expected TabStop");
    }
}

#[test]
fn variable_with_underscore_prefix() {
    let elements = parse("$_FOO");
    if let Element::Variable { name, .. } = &elements[0] {
        assert_eq!(name, "_FOO");
    } else {
        panic!("expected Variable");
    }
}

#[test]
fn number_then_text() {
    let elements = parse("$1foo");
    assert_eq!(elements.len(), 2);
    assert!(matches!(&elements[0], Element::TabStop { id: 1, .. }));
    assert_eq!(elements[1], text("foo"));
}
