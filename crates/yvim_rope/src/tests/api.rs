use crate::Rope;
use std::cmp::Ordering;

#[test]
fn test_api_default_empty() {
    let rope: Rope = Default::default();
    assert!(rope.is_empty());
    assert_eq!(rope.len(), 0);
    assert_eq!(rope.line_count(), 1);
    assert_eq!(rope.to_string(), "");
}

#[test]
fn test_api_display_unicode() {
    let rope = Rope::from_str("héllo 🌍\n日本語");
    assert_eq!(format!("{}", rope), "héllo 🌍\n日本語");
}

#[test]
fn test_api_ord_and_partial_ord() {
    let a = Rope::from_str("abc");
    let b = Rope::from_str("abd");
    let c = Rope::from_str("abc");
    let short = Rope::from_str("ab");

    assert_eq!(a.cmp(&b), Ordering::Less);
    assert_eq!(b.cmp(&a), Ordering::Greater);
    assert_eq!(a.cmp(&c), Ordering::Equal);

    assert_eq!(a.partial_cmp(&b), Some(Ordering::Less));
    assert_eq!(a.partial_cmp(&c), Some(Ordering::Equal));

    assert!(a < b);
    assert!(b > a);
    assert_eq!(a, c);
    assert!(short < a);
}

#[test]
fn test_api_rope_slice_eq_across_types() {
    let rope = Rope::from_str("hello world");
    let slice = rope.slice(0..5);

    assert_eq!(slice, "hello");
    assert_eq!("hello", slice);
    let s: &str = "hello";
    assert_eq!(slice, s);
    assert_eq!(s, slice);
    assert_eq!(slice, Rope::from_str("hello"));
    assert_eq!(Rope::from_str("hello"), slice);
    assert_ne!(slice, "world");
    assert_ne!(slice, Rope::from_str("world"));
}

#[test]
fn test_api_byte_at_unicode() {
    let s = "αβγ";
    let rope = Rope::from_str(s);
    let expected: Vec<u8> = s.bytes().collect();
    for (i, &b) in expected.iter().enumerate() {
        assert_eq!(rope.byte_at(i), Some(b), "byte {i}");
    }
    assert_eq!(rope.byte_at(expected.len()), None);
    assert_eq!(rope.byte_at(expected.len() + 10), None);
}

#[test]
fn test_api_char_at_unicode_out_of_bounds() {
    let s = "héllo 世界";
    let rope = Rope::from_str(s);
    for (i, ch) in s.chars().enumerate() {
        assert_eq!(rope.char_at(i), Some(ch), "char {i}");
    }
    assert_eq!(rope.char_at(rope.len()), None);
    assert_eq!(rope.char_at(usize::MAX), None);
}

#[test]
fn test_api_line_display_width() {
    let rope = Rope::from_str("hello\n日本語\n");
    assert_eq!(rope.line_display_width(0), 5);
    assert_eq!(rope.line_display_width(1), 6);
    assert_eq!(rope.line_display_width(2), 0);
    assert_eq!(Rope::new().line_display_width(0), 0);
    assert_eq!(Rope::new().line_display_width(100), 0);
}

#[test]
fn test_api_remove_first_and_last() {
    let rope = Rope::from_str("abc");
    assert_eq!(rope.remove(0).to_string(), "bc");
    assert_eq!(rope.remove(2).to_string(), "ab");
    assert_eq!(rope.remove(3).to_string(), "abc");
}

#[test]
fn test_api_delete_entire_rope() {
    let rope = Rope::from_str("hello");
    let empty = rope.delete(0..rope.len());
    assert!(empty.is_empty());
    assert_eq!(empty.len(), 0);
    assert_eq!(empty.line_count(), 1);
    assert_eq!(empty.to_string(), "");
}

#[test]
fn test_api_replace_entire_rope() {
    let rope = Rope::from_str("hello");
    let replaced = rope.replace(0..rope.len(), "world");
    assert_eq!(replaced.to_string(), "world");

    let erased = rope.replace(0..rope.len(), "");
    assert!(erased.is_empty());
}

#[test]
fn test_api_insert_at_boundaries() {
    let rope = Rope::from_str("middle");
    assert_eq!(rope.insert(0, "X").to_string(), "Xmiddle");
    assert_eq!(rope.insert(rope.len(), "X").to_string(), "middleX");
    assert_eq!(rope.insert(10, "X").to_string(), "middleX");
}

#[test]
fn test_api_split_at_every_char_index() {
    let s = "αβγδ";
    let rope = Rope::from_str(s);
    for i in 0..=rope.len() {
        let (l, r) = rope.split(i);
        assert_eq!(l.len() + r.len(), rope.len(), "split at {i}");
        assert_eq!(l.to_string() + &r.to_string(), s, "split at {i}");
        assert_eq!(l.concat(&r), rope, "split at {i}");
    }
}

#[test]
fn test_api_concat_empty_identity() {
    let rope = Rope::from_str("hello");
    let empty = Rope::new();
    assert_eq!(rope.concat(&empty), rope);
    assert_eq!(empty.concat(&rope), rope);
    assert_eq!(empty.concat(&empty), empty);
}

#[test]
fn test_api_search_boundaries_and_multibyte() {
    let rope = Rope::from_str("日本語の日本語");
    assert_eq!(rope.find("日本"), Some(0));
    assert_eq!(rope.rfind("日本"), Some(4));
    assert!(rope.contains("の"));
    assert!(!rope.contains("韓国"));

    let rope2 = Rope::from_str("");
    assert_eq!(rope2.find("x"), None);
    assert_eq!(rope2.rfind("x"), None);
    assert!(!rope2.contains("x"));

    // Overlapping pattern: standard Rust find returns the first occurrence.
    let rope3 = Rope::from_str("aaaa");
    assert_eq!(rope3.find("aa"), Some(0));
    assert_eq!(rope3.rfind("aa"), Some(2));
}

#[test]
fn test_api_line_col_roundtrip() {
    let rope = Rope::from_str("a\nbc\ndef");
    for line in 0..rope.line_count() {
        let line_len = rope.line(line).len();
        for col in 0..=line_len + 2 {
            let idx = rope.line_col_to_char(line, col);
            let (got_line, got_col) = rope.char_to_line_col(idx);
            let expected_col = col.min(line_len);
            assert_eq!(
                (got_line, got_col),
                (line, expected_col),
                "line={line} col={col}"
            );
        }
    }
}

#[test]
fn test_api_char_to_line_col_clamping() {
    let rope = Rope::from_str("ab\ncd");
    assert_eq!(rope.char_to_line_col(usize::MAX), (1, 2));
    assert_eq!(rope.line_col_to_char(10, 10), rope.len());
}

#[test]
fn test_api_grapheme_count_exact() {
    use unicode_segmentation::UnicodeSegmentation;

    let cases = ["", "hello", "héllo", "👨‍👩‍👧‍👦", "🇺🇸", "e\u{0301}"];
    for s in cases {
        let rope = Rope::from_str(s);
        assert_eq!(
            rope.grapheme_count(),
            s.graphemes(true).count(),
            "grapheme count for {:?}",
            s
        );
    }
}

#[test]
fn test_api_slice_lines_edge_cases() {
    let rope = Rope::from_str("one\ntwo\nthree\n");

    let full = rope.slice(0..rope.len());
    // LinesIter omits the trailing empty line, just like std::str::lines.
    assert_eq!(
        full.lines().map(|s| s.to_string()).collect::<Vec<_>>(),
        vec!["one", "two", "three"]
    );

    let inner = rope.slice(3..12); // "\ntwo\nthre"
    assert_eq!(
        inner.lines().map(|s| s.to_string()).collect::<Vec<_>>(),
        vec!["", "two", "thre"]
    );

    let empty = rope.slice(4..4);
    assert_eq!(empty.lines().count(), 0);

    let starts_with_newline = rope.slice(3..7); // "\ntwo"
    assert_eq!(
        starts_with_newline
            .lines()
            .map(|s| s.to_string())
            .collect::<Vec<_>>(),
        vec!["", "two"]
    );

    let mid_newline = rope.slice(2..6); // "e\ntw"
    assert_eq!(
        mid_newline
            .lines()
            .map(|s| s.to_string())
            .collect::<Vec<_>>(),
        vec!["e", "tw"]
    );
}

#[test]
fn test_api_chunks_valid_utf8_across_slice() {
    let rope = Rope::from_str("αβγδε");
    let slice = rope.slice(1..4); // "βγδ"
    for chunk in slice.chunks() {
        assert!(chunk.is_char_boundary(0));
        assert!(chunk.is_char_boundary(chunk.len()));
    }
}

#[test]
fn test_api_bytes_and_chars_consistent() {
    let rope = Rope::from_str("héllo 世界");
    let chars: String = rope.chars().collect();
    let bytes: Vec<u8> = rope.bytes().collect();
    assert_eq!(chars, rope.to_string());
    assert_eq!(String::from_utf8(bytes).unwrap(), rope.to_string());
}

#[test]
fn test_api_line_iterator_empty_and_trailing_newline() {
    // LinesIter follows std::str::lines semantics: it never yields a final
    // empty line, even when the rope ends with a newline.  (Use line()/line_count()
    // when the trailing empty line is needed.)
    let empty = Rope::new();
    assert_eq!(empty.lines().count(), 0);

    let trailing = Rope::from_str("a\n");
    assert_eq!(
        trailing.lines().map(|s| s.to_string()).collect::<Vec<_>>(),
        vec!["a"]
    );

    let only_newline = Rope::from_str("\n");
    assert_eq!(
        only_newline
            .lines()
            .map(|s| s.to_string())
            .collect::<Vec<_>>(),
        vec![""]
    );
}

#[test]
fn test_api_rope_slice_subslice_and_is_empty() {
    let rope = Rope::from_str("hello world");
    let slice = rope.slice(6..11);
    assert_eq!(slice.to_string(), "world");
    assert!(!slice.is_empty());

    let sub = slice.slice(1..4);
    assert_eq!(sub.to_string(), "orl");

    let empty = slice.slice(2..2);
    assert!(empty.is_empty());
    assert_eq!(empty.chars().count(), 0);
    assert_eq!(empty.bytes().count(), 0);
}

#[test]
fn test_api_insert_delete_large_identity() {
    let text = "x".repeat(10_000);
    let rope = Rope::from_str(&text);
    let inserted = rope.insert(5_000, "Y");
    let restored = inserted.delete(5_000..5_001);
    assert_eq!(restored, rope);
    assert_eq!(restored.to_string(), text);
}

#[test]
fn test_api_byte_iterator_over_slice() {
    let rope = Rope::from_str("αβγδ");
    let slice = rope.slice(1..3); // "βγ"
    let bytes: Vec<u8> = slice.bytes().collect();
    assert_eq!(bytes, "βγ".as_bytes());
}

#[test]
fn test_api_find_rfind_with_empty_rope() {
    let rope = Rope::new();
    assert_eq!(rope.find(""), Some(0));
    assert_eq!(rope.rfind(""), Some(0));
    assert!(rope.contains(""));
}
