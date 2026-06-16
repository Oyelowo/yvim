//! Broad headless integration tests for normal-mode editing.
//!
//! These tests exercise operators, motions, registers, visual mode, and mode
//! transitions through the public `TestHarness` API. They are intentionally
//! black-box: keys go in, buffer text / cursor / registers / mode come out.

use super::TestHarness;
use yvim_vim_engine::{Mode, VisualMode};
use yvim_vim_registers::RegisterType;

fn run(text: &str, keys: &str) -> (String, (usize, usize)) {
    let mut h = TestHarness::new(text);
    h.feed(keys);
    (h.text(), h.cursor())
}

macro_rules! assert_keys {
    ($name:ident, $text:expr, $keys:expr, $expected_text:expr, $expected_cursor:expr) => {
        #[test]
        fn $name() {
            let (text, cursor) = run($text, $keys);
            assert_eq!(text, $expected_text, "buffer text mismatch");
            assert_eq!(cursor, $expected_cursor, "cursor mismatch");
        }
    };
}

// -----------------------------------------------------------------------------
// Basic cursor motions
// -----------------------------------------------------------------------------

assert_keys!(move_right, "abc", "ll", "abc", (0, 2));
assert_keys!(move_left, "abc", "llh", "abc", (0, 1));
assert_keys!(move_down, "a\nb", "j", "a\nb", (1, 0));
assert_keys!(move_up, "a\nb", "jk", "a\nb", (0, 0));

assert_keys!(word_forward, "hello world", "w", "hello world", (0, 6));
assert_keys!(
    word_forward_twice,
    "one two three",
    "2w",
    "one two three",
    (0, 8)
);
assert_keys!(word_backward, "hello world", "$b", "hello world", (0, 6));
assert_keys!(word_end, "hello world", "e", "hello world", (0, 4));

assert_keys!(start_of_line, "    hello", "$0", "    hello", (0, 0));
assert_keys!(first_non_blank, "    hello", "$^", "    hello", (0, 4));
assert_keys!(end_of_line, "hello", "0$", "hello", (0, 4));

assert_keys!(goto_top, "a\nb\nc", "G", "a\nb\nc", (2, 0));
assert_keys!(goto_bottom, "a\nb\nc", "Ggg", "a\nb\nc", (0, 0));

assert_keys!(find_forward, "hello world", "fw", "hello world", (0, 6));
assert_keys!(till_forward, "hello world", "tw", "hello world", (0, 5));
assert_keys!(
    repeat_find_forward,
    "hello world",
    "fo;",
    "hello world",
    (0, 7)
);
assert_keys!(
    repeat_find_backward,
    "hello world",
    "fo,",
    "hello world",
    (0, 4)
);

// -----------------------------------------------------------------------------
// Delete operator + motions
// -----------------------------------------------------------------------------

assert_keys!(
    delete_to_end_of_line_alias,
    "hello world",
    "2lD",
    "he",
    (0, 1)
);
assert_keys!(
    delete_around_quote,
    "let x = \"hello\";",
    "10lda\"",
    "let x = ;",
    (0, 8)
);
assert_keys!(
    delete_inner_bracket_with_count,
    "foo(bar, baz)",
    "4ldi)",
    "foo()",
    (0, 4)
);
assert_keys!(delete_three_lines, "a\nb\nc\nd\ne", "3dd", "d\ne", (0, 0));

// -----------------------------------------------------------------------------
// Change operator + motions
// -----------------------------------------------------------------------------

assert_keys!(
    change_to_end_of_line_alias,
    "hello world",
    "2lCxyz<Esc>",
    "hexyz",
    (0, 4)
);
assert_keys!(change_line_alias, "hello world", "Sabc<Esc>", "abc", (0, 2));
assert_keys!(
    change_around_word,
    "hello world",
    "cawxyz<Esc>",
    "xyzworld",
    (0, 2)
);

// -----------------------------------------------------------------------------
// Yank + paste (register round-trips)
// -----------------------------------------------------------------------------

assert_keys!(
    yank_two_lines_paste,
    "a\nb\nc",
    "yyjp",
    "a\nb\na\nc",
    (2, 0)
);
assert_keys!(
    yank_word_paste_before,
    "hello world",
    "yiwWP",
    "hellohello world",
    (0, 4)
);
assert_keys!(yank_line_paste_above, "a\nb", "jyykP", "b\na\nb", (0, 0));
assert_keys!(
    yank_line_alias,
    "hello\nworld",
    "Yjp",
    "hello\nworld\nhello\n",
    (2, 0)
);
assert_keys!(
    yank_two_lines_with_count,
    "a\nb\nc\nd",
    "2yyp",
    "a\na\nb\nb\nc\nd",
    (1, 0)
);

// -----------------------------------------------------------------------------
// Case operators
// -----------------------------------------------------------------------------

assert_keys!(uppercase_word, "hello world", "gUiw", "HELLO world", (0, 0));
assert_keys!(lowercase_word, "HELLO world", "guiw", "hello world", (0, 0));
assert_keys!(swap_case_word, "Hello World", "g~iw", "hELLO World", (0, 0));

// -----------------------------------------------------------------------------
// Join lines
// -----------------------------------------------------------------------------

assert_keys!(join_lines, "hello\nworld", "J", "hello world", (0, 11));

// -----------------------------------------------------------------------------
// Visual mode
// -----------------------------------------------------------------------------

assert_keys!(visual_char_delete, "hello world", "vwd", "orld", (0, 0));
assert_keys!(visual_line_yank, "a\nb\nc", "jVyk", "a\nb\nc", (0, 0));
assert_keys!(visual_line_delete, "a\nb\nc", "jVd", "a\nc", (1, 0));
assert_keys!(visual_indent, "a\nb", "jV>", "a\n    b", (1, 4));

// -----------------------------------------------------------------------------
// Insert-mode entry points and mode state
// -----------------------------------------------------------------------------

#[test]
fn insert_before_cursor() {
    let mut h = TestHarness::new("hello");
    h.feed("ix<Esc>");
    assert_eq!(h.text(), "xhello");
    assert_eq!(h.cursor(), (0, 0));
    assert_eq!(h.mode(), Mode::Normal);
}

#[test]
fn insert_after_cursor() {
    let mut h = TestHarness::new("hello");
    h.feed("ax<Esc>");
    assert_eq!(h.text(), "hxello");
    assert_eq!(h.cursor(), (0, 1));
}

#[test]
fn insert_at_start_of_line() {
    let mut h = TestHarness::new("  hello");
    h.feed("Ix<Esc>");
    assert_eq!(h.text(), "  xhello");
    assert_eq!(h.cursor(), (0, 2));
}

#[test]
fn insert_at_end_of_line() {
    let mut h = TestHarness::new("hello");
    h.feed("Ax<Esc>");
    assert_eq!(h.text(), "hellox");
    assert_eq!(h.cursor(), (0, 5));
}

#[test]
fn open_line_below() {
    let mut h = TestHarness::new("hello");
    h.feed("ox<Esc>");
    assert_eq!(h.text(), "hello\nx");
    assert_eq!(h.cursor(), (1, 0));
}

#[test]
fn open_line_above() {
    let mut h = TestHarness::new("hello");
    h.feed("Ox<Esc>");
    assert_eq!(h.text(), "x\nhello");
    assert_eq!(h.cursor(), (0, 0));
}

#[test]
fn replace_mode() {
    let mut h = TestHarness::new("hello");
    h.feed("Rx<Esc>");
    assert_eq!(h.text(), "xello");
    assert_eq!(h.mode(), Mode::Normal);
}

// -----------------------------------------------------------------------------
// Registers
// -----------------------------------------------------------------------------

#[test]
fn delete_populates_unnamed_register() {
    let mut h = TestHarness::new("hello world");
    h.feed("diw");
    assert_eq!(h.register_text('"'), "hello");
    assert_eq!(h.register_type('"'), Some(RegisterType::Charwise));
}

#[test]
fn yank_line_populates_unnamed_linewise() {
    let mut h = TestHarness::new("hello\nworld");
    h.feed("yy");
    assert_eq!(h.register_text('"'), "hello\n");
    assert_eq!(h.register_type('"'), Some(RegisterType::Linewise));
}

#[test]
fn named_register_round_trip() {
    let mut h = TestHarness::new("alpha beta");
    h.feed("\"ayiw");
    assert_eq!(h.register_text('a'), "alpha");
    h.feed("w\"ap");
    assert_eq!(h.text(), "alpha balphaeta");
}

#[test]
fn named_register_append() {
    let mut h = TestHarness::new("one two");
    h.feed("\"ayiw");
    h.feed("w\"Ayiw");
    assert_eq!(h.register_text('a'), "onetwo");
}

#[test]
fn numbered_register_zero_holds_last_yank() {
    let mut h = TestHarness::new("one\ntwo\nthree");
    h.feed("yy");
    h.feed("jdd");
    assert_eq!(h.register_text('0'), "one\n");
    assert_eq!(h.register_text('1'), "two\n");
}

// -----------------------------------------------------------------------------
// Mode transitions
// -----------------------------------------------------------------------------

#[test]
fn visual_char_mode_transition() {
    let mut h = TestHarness::new("hello");
    h.feed("v");
    assert_eq!(h.mode(), Mode::Visual(VisualMode::Char));
    h.feed("<Esc>");
    assert_eq!(h.mode(), Mode::Normal);
}

#[test]
fn visual_line_mode_transition() {
    let mut h = TestHarness::new("hello");
    h.feed("V");
    assert_eq!(h.mode(), Mode::Visual(VisualMode::Line));
    h.feed("<Esc>");
    assert_eq!(h.mode(), Mode::Normal);
}

#[test]
fn command_line_mode_transition() {
    let mut h = TestHarness::new("hello");
    h.feed(":");
    assert!(h.mode().is_command_line());
    h.feed("<Esc>");
    assert_eq!(h.mode(), Mode::Normal);
}

// -----------------------------------------------------------------------------
// Selection state
// -----------------------------------------------------------------------------

#[test]
fn visual_selection_spans_word() {
    let mut h = TestHarness::new("hello world");
    h.feed("ve");
    let sel = h.visual_selection().expect("selection expected");
    assert_eq!((sel.anchor_line, sel.anchor_col), (0, 0));
    assert_eq!((sel.cursor_line, sel.cursor_col), (0, 4));
}

#[test]
fn visual_line_selects_entire_line() {
    let mut h = TestHarness::new("hello world");
    h.feed("V");
    let sel = h.visual_selection().expect("selection expected");
    assert_eq!(sel.mode, VisualMode::Line);
    assert_eq!((sel.anchor_line, sel.anchor_col), (0, 0));
}
