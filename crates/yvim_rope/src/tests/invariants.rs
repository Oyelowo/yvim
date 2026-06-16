use crate::Rope;
use crate::node::{MAX_LEAF_BYTES, Node};
use quickcheck::{Arbitrary, TestResult, quickcheck};
use std::ops::Range;

#[derive(Debug, Clone)]
enum Op {
    Insert { idx: usize, text: String },
    Delete { range: Range<usize> },
    Replace { range: Range<usize>, text: String },
    Slice { range: Range<usize> },
}

impl quickcheck::Arbitrary for Op {
    fn arbitrary(g: &mut quickcheck::Gen) -> Self {
        let kind = u8::arbitrary(g) % 4;
        match kind {
            0 => Op::Insert {
                idx: usize::arbitrary(g),
                text: gen_text(g),
            },
            1 => Op::Delete {
                range: gen_range(g),
            },
            2 => Op::Replace {
                range: gen_range(g),
                text: gen_text(g),
            },
            _ => Op::Slice {
                range: gen_range(g),
            },
        }
    }

    fn shrink(&self) -> Box<dyn Iterator<Item = Self>> {
        match self.clone() {
            Op::Insert { idx, text } => Box::new(
                (idx, text)
                    .shrink()
                    .map(|(idx, text)| Op::Insert { idx, text }),
            ),
            Op::Delete { range } => Box::new(range.shrink().map(|range| Op::Delete { range })),
            Op::Replace { range, text } => Box::new(
                (range, text)
                    .shrink()
                    .map(|(range, text)| Op::Replace { range, text }),
            ),
            Op::Slice { range } => Box::new(range.shrink().map(|range| Op::Slice { range })),
        }
    }
}

fn gen_range(g: &mut quickcheck::Gen) -> Range<usize> {
    let a = usize::arbitrary(g) % 256;
    let b = usize::arbitrary(g) % 256;
    if a <= b { a..b } else { b..a }
}

fn gen_text(g: &mut quickcheck::Gen) -> String {
    let len = usize::arbitrary(g) % 32;
    let mut s = String::with_capacity(len * 4);
    for _ in 0..len {
        let ch = match u8::arbitrary(g) % 8 {
            0 => '\n',
            1 => 'é',
            2 => '世',
            3 => '💻',
            4 => '\u{0300}',
            5 => '\u{200D}',
            6 => '\u{FEFF}',
            _ => (b'a' + (u8::arbitrary(g) % 26)) as char,
        };
        s.push(ch);
    }
    s
}

fn char_idx_to_byte_idx(s: &str, char_idx: usize) -> usize {
    if char_idx == 0 {
        return 0;
    }
    s.char_indices()
        .nth(char_idx)
        .map(|(i, _)| i)
        .unwrap_or(s.len())
}

fn clamp_range(range: &Range<usize>, len: usize) -> (usize, usize) {
    let mut start = range.start.min(len);
    let mut end = range.end.min(len);
    if start > end {
        std::mem::swap(&mut start, &mut end);
    }
    (start, end)
}

fn apply_op_string(s: &mut String, op: &Op) {
    let len = s.chars().count();
    match op {
        Op::Insert { idx, text } => {
            let idx = (*idx).min(len);
            let byte_idx = char_idx_to_byte_idx(s, idx);
            s.insert_str(byte_idx, text);
        }
        Op::Delete { range } => {
            let (start, end) = clamp_range(range, len);
            if start < end {
                let start_byte = char_idx_to_byte_idx(s, start);
                let end_byte = char_idx_to_byte_idx(s, end);
                s.replace_range(start_byte..end_byte, "");
            }
        }
        Op::Replace { range, text } => {
            let (start, end) = clamp_range(range, len);
            let start_byte = char_idx_to_byte_idx(s, start);
            let end_byte = char_idx_to_byte_idx(s, end);
            s.replace_range(start_byte..end_byte, text);
        }
        Op::Slice { .. } => {}
    }
}

fn apply_op_rope(rope: &Rope, op: &Op) -> Rope {
    match op {
        Op::Insert { idx, text } => rope.insert(*idx, text),
        Op::Delete { range } => rope.delete(range.clone()),
        Op::Replace { range, text } => rope.replace(range.clone(), text),
        Op::Slice { range } => {
            let _ = rope.slice(range.clone());
            rope.clone()
        }
    }
}

#[derive(Debug, Default)]
struct TreeStats {
    leaves: usize,
    internals: usize,
    max_depth: usize,
    empty_leaves: usize,
}

fn check_node(node: &Node, depth: usize, stats: &mut TreeStats) {
    stats.max_depth = stats.max_depth.max(depth);
    match node {
        Node::Leaf {
            text,
            len,
            byte_len,
            line_breaks,
        } => {
            stats.leaves += 1;
            if text.is_empty() {
                stats.empty_leaves += 1;
            }
            assert_eq!(*byte_len, text.len(), "leaf byte_len mismatch");
            assert_eq!(*len, text.chars().count(), "leaf len mismatch");
            assert_eq!(
                *line_breaks,
                text.bytes().filter(|&b| b == b'\n').count(),
                "leaf line_breaks mismatch"
            );
            assert!(
                *byte_len <= MAX_LEAF_BYTES,
                "leaf exceeds MAX_LEAF_BYTES: {}",
                byte_len
            );
        }
        Node::Internal {
            left,
            right,
            weight,
            byte_weight,
            line_breaks,
        } => {
            stats.internals += 1;
            assert_eq!(*weight, left.len(), "internal weight mismatch");
            assert_eq!(
                *byte_weight,
                left.byte_len(),
                "internal byte_weight mismatch"
            );
            assert_eq!(
                *line_breaks,
                left.line_breaks() + right.line_breaks(),
                "internal line_breaks mismatch"
            );
            assert!(
                !left.is_empty() || !right.is_empty(),
                "internal node has two empty children"
            );
            check_node(left, depth + 1, stats);
            check_node(right, depth + 1, stats);
        }
    }
}

fn check_rope_invariants(rope: &Rope) -> TreeStats {
    let mut stats = TreeStats::default();
    check_node(&rope.root, 0, &mut stats);

    assert_eq!(rope.len, rope.root.len(), "rope len cache mismatch");
    assert_eq!(
        rope.line_breaks,
        rope.root.line_breaks(),
        "rope line_breaks cache mismatch"
    );
    assert_eq!(rope.is_empty(), rope.len == 0, "is_empty mismatch");

    // The only empty leaf allowed is the sole leaf of an empty rope.
    assert!(stats.empty_leaves <= 1, "found more than one empty leaf");
    if stats.empty_leaves == 1 {
        assert_eq!(
            stats.leaves, 1,
            "empty leaf only allowed as single root leaf"
        );
    }

    stats
}

#[test]
fn test_invariants_empty_rope() {
    let rope = Rope::new();
    let stats = check_rope_invariants(&rope);
    assert_eq!(stats.leaves, 1);
    assert_eq!(stats.internals, 0);
}

#[test]
fn test_invariants_from_str_small() {
    let rope = Rope::from_str("hello");
    let stats = check_rope_invariants(&rope);
    assert_eq!(stats.leaves, 1);
}

#[test]
fn test_invariants_from_str_large() {
    let text = "x".repeat(1_000_000);
    let rope = Rope::from_str(&text);
    let stats = check_rope_invariants(&rope);
    assert!(
        stats.leaves > 1,
        "large rope should be split into multiple leaves"
    );
    assert!(stats.max_depth <= 64, "tree depth should stay bounded");
}

#[test]
fn test_invariants_from_str_many_newlines() {
    let text = "a\n".repeat(100_000);
    let rope = Rope::from_str(&text);
    let stats = check_rope_invariants(&rope);
    assert!(stats.leaves > 1);
    assert_eq!(rope.line_count(), 100_001);
}

#[test]
fn test_invariants_after_many_small_edits() {
    let mut rope = Rope::new();
    for i in 0..10_000 {
        let ch = std::char::from_digit(i % 10, 10).unwrap();
        rope = rope.insert(rope.len() / 2, &ch.to_string());
        if i % 100 == 0 {
            check_rope_invariants(&rope);
        }
    }
    check_rope_invariants(&rope);
    assert_eq!(rope.len(), 10_000);
}

quickcheck! {
    fn prop_chars_count_equals_len(text: String) -> bool {
        let rope = Rope::from_str(&text);
        rope.chars().count() == rope.len() && rope.len() == text.chars().count()
    }
}

quickcheck! {
    fn prop_bytes_match_string(text: String) -> bool {
        let rope = Rope::from_str(&text);
        let bytes: Vec<u8> = rope.bytes().collect();
        bytes == text.as_bytes()
    }
}

quickcheck! {
    fn prop_chunks_concat_to_string(text: String) -> bool {
        let rope = Rope::from_str(&text);
        rope.chunks().collect::<String>() == text
    }
}

quickcheck! {
    fn prop_char_at_matches_string(text: String, idx: usize) -> bool {
        let rope = Rope::from_str(&text);
        rope.char_at(idx) == text.chars().nth(idx)
    }
}

quickcheck! {
    fn prop_byte_at_matches_string(text: String, idx: usize) -> bool {
        let rope = Rope::from_str(&text);
        rope.byte_at(idx) == text.bytes().nth(idx)
    }
}

quickcheck! {
    fn prop_find_matches_string(text: String, pat: String) -> bool {
        let rope = Rope::from_str(&text);
        let expected = text.find(&pat).map(|b| text[..b].chars().count());
        rope.find(&pat) == expected
    }
}

quickcheck! {
    fn prop_rfind_matches_string(text: String, pat: String) -> bool {
        let rope = Rope::from_str(&text);
        let expected = text.rfind(&pat).map(|b| text[..b].chars().count());
        rope.rfind(&pat) == expected
    }
}

quickcheck! {
    fn prop_contains_matches_string(text: String, pat: String) -> bool {
        let rope = Rope::from_str(&text);
        rope.contains(&pat) == text.contains(&pat)
    }
}

quickcheck! {
    fn prop_display_width_matches_string(text: String) -> bool {
        use unicode_width::UnicodeWidthStr;
        let rope = Rope::from_str(&text);
        rope.display_width() == UnicodeWidthStr::width(text.as_str())
    }
}

quickcheck! {
    fn prop_grapheme_count_matches_string(text: String) -> bool {
        use unicode_segmentation::UnicodeSegmentation;
        let rope = Rope::from_str(&text);
        rope.grapheme_count() == text.graphemes(true).count()
    }
}

quickcheck! {
    fn prop_split_concat_roundtrip(text: String, idx: usize) -> bool {
        let rope = Rope::from_str(&text);
        let idx = idx.min(rope.len());
        let (left, right) = rope.split(idx);
        left.concat(&right) == rope
            && left.len() + right.len() == rope.len()
            && left.to_string() + &right.to_string() == text
    }
}

quickcheck! {
    fn prop_line_slices_match_string_lines(text: String) -> bool {
        let rope = Rope::from_str(&text);
        let expected: Vec<&str> = text.split('\n').collect();
        if rope.line_count() != expected.len() {
            return false;
        }
        expected
            .iter()
            .enumerate()
            .all(|(i, &exp)| rope.line(i).to_string() == exp)
    }
}

quickcheck! {
    fn prop_line_to_char_and_char_to_line_consistent(text: String) -> bool {
        let rope = Rope::from_str(&text);
        (0..rope.line_count()).all(|line| {
            let char_idx = rope.line_to_char(line);
            rope.char_to_line(char_idx) == line
        })
    }
}

quickcheck! {
    fn prop_line_col_roundtrip(text: String, line: usize, col: usize) -> bool {
        let rope = Rope::from_str(&text);
        let max_line = rope.line_count().saturating_sub(1);
        let line = line.min(max_line);
        let idx = rope.line_col_to_char(line, col);
        let (got_line, got_col) = rope.char_to_line_col(idx);
        let expected_col = col.min(rope.line(line).len());
        got_line == line && got_col == expected_col
    }
}

quickcheck! {
    fn prop_slice_chunks_are_valid_utf8(text: String, range: Range<usize>) -> bool {
        let rope = Rope::from_str(&text);
        let len = rope.len();
        let (start, end) = clamp_range(&range, len);
        rope.slice(start..end)
            .chunks()
            .all(|chunk| chunk.is_char_boundary(0) && chunk.is_char_boundary(chunk.len()))
    }
}

quickcheck! {
    fn prop_remove_matches_string(text: String, idx: usize) -> bool {
        let rope = Rope::from_str(&text);
        let len = text.chars().count();
        let idx = idx.min(len);
        let mut expected = text.clone();
        if idx < len {
            let byte_idx = char_idx_to_byte_idx(&expected, idx);
            expected.remove(byte_idx);
        }
        rope.remove(idx).to_string() == expected
    }
}

quickcheck! {
    fn prop_rope_invariants_preserved_after_edits(ops: Vec<Op>, text: String) -> TestResult {
        let mut s = text;
        let mut rope = Rope::from_str(&s);

        for op in ops {
            apply_op_string(&mut s, &op);
            rope = apply_op_rope(&rope, &op);

            check_rope_invariants(&rope);

            if rope.to_string() != s {
                return TestResult::failed();
            }
            if rope.len() != s.chars().count() {
                return TestResult::failed();
            }
        }
        TestResult::passed()
    }
}
