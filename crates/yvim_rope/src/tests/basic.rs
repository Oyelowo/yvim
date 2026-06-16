use crate::{Rope, RopeSlice};
use std::cmp::Ordering;

#[test]
fn test_new() {
    let rope = Rope::new();
    assert_eq!(rope.len(), 0);
    assert!(rope.is_empty());
    assert_eq!(rope.line_count(), 1);
    assert_eq!(rope.to_string(), "");
}

#[test]
fn test_from_str_and_basic_props() {
    let rope = Rope::from_str("hello");
    assert_eq!(rope.len(), 5);
    assert!(!rope.is_empty());
    assert_eq!(rope.line_count(), 1);
    assert_eq!(rope.to_string(), "hello");
}

#[test]
fn test_char_at() {
    let rope = Rope::from_str("hello");
    assert_eq!(rope.char_at(0), Some('h'));
    assert_eq!(rope.char_at(1), Some('e'));
    assert_eq!(rope.char_at(4), Some('o'));
    assert_eq!(rope.char_at(5), None);
}

#[test]
fn test_byte_at() {
    let rope = Rope::from_str("hello");
    assert_eq!(rope.byte_at(0), Some(b'h'));
    assert_eq!(rope.byte_at(4), Some(b'o'));
    assert_eq!(rope.byte_at(5), None);
}

#[test]
fn test_insert() {
    let rope = Rope::from_str("hello world");
    let rope2 = rope.insert(6, "beautiful ");
    assert_eq!(rope2.to_string(), "hello beautiful world");
    // Original is unchanged (immutable).
    assert_eq!(rope.to_string(), "hello world");
}

#[test]
fn test_delete() {
    let rope = Rope::from_str("hello beautiful world");
    let rope2 = rope.delete(6..16);
    assert_eq!(rope2.to_string(), "hello world");
}

#[test]
fn test_replace() {
    let rope = Rope::from_str("hello world");
    let rope2 = rope.replace(6..11, "Rust");
    assert_eq!(rope2.to_string(), "hello Rust");
}

#[test]
fn test_lines_basic() {
    let rope = Rope::from_str("a\nb\nc");
    assert_eq!(rope.line_count(), 3);
    assert_eq!(rope.line(0).to_string(), "a");
    assert_eq!(rope.line(1).to_string(), "b");
    assert_eq!(rope.line(2).to_string(), "c");
}

#[test]
fn test_empty_lines() {
    let rope = Rope::from_str("a\n\nb");
    assert_eq!(rope.line_count(), 3);
    assert_eq!(rope.line(0).to_string(), "a");
    assert_eq!(rope.line(1).to_string(), "");
    assert_eq!(rope.line(2).to_string(), "b");
}

#[test]
fn test_trailing_newline() {
    let rope = Rope::from_str("a\nb\n");
    assert_eq!(rope.line_count(), 3);
    assert_eq!(rope.line(0).to_string(), "a");
    assert_eq!(rope.line(1).to_string(), "b");
    assert_eq!(rope.line(2).to_string(), "");
}

#[test]
fn test_line_to_char() {
    let rope = Rope::from_str("a\nb\nc");
    assert_eq!(rope.line_to_char(0), 0);
    assert_eq!(rope.line_to_char(1), 2);
    assert_eq!(rope.line_to_char(2), 4);
}

#[test]
fn test_char_to_line() {
    let rope = Rope::from_str("a\nb\nc");
    assert_eq!(rope.char_to_line(0), 0);
    assert_eq!(rope.char_to_line(1), 0); // '\n' is on line 0
    assert_eq!(rope.char_to_line(2), 1);
    assert_eq!(rope.char_to_line(3), 1); // '\n' is on line 1
    assert_eq!(rope.char_to_line(4), 2);
    assert_eq!(rope.char_to_line(5), 2);
}

#[test]
fn test_char_to_line_col() {
    let rope = Rope::from_str("a\nb\nc");
    assert_eq!(rope.char_to_line_col(0), (0, 0));
    assert_eq!(rope.char_to_line_col(1), (0, 1));
    assert_eq!(rope.char_to_line_col(2), (1, 0));
    assert_eq!(rope.char_to_line_col(3), (1, 1));
    assert_eq!(rope.char_to_line_col(4), (2, 0));
    assert_eq!(rope.char_to_line_col(5), (2, 1));
}

#[test]
fn test_line_col_to_char() {
    let rope = Rope::from_str("a\nb\nc");
    assert_eq!(rope.line_col_to_char(0, 0), 0);
    assert_eq!(rope.line_col_to_char(1, 0), 2);
    assert_eq!(rope.line_col_to_char(2, 1), 5);
}

#[test]
fn test_split_and_concat() {
    let rope = Rope::from_str("hello world");
    let (left, right) = rope.split(6);
    assert_eq!(left.to_string(), "hello ");
    assert_eq!(right.to_string(), "world");
    let combined = left.concat(&right);
    assert_eq!(combined.to_string(), "hello world");
}

#[test]
fn test_split_at_boundaries() {
    let rope = Rope::from_str("abc");
    let (l, r) = rope.split(0);
    assert!(l.is_empty());
    assert_eq!(r.to_string(), "abc");

    let (l, r) = rope.split(3);
    assert_eq!(l.to_string(), "abc");
    assert!(r.is_empty());
}

#[test]
fn test_iterators() {
    let rope = Rope::from_str("a\nb");
    let chars: Vec<char> = rope.chars().collect();
    assert_eq!(chars, vec!['a', '\n', 'b']);

    let bytes: Vec<u8> = rope.bytes().collect();
    assert_eq!(bytes, vec![b'a', b'\n', b'b']);

    let chunks: Vec<&str> = rope.chunks().collect();
    assert_eq!(chunks.concat(), "a\nb");
}

#[test]
fn test_lines_iterator() {
    let rope = Rope::from_str("line1\nline2\nline3");
    let lines: Vec<String> = rope.lines().map(|s| s.to_string()).collect();
    assert_eq!(lines, vec!["line1", "line2", "line3"]);
}

#[test]
fn test_slice() {
    let rope = Rope::from_str("hello world");
    let slice = rope.slice(2..7);
    assert_eq!(slice.to_string(), "llo w");
    assert_eq!(slice.len(), 5);
    assert!(!slice.is_empty());

    let sub = slice.slice(1..4);
    assert_eq!(sub.to_string(), "lo ");
}

#[test]
fn test_slice_iterators() {
    let rope = Rope::from_str("hello world");
    let slice = rope.slice(2..7);
    let chars: Vec<char> = slice.chars().collect();
    assert_eq!(chars, vec!['l', 'l', 'o', ' ', 'w']);

    let bytes: Vec<u8> = slice.bytes().collect();
    assert_eq!(bytes, vec![b'l', b'l', b'o', b' ', b'w']);

    let chunks: Vec<&str> = slice.chunks().collect();
    assert_eq!(chunks.concat(), "llo w");
}

#[test]
fn test_cmp() {
    let a = Rope::from_str("abc");
    let b = Rope::from_str("abd");
    let c = Rope::from_str("abc");
    assert_eq!(a.cmp(&b), Ordering::Less);
    assert_eq!(b.cmp(&a), Ordering::Greater);
    assert_eq!(a.cmp(&c), Ordering::Equal);
    assert!(a < b);
    assert!(a == c);
}

#[test]
fn test_remove() {
    let rope = Rope::from_str("hello");
    let rope2 = rope.remove(1);
    assert_eq!(rope2.to_string(), "hllo");
}

#[test]
fn test_insert_char() {
    let rope = Rope::from_str("helo");
    let rope2 = rope.insert_char(2, 'l');
    assert_eq!(rope2.to_string(), "hello");
}

#[test]
fn test_prepend_append() {
    let rope = Rope::from_str("world");
    let rope2 = rope.prepend("hello ");
    assert_eq!(rope2.to_string(), "hello world");
    let rope3 = rope2.append("!");
    assert_eq!(rope3.to_string(), "hello world!");
}

#[test]
fn test_rope_slice_eq() {
    let rope = Rope::from_str("hello world");
    let slice = rope.slice(0..5);
    assert_eq!(slice, "hello");
    assert_eq!(slice, Rope::from_str("hello"));
    assert_eq!(Rope::from_str("hello"), slice);
    assert!(slice == "hello");
    assert!("hello" == slice);
}

#[test]
fn test_empty_operations() {
    let rope = Rope::new();
    let r2 = rope.insert(0, "hi");
    assert_eq!(r2.to_string(), "hi");

    let r3 = rope.append("x");
    assert_eq!(r3.to_string(), "x");

    let r4 = rope.prepend("y");
    assert_eq!(r4.to_string(), "y");
}

#[test]
fn test_multiple_edits() {
    let mut rope = Rope::from_str("");
    rope = rope.insert(0, "a");
    rope = rope.insert(1, "b");
    rope = rope.insert(2, "c");
    assert_eq!(rope.to_string(), "abc");
    rope = rope.delete(1..2);
    assert_eq!(rope.to_string(), "ac");
    rope = rope.replace(1..1, "B");
    assert_eq!(rope.to_string(), "aBc");
}

#[test]
fn test_single_newline() {
    let rope = Rope::from_str("\n");
    assert_eq!(rope.line_count(), 2);
    assert_eq!(rope.line(0).to_string(), "");
    assert_eq!(rope.line(1).to_string(), "");
}

#[test]
fn test_only_newlines() {
    let rope = Rope::from_str("\n\n\n");
    assert_eq!(rope.line_count(), 4);
    for i in 0..4 {
        assert_eq!(rope.line(i).to_string(), "");
    }
}

#[test]
fn test_line_bounds() {
    let rope = Rope::from_str("hello\nworld");
    let slice = rope.line(0);
    assert_eq!(slice.to_string(), "hello");
    let slice = rope.line(1);
    assert_eq!(slice.to_string(), "world");
}

#[test]
fn test_byte_iterator() {
    let rope = Rope::from_str("abc");
    let bytes: Vec<u8> = rope.bytes().collect();
    assert_eq!(bytes, vec![97, 98, 99]);
}

#[test]
fn test_send_sync() {
    fn assert_send<T: Send>() {}
    fn assert_sync<T: Sync>() {}
    assert_send::<Rope>();
    assert_sync::<Rope>();
    assert_send::<RopeSlice<'_>>();
    assert_sync::<RopeSlice<'_>>();
}

#[test]
fn test_slice_of_slice() {
    let rope = Rope::from_str("0123456789");
    let s1 = rope.slice(2..8);
    assert_eq!(s1.to_string(), "234567");
    let s2 = s1.slice(1..4);
    assert_eq!(s2.to_string(), "345");
}

#[test]
fn test_nth_newline_no_panic() {
    let rope = Rope::from_str("no newlines here");
    // line_to_char should not panic even with no newlines
    assert_eq!(rope.line_to_char(0), 0);
    assert_eq!(rope.line_to_char(1), rope.len());
}
