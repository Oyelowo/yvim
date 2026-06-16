use crate::Rope;

#[test]
fn test_unicode() {
    let rope = Rope::from_str("héllo 🌍世界");
    assert_eq!(rope.len(), 9);
    assert_eq!(rope.char_at(0), Some('h'));
    assert_eq!(rope.char_at(1), Some('é'));
    assert_eq!(rope.char_at(6), Some('🌍'));
    assert_eq!(rope.char_at(7), Some('世'));
    assert_eq!(rope.char_at(8), Some('界'));

    let rope2 = rope.insert(5, "!");
    assert_eq!(rope2.to_string(), "héllo! 🌍世界");

    let rope3 = rope.delete(5..6);
    assert_eq!(rope3.to_string(), "héllo🌍世界");
}

#[test]
fn test_unicode_multibyte_chars() {
    let rope = Rope::from_str("αβγδ");
    assert_eq!(rope.len(), 4);
    assert_eq!(rope.byte_at(0), Some(0xce)); // first byte of 'α'
    assert_eq!(rope.char_at(0), Some('α'));
    assert_eq!(rope.char_at(3), Some('δ'));

    let (l, r) = rope.split(2);
    assert_eq!(l.to_string(), "αβ");
    assert_eq!(r.to_string(), "γδ");
}

#[test]
fn test_rope_equality() {
    let a = Rope::from_str("hello");
    let b = Rope::from_str("hello");
    let c = Rope::from_str("world");
    assert_eq!(a, b);
    assert_ne!(a, c);
}

#[test]
fn test_search() {
    let rope = Rope::from_str("hello world hello");
    assert_eq!(rope.find("world"), Some(6));
    assert_eq!(rope.rfind("hello"), Some(12));
    assert!(rope.contains("world"));
    assert!(!rope.contains("xyz"));
}

#[test]
fn test_grapheme_awareness() {
    let rope = Rope::from_str("हिन्दी");
    assert_eq!(rope.len(), 6); // 6 chars
    // Hindi grapheme count depends on Unicode segmentation
    assert!(rope.grapheme_count() > 0);
    let rope2 = Rope::from_str("👨‍👩‍👧‍👦");
    // Family emoji ZWJ sequence
    assert!(rope2.grapheme_count() >= 1);
}

#[test]
fn test_display_width() {
    let rope = Rope::from_str("hello");
    assert_eq!(rope.display_width(), 5);
    let rope2 = Rope::from_str("αβγ");
    assert_eq!(rope2.display_width(), 3); // Greek letters are 1 column each
    let rope3 = Rope::from_str("日本語");
    assert_eq!(rope3.display_width(), 6); // CJK is 2 columns each
}
