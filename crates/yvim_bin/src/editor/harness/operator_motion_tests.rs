//! Exhaustive operator+motion harness tests.
//!
//! These tests treat the editor as a black box: feed keys, inspect the buffer
//! text and cursor position. Every failure here is a user-visible editing bug.

use super::TestHarness;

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
// Delete + word motions
// -----------------------------------------------------------------------------

assert_keys!(delete_word_from_start, "hello world", "dw", "world", (0, 0));

assert_keys!(
    delete_word_from_whitespace,
    "hello world",
    "5ldw",
    "hello",
    (0, 4)
);

assert_keys!(
    delete_word_from_middle,
    "hello world",
    "2ldw",
    "heworld",
    (0, 2)
);

assert_keys!(delete_end_of_word, "hello world", "de", " world", (0, 0));

assert_keys!(delete_back_word, "hello world", "6ldb", "world", (0, 0));

assert_keys!(
    delete_two_words_from_whitespace,
    "  one two three",
    "d2w",
    "three",
    (0, 0)
);

assert_keys!(delete_three_chars, "hello world", "d3l", "lo world", (0, 0));

// -----------------------------------------------------------------------------
// Delete + line motions
// -----------------------------------------------------------------------------

assert_keys!(delete_to_end_of_line, "hello world", "2ld$", "he", (0, 1));

assert_keys!(
    delete_to_start_of_line,
    "hello world",
    "7ld0",
    "orld",
    (0, 0)
);

assert_keys!(
    delete_to_first_non_blank,
    "    hello world",
    "10ld^",
    "    world",
    (0, 4)
);

assert_keys!(
    delete_entire_line,
    "alpha\nbeta\ngamma",
    "dd",
    "beta\ngamma",
    (0, 0)
);

assert_keys!(
    delete_two_lines,
    "alpha\nbeta\ngamma",
    "2dd",
    "gamma",
    (0, 0)
);

// -----------------------------------------------------------------------------
// Delete + find/till motions
// -----------------------------------------------------------------------------

assert_keys!(delete_find_space, "hello world", "df ", "world", (0, 0));

assert_keys!(delete_till_space, "hello world", "dt ", " world", (0, 0));

// -----------------------------------------------------------------------------
// Delete + text objects
// -----------------------------------------------------------------------------

assert_keys!(delete_inner_word, "hello world", "diw", " world", (0, 0));

assert_keys!(delete_around_word, "hello world", "daw", "world", (0, 0));

assert_keys!(
    delete_inner_quote,
    "let x = \"hello\";",
    "10ldi\"",
    "let x = \"\";",
    (0, 9)
);

assert_keys!(
    delete_inner_quote_via_find,
    "let x = \"hello\";",
    "f\"di\"",
    "let x = \"\";",
    (0, 9)
);

assert_keys!(
    delete_inner_bracket,
    "foo(bar, baz)",
    "4ldi)",
    "foo()",
    (0, 4)
);

// -----------------------------------------------------------------------------
// Change + motions
// -----------------------------------------------------------------------------

assert_keys!(
    change_word,
    "hello world",
    "cwxyz<Esc>",
    "xyz world",
    (0, 2)
);

assert_keys!(
    change_to_end_of_line,
    "hello world",
    "2lc$xyz<Esc>",
    "hexyz",
    (0, 4)
);

assert_keys!(
    change_inner_word,
    "hello world",
    "ciwxyz<Esc>",
    "xyz world",
    (0, 2)
);

// -----------------------------------------------------------------------------
// Yank + paste (register round-trip)
// -----------------------------------------------------------------------------

assert_keys!(
    yank_word_then_paste_after,
    "hello world",
    "yiwep",
    "hellohello world",
    (0, 9)
);

assert_keys!(
    yank_to_end_then_paste,
    "hello world",
    "2ly$p",
    "helllo worldlo world",
    (0, 11)
);

// -----------------------------------------------------------------------------
// Shift / indent
// -----------------------------------------------------------------------------

assert_keys!(shift_right_line, "hello", ">>", "    hello", (0, 4));

assert_keys!(shift_left_line, "    hello", "<<", "hello", (0, 0));

// -----------------------------------------------------------------------------
// Multi-line motions
// -----------------------------------------------------------------------------

assert_keys!(
    delete_to_end_of_file,
    "alpha\nbeta\ngamma",
    "jdG",
    "alpha",
    (0, 0)
);

assert_keys!(
    delete_to_top_of_file,
    "alpha\nbeta\ngamma",
    "jdgg",
    "gamma",
    (0, 0)
);

// -----------------------------------------------------------------------------
// Visual-mode operator sanity checks
// -----------------------------------------------------------------------------

assert_keys!(visual_delete_word, "hello world", "vewd", "orld", (0, 0));
