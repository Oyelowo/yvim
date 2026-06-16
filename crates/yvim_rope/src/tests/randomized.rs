use crate::Rope;
use rand::distributions::{Distribution, Standard};
use rand::rngs::StdRng;
use rand::{Rng, SeedableRng};
use std::ops::Range;

#[derive(Debug, Clone)]
enum Op {
    Insert { idx: usize, text: String },
    Delete { range: Range<usize> },
    Replace { range: Range<usize>, text: String },
    Slice { range: Range<usize> },
}

impl Distribution<Op> for Standard {
    fn sample<R: Rng + ?Sized>(&self, rng: &mut R) -> Op {
        match rng.gen_range(0..4) {
            0 => Op::Insert {
                idx: rng.r#gen(),
                text: gen_text(rng),
            },
            1 => Op::Delete {
                range: gen_range(rng),
            },
            2 => Op::Replace {
                range: gen_range(rng),
                text: gen_text(rng),
            },
            _ => Op::Slice {
                range: gen_range(rng),
            },
        }
    }
}

fn gen_range<R: Rng + ?Sized>(rng: &mut R) -> Range<usize> {
    let a = rng.r#gen::<usize>() % 512;
    let b = rng.r#gen::<usize>() % 512;
    if a <= b { a..b } else { b..a }
}

fn gen_text<R: Rng + ?Sized>(rng: &mut R) -> String {
    let len = rng.gen_range(0..64);
    let mut s = String::with_capacity(len * 4);
    for _ in 0..len {
        let ch = match rng.gen_range(0..10) {
            0 => '\n',
            1 => 'é',
            2 => '世',
            3 => '💻',
            4 => '\u{0300}', // combining grave accent
            5 => '\u{200D}', // ZWJ
            6 => '\u{FEFF}', // BOM
            7 => rng.gen_range('\u{0000}'..='\u{007F}'),
            8 => rng.gen_range('\u{0080}'..='\u{07FF}'),
            _ => rng.gen_range('\u{0800}'..='\u{FFFF}'),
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

fn run_with_seed(seed: u64, op_count: usize) {
    let mut rng = StdRng::seed_from_u64(seed);
    let mut s = String::new();
    let mut rope = Rope::new();

    for _ in 0..op_count {
        let op: Op = rng.r#gen();
        apply_op_string(&mut s, &op);
        rope = apply_op_rope(&rope, &op);

        assert_eq!(rope.to_string(), s, "seed={seed} op={op:?}");
        assert_eq!(rope.len(), s.chars().count(), "seed={seed} op={op:?}");
        assert_eq!(rope.is_empty(), s.is_empty(), "seed={seed} op={op:?}");
    }

    // Final consistency checks.
    assert_eq!(rope.to_string(), s);
    assert_eq!(rope.len(), s.chars().count());

    // Spot-check slices at random ranges.
    for _ in 0..20 {
        let range = gen_range(&mut rng);
        let (start, end) = clamp_range(&range, rope.len());
        let expected: String = s.chars().skip(start).take(end - start).collect();
        assert_eq!(rope.slice(start..end).to_string(), expected);
    }
}

#[test]
fn randomized_short_ascii_seed_1() {
    run_with_seed(1, 200);
}

#[test]
fn randomized_short_unicode_seed_2() {
    run_with_seed(2, 200);
}

#[test]
fn randomized_medium_seed_3() {
    run_with_seed(3, 1_000);
}

#[test]
fn randomized_long_seed_42() {
    run_with_seed(42, 5_000);
}

#[test]
fn randomized_stress_seed_12345() {
    run_with_seed(12_345, 10_000);
}
