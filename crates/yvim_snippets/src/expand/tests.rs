use super::*;
use crate::parser::Snippet;

fn empty_resolver(_name: &str) -> Option<String> {
    None
}

fn simple_resolver(name: &str) -> Option<String> {
    match name {
        "TM_FILENAME" => Some("test.rs".into()),
        "TM_LINE_INDEX" => Some("42".into()),
        _ => None,
    }
}

#[test]
fn test_expand_plain_text() {
    let snippet = Snippet::parse("hello").unwrap();
    let expanded = ExpandedSnippet::expand(&snippet, &empty_resolver).unwrap();
    assert_eq!(expanded.text, "hello");
    assert!(expanded.tab_stops.is_empty());
}

#[test]
fn test_expand_tab_stop() {
    let snippet = Snippet::parse("$1").unwrap();
    let expanded = ExpandedSnippet::expand(&snippet, &empty_resolver).unwrap();
    assert_eq!(expanded.text, "1");
    assert_eq!(expanded.tab_stops.len(), 1);
    assert_eq!(expanded.tab_stops[0].id, 1);
    assert_eq!(expanded.tab_stops[0].placeholder, "1");
}

#[test]
fn test_expand_tab_stop_with_placeholder() {
    let snippet = Snippet::parse("fn ${1:name}() {}").unwrap();
    let expanded = ExpandedSnippet::expand(&snippet, &empty_resolver).unwrap();
    assert_eq!(expanded.text, "fn name() {}");
    assert_eq!(expanded.tab_stops[0].id, 1);
    assert_eq!(expanded.tab_stops[0].start, 3);
    assert_eq!(expanded.tab_stops[0].end, 7);
}

#[test]
fn test_expand_variable() {
    let snippet = Snippet::parse("file: $TM_FILENAME").unwrap();
    let expanded = ExpandedSnippet::expand(&snippet, &simple_resolver).unwrap();
    assert_eq!(expanded.text, "file: test.rs");
}

#[test]
fn test_expand_variable_with_default() {
    let snippet = Snippet::parse("${TM_FILENAME:default}").unwrap();
    let expanded = ExpandedSnippet::expand(&snippet, &empty_resolver).unwrap();
    assert_eq!(expanded.text, "default");
}

#[test]
fn test_expand_choice() {
    let snippet = Snippet::parse("${1|public,private|}").unwrap();
    let expanded = ExpandedSnippet::expand(&snippet, &empty_resolver).unwrap();
    assert_eq!(expanded.text, "public");
    assert_eq!(expanded.tab_stops[0].id, 1);
    assert_eq!(expanded.tab_stops[0].placeholder, "public");
}

#[test]
fn test_expand_zero_tab_stop_last() {
    let snippet = Snippet::parse("$1 $0").unwrap();
    let expanded = ExpandedSnippet::expand(&snippet, &empty_resolver).unwrap();
    assert_eq!(expanded.tab_stops.len(), 2);
    assert_eq!(expanded.tab_stops[0].id, 1);
    assert_eq!(expanded.tab_stops[1].id, 0);
}

#[test]
fn test_transform() {
    let snippet = Snippet::parse("${TM_FILENAME/\\..*//}").unwrap();
    let expanded = ExpandedSnippet::expand(&snippet, &simple_resolver).unwrap();
    assert_eq!(expanded.text, "test");
}

#[test]
fn test_transform_global() {
    let snippet = Snippet::parse("${TM_FILENAME/a/X/g}").unwrap();
    let resolver = |_name: &str| -> Option<String> { Some("banana".into()) };
    let expanded = ExpandedSnippet::expand(&snippet, &resolver).unwrap();
    assert_eq!(expanded.text, "bXnXnX");
}

#[test]
fn test_nested_placeholder() {
    let snippet = Snippet::parse("${1:foo ${2:bar}}").unwrap();
    let expanded = ExpandedSnippet::expand(&snippet, &empty_resolver).unwrap();
    assert_eq!(expanded.text, "foo bar");
    assert_eq!(expanded.tab_stops.len(), 2);
    assert_eq!(expanded.tab_stops[0].id, 1);
    assert_eq!(expanded.tab_stops[0].placeholder, "foo bar");
    assert_eq!(expanded.tab_stops[1].id, 2);
    assert_eq!(expanded.tab_stops[1].placeholder, "bar");
}

#[test]
fn test_parse_and_expand() {
    let expanded = ExpandedSnippet::parse_and_expand("$1", &empty_resolver).unwrap();
    assert_eq!(expanded.text, "1");
}

#[test]
fn test_invalid_regex_in_transform() {
    let snippet = Snippet::parse("${TM_FILENAME/[/X/}").unwrap();
    let result = ExpandedSnippet::expand(&snippet, &simple_resolver);
    assert!(matches!(result, Err(Error::InvalidRegex(_))));
}

#[test]
fn test_mirrored_tab_stops() {
    let snippet = Snippet::parse("${1:foo} ${1:bar}").unwrap();
    let expanded = ExpandedSnippet::expand(&snippet, &empty_resolver).unwrap();
    assert_eq!(expanded.text, "foo bar");
    assert_eq!(expanded.tab_stops.len(), 2);
    assert_eq!(expanded.tab_stops[0].id, 1);
    assert_eq!(expanded.tab_stops[0].placeholder, "foo");
    assert_eq!(expanded.tab_stops[1].id, 1);
    assert_eq!(expanded.tab_stops[1].placeholder, "bar");
}

#[test]
fn test_mirrored_tab_stop_with_nested_placeholder() {
    let snippet = Snippet::parse("${1:foo ${2:bar}} ${1:baz}").unwrap();
    let expanded = ExpandedSnippet::expand(&snippet, &empty_resolver).unwrap();
    assert_eq!(expanded.text, "foo bar baz");
    assert_eq!(expanded.tab_stops.len(), 3);
    // Sorting groups mirrored tab stops by id, preserving document order.
    assert_eq!(expanded.tab_stops[0].id, 1);
    assert_eq!(expanded.tab_stops[0].placeholder, "foo bar");
    assert_eq!(expanded.tab_stops[1].id, 1);
    assert_eq!(expanded.tab_stops[1].placeholder, "baz");
    assert_eq!(expanded.tab_stops[2].id, 2);
}

#[test]
fn test_empty_snippet() {
    let snippet = Snippet::parse("").unwrap();
    let expanded = ExpandedSnippet::expand(&snippet, &empty_resolver).unwrap();
    assert_eq!(expanded.text, "");
    assert!(expanded.tab_stops.is_empty());
}

#[test]
fn test_zero_as_final_only() {
    let snippet = Snippet::parse("$1$0").unwrap();
    let expanded = ExpandedSnippet::expand(&snippet, &empty_resolver).unwrap();
    assert_eq!(expanded.tab_stops[0].id, 1);
    assert_eq!(expanded.tab_stops[1].id, 0);
}

#[test]
fn test_expand_escaped_dollar() {
    let snippet = Snippet::parse("price: \\$5").unwrap();
    let expanded = ExpandedSnippet::expand(&snippet, &empty_resolver).unwrap();
    assert_eq!(expanded.text, "price: $5");
}

#[test]
fn test_expand_variable_no_default_unresolved() {
    let snippet = Snippet::parse("$TM_MISSING").unwrap();
    let expanded = ExpandedSnippet::expand(&snippet, &empty_resolver).unwrap();
    assert_eq!(expanded.text, "${TM_MISSING}");
}

#[test]
fn test_expand_braced_variable_no_default_unresolved() {
    let snippet = Snippet::parse("${TM_MISSING}").unwrap();
    let expanded = ExpandedSnippet::expand(&snippet, &empty_resolver).unwrap();
    assert_eq!(expanded.text, "${TM_MISSING}");
}

#[test]
fn test_expand_variable_default_with_nested_tab_stop() {
    let snippet = Snippet::parse("${TM_X:${1:default}}").unwrap();
    let expanded = ExpandedSnippet::expand(&snippet, &empty_resolver).unwrap();
    assert_eq!(expanded.text, "default");
    assert_eq!(expanded.tab_stops.len(), 1);
    assert_eq!(expanded.tab_stops[0].id, 1);
}

#[test]
fn test_expand_variable_default_with_variable() {
    let snippet = Snippet::parse("${TM_MISSING:${TM_FILENAME:fallback}}").unwrap();
    let expanded = ExpandedSnippet::expand(&snippet, &simple_resolver).unwrap();
    assert_eq!(expanded.text, "test.rs");
}

#[test]
fn test_expand_choice_uses_first_option() {
    let snippet = Snippet::parse("${1|public,protected,private|}").unwrap();
    let expanded = ExpandedSnippet::expand(&snippet, &empty_resolver).unwrap();
    assert_eq!(expanded.text, "public");
    assert_eq!(expanded.tab_stops[0].placeholder, "public");
}

#[test]
fn test_expand_transform_no_match() {
    let snippet = Snippet::parse("${TM_FILENAME/x/y/}").unwrap();
    let expanded = ExpandedSnippet::expand(&snippet, &simple_resolver).unwrap();
    assert_eq!(expanded.text, "test.rs");
}

#[test]
fn test_expand_transform_capture_groups() {
    let snippet = Snippet::parse("${TM_FILENAME/(.*)\\.(.*)/$2:$1/}").unwrap();
    let expanded = ExpandedSnippet::expand(&snippet, &simple_resolver).unwrap();
    assert_eq!(expanded.text, "rs:test");
}

#[test]
fn test_expand_transform_braced_capture_group() {
    let snippet = Snippet::parse("${TM_FILENAME/(.*)\\.(.*)/${2}_${1}/}").unwrap();
    let expanded = ExpandedSnippet::expand(&snippet, &simple_resolver).unwrap();
    assert_eq!(expanded.text, "rs_test");
}

#[test]
fn test_expand_transform_case_insensitive_flag_passes_through() {
    // The options string is passed to the regex engine; 'i' makes it case-insensitive.
    let snippet = Snippet::parse("${TM_FILENAME/TEST/X/i}").unwrap();
    let expanded = ExpandedSnippet::expand(&snippet, &simple_resolver).unwrap();
    assert_eq!(expanded.text, "X.rs");
}

#[test]
fn test_expand_transform_escaped_replacement() {
    // $$ in a regex replacement produces a literal $.
    let snippet = Snippet::parse("${TM_FILENAME/(.*)/$$1/}").unwrap();
    let expanded = ExpandedSnippet::expand(&snippet, &simple_resolver).unwrap();
    assert_eq!(expanded.text, "$1");
}

#[test]
fn test_unescape_replacement_braced_groups() {
    // Braced references must stay braced so the regex engine does not treat
    // the following underscore as part of a capture name.
    assert_eq!(unescape_replacement("${2}_${1}"), "${2}_${1}");
}

#[test]
fn test_unescape_replacement_plain_groups() {
    assert_eq!(unescape_replacement("$2_$1"), "$2_$1");
}

#[test]
fn test_unescape_replacement_escaped_dollar() {
    // The regex engine itself interprets $$ as a literal $.
    assert_eq!(unescape_replacement("$$1"), "$$1");
}

#[test]
fn test_expand_all_variables_resolved() {
    let resolver = |name: &str| -> Option<String> {
        match name {
            "TM_FILENAME" => Some("file.rs".into()),
            "TM_LINE_INDEX" => Some("7".into()),
            _ => None,
        }
    };
    let snippet = Snippet::parse("$TM_FILENAME:$TM_LINE_INDEX").unwrap();
    let expanded = ExpandedSnippet::expand(&snippet, &resolver).unwrap();
    assert_eq!(expanded.text, "file.rs:7");
}

#[test]
fn test_expand_resolver_returning_empty() {
    let resolver = |_name: &str| -> Option<String> { Some("".into()) };
    let snippet = Snippet::parse("[$TM_FILENAME]").unwrap();
    let expanded = ExpandedSnippet::expand(&snippet, &resolver).unwrap();
    assert_eq!(expanded.text, "[]");
}

#[test]
fn test_expand_placeholder_with_choice() {
    let snippet = Snippet::parse("${1:${2|a,b|}}").unwrap();
    let expanded = ExpandedSnippet::expand(&snippet, &empty_resolver).unwrap();
    assert_eq!(expanded.text, "a");
    assert_eq!(expanded.tab_stops.len(), 2);
    assert_eq!(expanded.tab_stops[0].id, 1);
    assert_eq!(expanded.tab_stops[0].placeholder, "a");
    assert_eq!(expanded.tab_stops[1].id, 2);
}

#[test]
fn test_expand_zero_placeholder() {
    let snippet = Snippet::parse("${0:final}").unwrap();
    let expanded = ExpandedSnippet::expand(&snippet, &empty_resolver).unwrap();
    assert_eq!(expanded.text, "final");
    assert_eq!(expanded.tab_stops.len(), 1);
    assert_eq!(expanded.tab_stops[0].id, 0);
}

#[test]
fn test_expand_tab_stop_ordering() {
    let snippet = Snippet::parse("$3 $1 $2").unwrap();
    let expanded = ExpandedSnippet::expand(&snippet, &empty_resolver).unwrap();
    assert_eq!(expanded.tab_stops[0].id, 1);
    assert_eq!(expanded.tab_stops[1].id, 2);
    assert_eq!(expanded.tab_stops[2].id, 3);
}

#[test]
fn test_expand_nested_variable_in_placeholder() {
    let snippet = Snippet::parse("${1:${TM_FILENAME:default}}").unwrap();
    let expanded = ExpandedSnippet::expand(&snippet, &simple_resolver).unwrap();
    assert_eq!(expanded.text, "test.rs");
    assert_eq!(expanded.tab_stops[0].placeholder, "test.rs");
}

#[test]
fn test_expand_mirrored_with_variable() {
    let snippet = Snippet::parse("${1:$TM_FILENAME} $1").unwrap();
    let expanded = ExpandedSnippet::expand(&snippet, &simple_resolver).unwrap();
    // The second $1 is a simple mirrored tab stop; its placeholder is the
    // literal tab stop number, not the resolved variable.
    assert_eq!(expanded.text, "test.rs 1");
    assert_eq!(expanded.tab_stops.len(), 2);
    assert_eq!(expanded.tab_stops[0].id, 1);
    assert_eq!(expanded.tab_stops[0].placeholder, "test.rs");
    assert_eq!(expanded.tab_stops[1].id, 1);
    assert_eq!(expanded.tab_stops[1].placeholder, "1");
}

#[test]
fn test_expand_choice_with_special_chars() {
    let snippet = Snippet::parse("${1|a\\,b,c|}").unwrap();
    let expanded = ExpandedSnippet::expand(&snippet, &empty_resolver).unwrap();
    assert_eq!(expanded.text, "a,b");
}

#[test]
fn test_tab_stop_ranges_are_valid() {
    let snippet = Snippet::parse("fn ${1:name}() -> ${2:u32} { $0 }").unwrap();
    let expanded = ExpandedSnippet::expand(&snippet, &empty_resolver).unwrap();
    let text_len = expanded.text.len();
    for ts in &expanded.tab_stops {
        assert!(ts.start <= ts.end);
        assert!(ts.end <= text_len);
        assert_eq!(&expanded.text[ts.start..ts.end], ts.placeholder);
    }
}

#[test]
fn test_multiple_zero_tab_stops_sorted_consistently() {
    let snippet = Snippet::parse("$0$0").unwrap();
    let expanded = ExpandedSnippet::expand(&snippet, &empty_resolver).unwrap();
    assert_eq!(expanded.tab_stops.len(), 2);
    assert_eq!(expanded.tab_stops[0].id, 0);
    assert_eq!(expanded.tab_stops[1].id, 0);
    assert!(expanded.tab_stops[0].start < expanded.tab_stops[1].start);
}

#[test]
fn test_mirrored_zero_tab_stops_sorted_consistently() {
    let snippet = Snippet::parse("${0:first} ${0:second}").unwrap();
    let expanded = ExpandedSnippet::expand(&snippet, &empty_resolver).unwrap();
    assert_eq!(expanded.tab_stops.len(), 2);
    assert_eq!(expanded.tab_stops[0].placeholder, "first");
    assert_eq!(expanded.tab_stops[1].placeholder, "second");
}

#[test]
fn test_expand_variable_transform_applies_to_default() {
    let snippet = Snippet::parse("${TM_MISSING:${TM_FILENAME/(.*)\\..*/$1/}}").unwrap();
    let expanded = ExpandedSnippet::expand(&snippet, &simple_resolver).unwrap();
    assert_eq!(expanded.text, "test");
}

#[test]
fn test_expand_variable_transform_applies_to_unresolved_literal() {
    let snippet = Snippet::parse("${TM_MISSING/(.*)/X/}").unwrap();
    let expanded = ExpandedSnippet::expand(&snippet, &empty_resolver).unwrap();
    assert_eq!(expanded.text, "X");
}

#[test]
fn test_expand_nested_tab_stops_recorded_inside_out() {
    let snippet = Snippet::parse("${1:${2:${3:deep}}}").unwrap();
    let expanded = ExpandedSnippet::expand(&snippet, &empty_resolver).unwrap();
    assert_eq!(expanded.text, "deep");
    assert_eq!(expanded.tab_stops[0].id, 1);
    assert_eq!(expanded.tab_stops[1].id, 2);
    assert_eq!(expanded.tab_stops[2].id, 3);
}

#[test]
fn test_expand_large_tab_stop_number() {
    let snippet = Snippet::parse("$4294967295").unwrap();
    let expanded = ExpandedSnippet::expand(&snippet, &empty_resolver).unwrap();
    assert_eq!(expanded.text, "4294967295");
    assert_eq!(expanded.tab_stops[0].id, 4_294_967_295);
}

// Property tests using quickcheck.

#[test]
fn prop_text_without_dollar_round_trips() {
    fn prop(raw: String) -> quickcheck::TestResult {
        if raw.is_empty() {
            return quickcheck::TestResult::discard();
        }
        let safe: String = raw
            .chars()
            .map(|c| match c {
                '$' | '\\' | '}' => 'x',
                _ => c,
            })
            .collect();
        let snippet = Snippet::parse(&safe).unwrap();
        if snippet.elements.len() != 1 {
            return quickcheck::TestResult::failed();
        }
        let expanded = ExpandedSnippet::expand(&snippet, &empty_resolver).unwrap();
        let ok = expanded.text == safe && expanded.tab_stops.is_empty();
        quickcheck::TestResult::from_bool(ok)
    }
    quickcheck::quickcheck(prop as fn(String) -> quickcheck::TestResult);
}

#[test]
fn prop_parse_never_panics() {
    fn prop(s: String) -> bool {
        let _ = ExpandedSnippet::parse_and_expand(&s, &empty_resolver);
        true
    }
    quickcheck::quickcheck(prop as fn(String) -> bool);
}

#[test]
fn prop_tab_stop_ranges_are_within_bounds() {
    fn prop(s: String) -> quickcheck::TestResult {
        let expanded = match ExpandedSnippet::parse_and_expand(&s, &empty_resolver) {
            Ok(e) => e,
            Err(_) => return quickcheck::TestResult::discard(),
        };
        let len = expanded.text.len();
        let ok = expanded
            .tab_stops
            .iter()
            .all(|ts| ts.start <= ts.end && ts.end <= len);
        quickcheck::TestResult::from_bool(ok)
    }
    quickcheck::quickcheck(prop as fn(String) -> quickcheck::TestResult);
}

#[test]
fn prop_escape_unescape_roundtrip() {
    fn prop(s: String) -> bool {
        let escaped = s
            .replace('\\', "\\\\")
            .replace('$', "\\$")
            .replace('}', "\\}");
        let snippet = Snippet::parse(&escaped).unwrap();
        let expanded = ExpandedSnippet::expand(&snippet, &empty_resolver).unwrap();
        expanded.text == s
    }
    quickcheck::quickcheck(prop as fn(String) -> bool);
}
