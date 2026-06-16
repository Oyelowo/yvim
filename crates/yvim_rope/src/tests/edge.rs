use crate::Rope;

#[test]
fn test_empty_rope_operations() {
    let rope = Rope::new();
    assert_eq!(rope.chars().count(), 0);
    assert_eq!(rope.bytes().count(), 0);
    assert_eq!(rope.chunks().count(), 0);
    assert_eq!(rope.lines().count(), 0);
    assert_eq!(rope.slice(0..0).to_string(), "");
    assert_eq!(rope.find("x"), None);
    assert_eq!(rope.display_width(), 0);
}

#[test]
fn test_single_grapheme() {
    let rope = Rope::from_str("👨‍👩‍👧‍👦");
    assert_eq!(rope.len(), 7); // 7 Unicode scalar values in the ZWJ sequence
    assert!(rope.grapheme_count() >= 1);
    assert_eq!(rope.display_width(), 2);
    assert_eq!(rope.line_count(), 1);
}

#[test]
fn test_backwards_slice_is_normalized() {
    let rope = Rope::from_str("hello world");
    let slice = rope.slice(7..3);
    assert_eq!(slice.to_string(), "lo w");
    assert_eq!(slice.len(), 4);

    let sub = rope.slice(2..7).slice(4..1);
    assert_eq!(sub.to_string(), "lo ");
}

#[test]
fn test_remove_out_of_bounds_is_noop() {
    let rope = Rope::from_str("hi");
    assert_eq!(rope.remove(5).to_string(), "hi");
    assert_eq!(rope.remove(2).to_string(), "hi");
}

#[test]
fn test_insert_beyond_len_appends() {
    let rope = Rope::from_str("ab");
    assert_eq!(rope.insert(10, "cd").to_string(), "abcd");
}

#[test]
fn test_delete_beyond_len_clamps() {
    let rope = Rope::from_str("hello");
    assert_eq!(rope.delete(3..100).to_string(), "hel");
    assert_eq!(rope.delete(10..20).to_string(), "hello");
}

#[test]
fn test_line_col_out_of_bounds_clamps() {
    let rope = Rope::from_str("a\nbc");
    assert_eq!(rope.line_col_to_char(1, 100), 4); // end of line 1
    assert_eq!(rope.char_to_line_col(100), (1, 2));
}

#[test]
fn test_line_out_of_bounds_returns_empty() {
    let rope = Rope::from_str("a\nb");
    assert_eq!(rope.line(5).to_string(), "");
    assert_eq!(rope.line(0).to_string(), "a");
}

#[test]
fn test_display_width_slice() {
    let rope = Rope::from_str("日本語");
    let slice = rope.slice(1..3);
    assert_eq!(slice.display_width(), 4);
}

#[test]
fn test_large_insert_preserves_line_count() {
    let text = "a\n".repeat(10_000);
    let rope = Rope::from_str(&text);
    assert_eq!(rope.line_count(), 10_001);
    let rope2 = rope.insert(5_000, "X\nY");
    assert_eq!(rope2.line_count(), 10_002);
}

#[test]
fn test_line_iterator_on_slice() {
    let rope = Rope::from_str("one\ntwo\nthree");
    let slice = rope.slice(2..10);
    let lines: Vec<String> = slice.lines().map(|s| s.to_string()).collect();
    assert_eq!(lines, vec!["e", "two", "th"]);
}

#[test]
fn test_byte_roundtrip() {
    let s = "Hello, 世界! 🌍";
    let rope = Rope::from_str(s);
    let bytes: Vec<u8> = rope.bytes().collect();
    assert_eq!(String::from_utf8(bytes).unwrap(), s);
}

#[test]
fn test_chunks_are_valid_utf8() {
    let rope = Rope::from_str("αβγδε");
    for chunk in rope.chunks() {
        assert!(chunk.is_char_boundary(0));
        assert!(chunk.is_char_boundary(chunk.len()));
    }
}

#[test]
fn test_find_empty_pattern() {
    let rope = Rope::from_str("abc");
    assert_eq!(rope.find(""), Some(0));
    assert!(rope.contains(""));
}

#[test]
fn test_display_impl() {
    let rope = Rope::from_str("hello");
    assert_eq!(format!("{}", rope), "hello");
}

#[test]
fn test_deeply_nested_tree_many_small_inserts() {
    // Repeated small inserts force the rope to build a deep-ish tree.
    let mut rope = Rope::new();
    for i in 0..10_000 {
        let ch = std::char::from_digit(i % 10, 10).unwrap();
        rope = rope.insert(rope.len() / 2, &ch.to_string());
    }
    assert_eq!(rope.len(), 10_000);
    assert!(rope.to_string().len() == 10_000);

    // Operations should still behave correctly on a deep tree.
    let inserted = rope.insert(5_000, "XY");
    assert_eq!(inserted.len(), 10_002);

    let deleted = rope.delete(1_000..2_000);
    assert_eq!(deleted.len(), 9_000);

    let replaced = rope.replace(4_000..6_000, "ZZ");
    assert_eq!(replaced.len(), 8_002);
}

#[test]
fn test_very_large_insert() {
    let text = "x".repeat(500_000);
    let rope = Rope::from_str(&text);
    assert_eq!(rope.len(), 500_000);
    assert_eq!(rope.to_string(), text);

    let rope2 = rope.insert(250_000, "INSERTED");
    let mut expected = text.clone();
    expected.insert_str(250_000, "INSERTED");
    assert_eq!(rope2.to_string(), expected);
    assert_eq!(rope2.len(), 500_008);
}

#[test]
fn test_unicode_zwj_emoji() {
    // Family emoji is a single grapheme made of multiple scalars.
    let family = "👨‍👩‍👧‍👦";
    let rope = Rope::from_str(family);
    assert_eq!(rope.len(), 7);
    assert!(rope.grapheme_count() >= 1);
    assert_eq!(rope.display_width(), 2);
    assert_eq!(rope.to_string(), family);

    let rope2 = rope.insert(3, "❤️");
    assert_eq!(rope2.to_string().len(), family.len() + "❤️".len());
}

#[test]
fn test_combining_marks() {
    let s = "e\u{0301}" // é as e + combining acute
        .repeat(100);
    let rope = Rope::from_str(&s);
    assert_eq!(rope.len(), 200);
    assert!(rope.grapheme_count() <= rope.len());
    assert_eq!(rope.to_string(), s);

    let rope2 = rope.insert(50, "a\u{0300}");
    assert_eq!(rope2.len(), 202);
}

#[test]
fn test_bom_handling() {
    let with_bom = "\u{FEFF}Hello";
    let rope = Rope::from_str(with_bom);
    assert_eq!(rope.len(), 6);
    assert_eq!(rope.to_string(), with_bom);
    assert_eq!(rope.char_at(0), Some('\u{FEFF}'));

    let inserted = rope.insert(1, "\u{FEFF}");
    assert_eq!(inserted.to_string(), "\u{FEFF}\u{FEFF}Hello");

    let replaced = rope.replace(0..1, "");
    assert_eq!(replaced.to_string(), "Hello");
}

#[test]
fn test_empty_operations_variety() {
    let rope = Rope::from_str("abc");

    assert_eq!(rope.insert(1, "").to_string(), "abc");
    assert_eq!(rope.delete(1..1).to_string(), "abc");
    assert_eq!(rope.replace(1..1, "").to_string(), "abc");
    assert_eq!(rope.replace(1..2, "").to_string(), "ac");
    assert_eq!(rope.slice(1..1).to_string(), "");
    assert_eq!(rope.slice(3..3).to_string(), "");

    let empty = Rope::new();
    assert_eq!(empty.insert(0, "").to_string(), "");
    assert_eq!(empty.delete(0..0).to_string(), "");
    assert_eq!(empty.replace(0..0, "").to_string(), "");
}

#[test]
fn test_slicing_beyond_bounds() {
    let rope = Rope::from_str("hello");
    assert_eq!(rope.slice(0..100).to_string(), "hello");
    assert_eq!(rope.slice(100..200).to_string(), "");
    assert_eq!(rope.slice(3..1).to_string(), "el");
    assert_eq!(rope.slice(5..5).to_string(), "");

    let sub = rope.slice(1..4);
    assert_eq!(sub.slice(0..100).to_string(), "ell");
    assert_eq!(sub.slice(100..0).to_string(), "ell");
}

#[test]
fn test_varied_grapheme_clusters() {
    let clusters = [
        "a",
        "é",         // precomposed
        "e\u{0301}", // e + combining mark
        "क्‍ष",        // Devanagari conjunct with ZWJ
        "👨🏿",        // emoji + Fitzpatrick modifier
        "🇺🇸",        // regional indicator pair
        "🏳️‍🌈",        // flag with ZWJ
    ];
    let s = clusters.concat();
    let rope = Rope::from_str(&s);
    assert_eq!(rope.to_string(), s);
    assert!(rope.grapheme_count() >= clusters.len());
    assert_eq!(rope.len(), s.chars().count());
}

#[test]
fn test_large_delete_across_many_leaves() {
    let text = "line\n".repeat(50_000);
    let rope = Rope::from_str(&text);
    let rope2 = rope.delete(10_000..150_000);

    let mut expected = text.clone();
    // Delete characters 10_000..150_000 from the expected string.
    let start_byte = expected
        .char_indices()
        .nth(10_000)
        .map(|(i, _)| i)
        .unwrap_or(expected.len());
    let end_byte = expected
        .char_indices()
        .nth(150_000)
        .map(|(i, _)| i)
        .unwrap_or(expected.len());
    expected.replace_range(start_byte..end_byte, "");

    assert_eq!(rope2.to_string(), expected);
}

#[test]
fn test_insert_at_every_boundary() {
    let s = "αβγδ";
    let rope = Rope::from_str(s);
    for i in 0..=rope.len() {
        let inserted = rope.insert(i, "X");
        let mut expected = s.to_string();
        let byte_idx = expected
            .char_indices()
            .nth(i)
            .map(|(idx, _)| idx)
            .unwrap_or(expected.len());
        expected.insert(byte_idx, 'X');
        assert_eq!(inserted.to_string(), expected, "insert at {i}");
    }
}
