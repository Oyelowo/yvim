use crate::Rope;
use quickcheck::{Arbitrary, Gen, TestResult, quickcheck};
use std::ops::Range;

/// A single operation against a rope / string pair.
#[derive(Debug, Clone)]
enum Op {
    Insert { idx: usize, text: String },
    Delete { range: Range<usize> },
    Replace { range: Range<usize>, text: String },
    Slice { range: Range<usize> },
}

impl Arbitrary for Op {
    fn arbitrary(g: &mut Gen) -> Self {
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

fn gen_range(g: &mut Gen) -> Range<usize> {
    let a = usize::arbitrary(g) % 256;
    let b = usize::arbitrary(g) % 256;
    if a <= b { a..b } else { b..a }
}

fn gen_text(g: &mut Gen) -> String {
    let len = usize::arbitrary(g) % 32;
    let mut s = String::with_capacity(len * 4);
    for _ in 0..len {
        // Mix ASCII and a few interesting Unicode scalar values.
        let ch = match u8::arbitrary(g) % 8 {
            0 => '\n',
            1 => 'é',
            2 => '世',
            3 => '💻',
            4 => '\u{0300}', // combining grave accent
            5 => '\u{200D}', // ZWJ
            6 => '\u{FEFF}', // BOM
            _ => (b'a' + (u8::arbitrary(g) % 26)) as char,
        };
        s.push(ch);
    }
    s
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
            // Slicing is read-only; return a clone so the type matches.
            let _ = rope.slice(range.clone());
            rope.clone()
        }
    }
}

fn clamp_range(range: &Range<usize>, len: usize) -> (usize, usize) {
    let mut start = range.start.min(len);
    let mut end = range.end.min(len);
    if start > end {
        std::mem::swap(&mut start, &mut end);
    }
    (start, end)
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

fn check_slice(rope: &Rope, s: &str, range: &Range<usize>) -> TestResult {
    let len = s.chars().count();
    let (start, end) = clamp_range(range, len);
    let expected: String = s.chars().skip(start).take(end - start).collect();
    let got = rope.slice(start..end).to_string();
    if got == expected {
        TestResult::passed()
    } else {
        TestResult::failed()
    }
}

quickcheck! {
    fn prop_rope_matches_string_after_single_op(op: Op, text: String) -> TestResult {
        let mut s = text.clone();
        let rope = Rope::from_str(&text);

        apply_op_string(&mut s, &op);
        let rope = apply_op_rope(&rope, &op);

        if rope.to_string() != s {
            return TestResult::failed();
        }
        if rope.len() != s.chars().count() {
            return TestResult::failed();
        }
        TestResult::passed()
    }
}

quickcheck! {
    fn prop_rope_matches_string_after_many_ops(ops: Vec<Op>, text: String) -> TestResult {
        let mut s = text;
        let mut rope = Rope::from_str(&s);

        for op in ops {
            apply_op_string(&mut s, &op);
            rope = apply_op_rope(&rope, &op);

            if rope.to_string() != s {
                return TestResult::failed();
            }
            if rope.len() != s.chars().count() {
                return TestResult::failed();
            }
            if rope.is_empty() != s.is_empty() {
                return TestResult::failed();
            }
        }
        TestResult::passed()
    }
}

quickcheck! {
    fn prop_slice_matches_string(range: Range<usize>, text: String) -> TestResult {
        let rope = Rope::from_str(&text);
        check_slice(&rope, &text, &range)
    }
}

quickcheck! {
    fn prop_slice_after_edit_sequence(ops: Vec<Op>, text: String, range: Range<usize>) -> TestResult {
        let mut s = text;
        let mut rope = Rope::from_str(&s);

        for op in ops {
            apply_op_string(&mut s, &op);
            rope = apply_op_rope(&rope, &op);
        }

        check_slice(&rope, &s, &range)
    }
}

quickcheck! {
    fn prop_line_count_matches(text: String) -> TestResult {
        let rope = Rope::from_str(&text);
        let expected = if text.is_empty() {
            1
        } else {
            text.bytes().filter(|&b| b == b'\n').count() + 1
        };
        if rope.line_count() == expected {
            TestResult::passed()
        } else {
            TestResult::failed()
        }
    }
}
