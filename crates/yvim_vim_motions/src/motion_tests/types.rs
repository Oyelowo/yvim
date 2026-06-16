#![allow(non_snake_case)]
use crate::types::*;
use quickcheck::quickcheck;

#[test]
fn motion_range_derives_work() {
    let a = MotionRange {
        start_line: 0,
        start_col: 0,
        end_line: 0,
        end_col: 1,
        inclusive: true,
        linewise: false,
    };
    let b = a;
    assert_eq!(a, b);
    assert!(!a.linewise);
}

#[test]
fn char_class_variants() {
    assert_eq!(CharClass::Word, CharClass::Word);
    assert_ne!(CharClass::Whitespace, CharClass::Punctuation);
}

#[test]
fn classify_whitespace() {
    for c in [' ', '\t', '\n', '\r', '\u{00A0}'] {
        assert_eq!(classify_char(c), CharClass::Whitespace, "{c:?}");
    }
}

#[test]
fn classify_word_chars() {
    for c in ['a', 'Z', '0', '9', '_'] {
        assert_eq!(classify_char(c), CharClass::Word, "{c:?}");
    }
}

#[test]
fn classify_punctuation() {
    for c in ['!', '@', '#', '$', '%', '.', ','] {
        assert_eq!(classify_char(c), CharClass::Punctuation, "{c:?}");
    }
}

#[test]
fn grapheme_count_matches_unicode_segmentation() {
    assert_eq!(grapheme_count(""), 0);
    assert_eq!(grapheme_count("abc"), 3);
    assert_eq!(grapheme_count("caf\u{0301}e"), 4);
}

#[test]
fn grapheme_col_to_byte_roundtrip() {
    let text = "αβγδ";
    for col in 0..=grapheme_count(text) {
        let byte = grapheme_col_to_byte(text, col);
        let back = byte_to_grapheme_col(text, byte);
        assert_eq!(back, col, "col {col} -> byte {byte} -> col {back}");
    }
}

#[test]
fn grapheme_at_bounds() {
    assert_eq!(grapheme_at("abc", 0), Some("a"));
    assert_eq!(grapheme_at("abc", 2), Some("c"));
    assert_eq!(grapheme_at("abc", 3), None);
    assert_eq!(grapheme_at("", 0), None);
}

#[test]
fn byte_to_grapheme_col_clamps_out_of_range() {
    let text = "hi";
    assert_eq!(byte_to_grapheme_col(text, 100), grapheme_count(text));
}

#[test]
fn grapheme_col_to_byte_past_end_is_len() {
    let text = "hi";
    assert_eq!(grapheme_col_to_byte(text, 100), text.len());
}

#[test]
fn prop_grapheme_count_leq_char_count() {
    fn prop(s: String) -> bool {
        grapheme_count(&s) <= s.chars().count()
    }
    quickcheck(prop as fn(String) -> bool);
}

#[test]
fn prop_grapheme_col_to_byte_in_bounds() {
    fn prop(s: String, col: usize) -> bool {
        let byte = grapheme_col_to_byte(&s, col);
        byte <= s.len()
    }
    quickcheck(prop as fn(String, usize) -> bool);
}

#[test]
fn prop_byte_to_grapheme_col_in_bounds() {
    fn prop(s: String, byte: usize) -> bool {
        byte_to_grapheme_col(&s, byte) <= grapheme_count(&s)
    }
    quickcheck(prop as fn(String, usize) -> bool);
}

#[test]
fn prop_grapheme_at_iff_in_range() {
    fn prop(s: String, col: usize) -> bool {
        let in_range = col < grapheme_count(&s);
        grapheme_at(&s, col).is_some() == in_range
    }
    quickcheck(prop as fn(String, usize) -> bool);
}

#[test]
fn prop_roundtrip_grapheme_byte_conversion() {
    fn prop(s: String) -> bool {
        let count = grapheme_count(&s);
        (0..=count)
            .map(|col| {
                let byte = grapheme_col_to_byte(&s, col);
                byte_to_grapheme_col(&s, byte) == col
            })
            .all(|x| x)
    }
    quickcheck(prop as fn(String) -> bool);
}
