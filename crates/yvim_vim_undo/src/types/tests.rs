use crate::types::{Change, char_to_byte};
use quickcheck::{Arbitrary, Gen, quickcheck};

fn gen_text(g: &mut Gen) -> String {
    let len = usize::arbitrary(g) % 16;
    (0..len)
        .map(|_| (b'a' + (u8::arbitrary(g) % 26)) as char)
        .collect()
}

impl Arbitrary for Change {
    fn arbitrary(g: &mut Gen) -> Self {
        let kind = u8::arbitrary(g) % 4;
        match kind {
            0 => Change::Insert {
                pos: usize::arbitrary(g) % 64,
                text: gen_text(g),
            },
            1 => Change::Delete {
                pos: usize::arbitrary(g) % 64,
                old_text: gen_text(g),
            },
            2 => Change::Replace {
                pos: usize::arbitrary(g) % 64,
                old_text: gen_text(g),
                new_text: gen_text(g),
            },
            _ => {
                if g.size() <= 1 {
                    Change::Compound(Vec::new())
                } else {
                    let n = (usize::arbitrary(g) % 3) + 1;
                    let mut g2 = Gen::new(g.size() / (n + 1));
                    Change::Compound((0..n).map(|_| Change::arbitrary(&mut g2)).collect())
                }
            }
        }
    }

    fn shrink(&self) -> Box<dyn Iterator<Item = Self>> {
        match self.clone() {
            Change::Insert { pos, text } => Box::new(
                (pos, text)
                    .shrink()
                    .map(|(p, t)| Change::Insert { pos: p, text: t }),
            ),
            Change::Delete { pos, old_text } => {
                Box::new((pos, old_text).shrink().map(|(p, t)| Change::Delete {
                    pos: p,
                    old_text: t,
                }))
            }
            Change::Replace {
                pos,
                old_text,
                new_text,
            } => Box::new(
                (pos, old_text, new_text)
                    .shrink()
                    .map(|(p, o, n)| Change::Replace {
                        pos: p,
                        old_text: o,
                        new_text: n,
                    }),
            ),
            Change::Compound(changes) => Box::new(changes.shrink().map(Change::Compound)),
        }
    }
}

quickcheck! {
    fn reverse_is_involution(change: Change) -> bool {
        change.reverse().reverse() == change
    }

    fn apply_insert_then_delete_restores(pos: u8, text: String) -> bool {
        let base = "abcdefghijklmnopqrstuvwxyz".to_string();
        let max_pos = base.chars().count();
        let pos = (pos as usize).min(max_pos);
        let mut s = base.clone();
        let insert = Change::Insert { pos, text: text.clone() };
        insert.apply_to_string(&mut s);
        let delete = Change::Delete { pos, old_text: text };
        delete.apply_to_string(&mut s);
        s == base
    }

    fn apply_replace_then_reverse_restores(base: String, pos: u8, len: u8, new_text: String) -> bool {
        let len_chars = base.chars().count();
        if len_chars == 0 {
            return true;
        }
        let pos = (pos as usize) % len_chars;
        let max_len = len_chars - pos;
        let len = (len as usize) % (max_len + 1);
        let old_text: String = base.chars().skip(pos).take(len).collect();

        let replace = Change::Replace {
            pos,
            old_text,
            new_text,
        };
        let mut s = base.clone();
        replace.apply_to_string(&mut s);
        replace.reverse().apply_to_string(&mut s);
        s == base
    }
}

#[test]
fn char_to_byte_ascii() {
    let s = "hello";
    assert_eq!(char_to_byte(s, 0), 0);
    assert_eq!(char_to_byte(s, 2), 2);
    assert_eq!(char_to_byte(s, 4), 4);
}

#[test]
fn char_to_byte_unicode() {
    let s = "héllo";
    // h(0) é(1) l(2) l(3) o(4)
    assert_eq!(char_to_byte(s, 0), 0);
    assert_eq!(char_to_byte(s, 1), 1);
    assert_eq!(char_to_byte(s, 2), 3);
    assert_eq!(char_to_byte(s, 3), 4);
    assert_eq!(char_to_byte(s, 4), 5);
}

#[test]
fn char_to_byte_beyond_end_returns_len() {
    assert_eq!(char_to_byte("abc", 10), 3);
}

#[test]
fn compound_apply_order() {
    let mut s = String::from("hello");
    let change = Change::Compound(vec![
        Change::Insert {
            pos: 5,
            text: " ".to_string(),
        },
        Change::Insert {
            pos: 6,
            text: "world".to_string(),
        },
    ]);
    change.apply_to_string(&mut s);
    assert_eq!(s, "hello world");
}

#[test]
fn reverse_simple_insert() {
    let change = Change::Insert {
        pos: 3,
        text: "abc".to_string(),
    };
    assert_eq!(
        change.reverse(),
        Change::Delete {
            pos: 3,
            old_text: "abc".to_string(),
        }
    );
}

#[test]
fn reverse_simple_delete() {
    let change = Change::Delete {
        pos: 1,
        old_text: "x".to_string(),
    };
    assert_eq!(
        change.reverse(),
        Change::Insert {
            pos: 1,
            text: "x".to_string(),
        }
    );
}

#[test]
fn reverse_replace_swaps_texts() {
    let change = Change::Replace {
        pos: 0,
        old_text: "old".to_string(),
        new_text: "new".to_string(),
    };
    assert_eq!(
        change.reverse(),
        Change::Replace {
            pos: 0,
            old_text: "new".to_string(),
            new_text: "old".to_string(),
        }
    );
}
