//! Additional tests and quickcheck properties for `yvim_vim_operators`.

use crate::*;
use quickcheck::{Arbitrary, Gen, TestResult, quickcheck};

fn ctx<'a>(
    lines: &'a [String],
    start_line: usize,
    start_col: usize,
    end_line: usize,
    end_col: usize,
    inclusive: bool,
    linewise: bool,
) -> OperatorContext<'a> {
    OperatorContext {
        lines,
        start_line,
        start_col,
        end_line,
        end_col,
        inclusive,
        linewise,
    }
}

/// Reconstruct the line vector that produced `text` via `lines.join("\n")`.
/// `str::lines()` drops a trailing empty line, so we split on `'\n'` directly.
fn split_lines(text: &str) -> Vec<String> {
    if text.is_empty() {
        return Vec::new();
    }
    text.split('\n').map(|s| s.to_string()).collect()
}

// =============================================================================
// Unit tests covering public-API gaps and edge cases
// =============================================================================

#[test]
fn selected_text_empty_buffer() {
    let owned: Vec<String> = vec![];
    let c = ctx(&owned, 0, 0, 0, 0, true, true);
    assert_eq!(c.selected_text(), "");
}

#[test]
fn selected_text_linewise_includes_trailing_newline() {
    let owned: Vec<String> = vec!["hello".to_string(), "world".to_string()];
    let c = ctx(&owned, 0, 0, 1, 0, false, true);
    assert_eq!(c.selected_text(), "hello\nworld\n");
}

#[test]
fn selected_text_charwise_multiline() {
    let owned: Vec<String> = vec!["hello".to_string(), "world".to_string()];
    // Select "llo\nwor" (exclusive at end col 3 on second line).
    let c = ctx(&owned, 0, 2, 1, 3, false, false);
    assert_eq!(c.selected_text(), "llo\nwor");
}

#[test]
fn selected_text_inclusive_vs_exclusive_same_line() {
    let owned: Vec<String> = vec!["hello".to_string()];
    let inclusive = ctx(&owned, 0, 0, 0, 2, true, false);
    let exclusive = ctx(&owned, 0, 0, 0, 3, false, false);
    assert_eq!(inclusive.selected_text(), exclusive.selected_text());
    assert_eq!(inclusive.selected_text(), "hel");
}

#[test]
fn selected_text_start_col_after_end_col_same_line_returns_empty() {
    let owned: Vec<String> = vec!["hello".to_string()];
    let c = ctx(&owned, 0, 4, 0, 1, true, false);
    assert_eq!(c.selected_text(), "");
}

#[test]
fn selected_text_columns_beyond_line_length_are_clamped() {
    let owned: Vec<String> = vec!["hi".to_string()];
    let c = ctx(&owned, 0, 0, 0, 100, true, false);
    assert_eq!(c.selected_text(), "hi");
}

#[test]
fn delete_charwise_multiline() {
    let owned: Vec<String> = vec!["hello".to_string(), "world".to_string()];
    let c = ctx(&owned, 0, 2, 1, 2, false, false);
    let r = op_delete(&c);
    // Charwise multi-line delete joins the remaining prefix/suffix without a newline.
    assert_eq!(r.new_text, "herld");
    assert_eq!(r.yanked_text, Some("llo\nwo".to_string()));
}

#[test]
fn delete_charwise_empty_range_is_noop() {
    let owned: Vec<String> = vec!["hello".to_string()];
    let c = ctx(&owned, 0, 2, 0, 2, false, false);
    let r = op_delete(&c);
    assert_eq!(r.new_text, "hello");
    assert_eq!(r.yanked_text, Some("".to_string()));
}

#[test]
fn delete_charwise_start_after_end_is_noop() {
    let owned: Vec<String> = vec!["hello".to_string()];
    let c = ctx(&owned, 0, 4, 0, 1, true, false);
    let r = op_delete(&c);
    assert_eq!(r.new_text, "hello");
    assert_eq!(r.yanked_text, Some("".to_string()));
}

#[test]
fn delete_linewise_all_lines_leaves_empty_buffer() {
    let owned: Vec<String> = vec!["hello".to_string(), "world".to_string()];
    let c = ctx(&owned, 0, 0, 1, 0, false, true);
    let r = op_delete(&c);
    assert_eq!(r.new_text, "");
    assert_eq!(r.yanked_text, Some("hello\nworld\n".to_string()));
    assert_eq!(r.cursor_line, 0);
    assert_eq!(r.cursor_col, 0);
}

#[test]
fn delete_linewise_cursor_skips_leading_whitespace() {
    let owned: Vec<String> = vec![
        "  hello".to_string(),
        "    world".to_string(),
        "x".to_string(),
    ];
    let c = ctx(&owned, 0, 0, 1, 0, false, true);
    let r = op_delete(&c);
    assert_eq!(r.new_text, "x");
    assert_eq!(r.cursor_line, 0);
    assert_eq!(r.cursor_col, 0);
}

#[test]
fn change_is_delete_with_yank() {
    let owned: Vec<String> = vec!["hello world".to_string()];
    let c = ctx(&owned, 0, 0, 0, 4, true, false);
    let deleted = op_delete(&c);
    let changed = op_change(&c);
    assert_eq!(changed.new_text, deleted.new_text);
    assert_eq!(changed.cursor_line, deleted.cursor_line);
    assert_eq!(changed.cursor_col, deleted.cursor_col);
    assert_eq!(changed.yanked_text, deleted.yanked_text);
}

#[test]
fn yank_linewise_includes_trailing_newline() {
    let owned: Vec<String> = vec!["hello".to_string(), "world".to_string()];
    let c = ctx(&owned, 0, 0, 1, 0, false, true);
    let r = op_yank(&c);
    assert_eq!(r.yanked_text, Some("hello\nworld\n".to_string()));
    assert_eq!(r.new_text, "hello\nworld");
}

#[test]
fn yank_charwise_no_newline() {
    let owned: Vec<String> = vec!["hello".to_string(), "world".to_string()];
    let c = ctx(&owned, 0, 0, 0, 2, true, false);
    let r = op_yank(&c);
    assert_eq!(r.yanked_text, Some("hel".to_string()));
}

#[test]
fn shift_right_zero_width_is_noop() {
    let owned: Vec<String> = vec!["hello".to_string()];
    let c = ctx(&owned, 0, 0, 0, 0, true, true);
    let r = op_shift_right(&c, 0);
    assert_eq!(r.new_text, "hello");
    assert_eq!(r.cursor_col, 0);
}

#[test]
fn shift_left_with_tabs_removes_whitespace() {
    let owned: Vec<String> = vec!["\t\thello".to_string()];
    let c = ctx(&owned, 0, 0, 0, 0, true, true);
    let r = op_shift_left(&c, 2);
    // Both leading tab characters are removed (each counts as one whitespace char).
    assert_eq!(r.new_text, "hello");
    assert_eq!(r.cursor_col, 0);
}

#[test]
fn shift_left_does_not_remove_non_whitespace() {
    let owned: Vec<String> = vec!["hello".to_string()];
    let c = ctx(&owned, 0, 0, 0, 0, true, true);
    let r = op_shift_left(&c, 4);
    assert_eq!(r.new_text, "hello");
    assert_eq!(r.cursor_col, 0);
}

#[test]
fn indent_expandtab_vs_no_expandtab() {
    let owned: Vec<String> = vec!["if true {".to_string(), "    hello".to_string()];
    let c = ctx(&owned, 1, 0, 1, 0, false, true);
    let expanded = op_indent(&c, 2, true);
    assert_eq!(expanded.new_text, "if true {\n  hello");
    let tabbed = op_indent(&c, 2, false);
    assert_eq!(tabbed.new_text, "if true {\n\thello");
}

#[test]
fn indent_closing_brace_reduces_level() {
    let owned: Vec<String> = vec!["{".to_string(), "    x".to_string(), "}".to_string()];
    let c = ctx(&owned, 2, 0, 2, 0, false, true);
    let r = op_indent(&c, 2, true);
    assert_eq!(r.new_text, "{\n    x\n}");
}

#[test]
fn indent_first_line_uses_level_zero() {
    let owned: Vec<String> = vec!["    hello".to_string()];
    let c = ctx(&owned, 0, 0, 0, 0, false, true);
    let r = op_indent(&c, 2, true);
    assert_eq!(r.new_text, "hello");
}

#[test]
fn lower_case_linewise() {
    let owned: Vec<String> = vec!["Hello".to_string(), "World".to_string()];
    let c = ctx(&owned, 0, 0, 1, 0, false, true);
    let r = op_lower_case(&c);
    assert_eq!(r.new_text, "hello\nworld");
}

#[test]
fn swap_case_linewise() {
    let owned: Vec<String> = vec!["Hello".to_string(), "World".to_string()];
    let c = ctx(&owned, 0, 0, 1, 0, false, true);
    let r = op_swap_case(&c);
    assert_eq!(r.new_text, "hELLO\nwORLD");
}

#[test]
fn swap_case_non_alphabetic_unchanged() {
    let owned: Vec<String> = vec!["123 !@#".to_string()];
    let c = ctx(&owned, 0, 0, 0, 6, true, false);
    let r = op_swap_case(&c);
    assert_eq!(r.new_text, "123 !@#");
}

#[test]
fn case_operators_start_after_end_same_line_noop() {
    let owned: Vec<String> = vec!["hello".to_string()];
    let c = ctx(&owned, 0, 4, 0, 1, true, false);
    assert_eq!(op_upper_case(&c).new_text, "hello");
    assert_eq!(op_lower_case(&c).new_text, "hello");
    assert_eq!(op_swap_case(&c).new_text, "hello");
}

#[test]
fn case_operators_empty_buffer() {
    let owned: Vec<String> = vec![];
    let c = ctx(&owned, 0, 0, 0, 0, true, true);
    assert_eq!(op_upper_case(&c).new_text, "");
    assert_eq!(op_lower_case(&c).new_text, "");
    assert_eq!(op_swap_case(&c).new_text, "");
}

#[test]
fn join_without_space() {
    let owned: Vec<String> = vec!["hello".to_string(), "world".to_string()];
    let c = ctx(&owned, 0, 0, 1, 0, false, true);
    let r = op_join(&c, false);
    assert_eq!(r.new_text, "helloworld");
    assert_eq!(r.cursor_col, 10);
}

#[test]
fn join_trims_trailing_whitespace() {
    let owned: Vec<String> = vec!["hello  ".to_string(), "  world".to_string()];
    let c = ctx(&owned, 0, 0, 1, 0, false, true);
    let r = op_join(&c, true);
    // The implementation joins with a space and then trims the *end* of the
    // joined string. Internal whitespace coming from the operands is preserved.
    assert_eq!(r.new_text, "hello     world");
}

#[test]
fn join_multiple_lines() {
    let owned: Vec<String> = vec!["a".to_string(), "b".to_string(), "c".to_string()];
    let c = ctx(&owned, 0, 0, 2, 0, false, true);
    let r = op_join(&c, true);
    assert_eq!(r.new_text, "a b c");
}

#[test]
fn join_cursor_at_end_of_joined_line() {
    let owned: Vec<String> = vec!["hello".to_string(), "world".to_string()];
    let c = ctx(&owned, 0, 0, 1, 0, false, true);
    let r = op_join(&c, true);
    assert_eq!(r.cursor_line, 0);
    assert_eq!(r.cursor_col, 11);
}

#[test]
fn format_textwidth_zero_puts_each_word_on_own_line() {
    let owned: Vec<String> = vec!["a b c".to_string()];
    let c = ctx(&owned, 0, 0, 0, 4, true, true);
    let r = op_format(&c, 0);
    assert_eq!(r.new_text, "a\nb\nc");
}

#[test]
fn format_long_word_longer_than_textwidth_stays_single_line() {
    let owned: Vec<String> = vec!["supercalifragilistic".to_string()];
    let c = ctx(&owned, 0, 0, 0, 19, true, true);
    let r = op_format(&c, 5);
    assert_eq!(r.new_text, "supercalifragilistic");
}

#[test]
fn format_preserves_blank_lines_as_paragraph_separators() {
    let owned: Vec<String> = vec![
        "one two".to_string(),
        "".to_string(),
        "three four".to_string(),
    ];
    let c = ctx(&owned, 0, 0, 2, 0, false, true);
    let r = op_format(&c, 80);
    assert_eq!(r.new_text, "one two\n\nthree four");
}

#[test]
fn format_empty_buffer() {
    let owned: Vec<String> = vec![];
    let c = ctx(&owned, 0, 0, 0, 0, true, true);
    let r = op_format(&c, 10);
    assert_eq!(r.new_text, "");
}

#[test]
fn filter_various_commands_all_return_error() {
    let owned: Vec<String> = vec!["hello".to_string()];
    let c = ctx(&owned, 0, 0, 0, 4, true, false);
    for cmd in ["cat", "tr a-z A-Z", "sort", ""] {
        assert_eq!(
            op_filter(&c, cmd),
            Err(OperatorError::ExternalCommandNotSupported)
        );
    }
}

#[test]
fn fold_open_close_return_same_result() {
    let owned: Vec<String> = vec!["a".to_string(), "b".to_string()];
    let c = ctx(&owned, 0, 0, 1, 0, false, true);
    let f = op_fold(&c).unwrap();
    let o = op_fold_open(&c).unwrap();
    let close = op_fold_close(&c).unwrap();
    assert_eq!(f.new_text, o.new_text);
    assert_eq!(o.new_text, close.new_text);
    assert_eq!(f.cursor_line, o.cursor_line);
    assert_eq!(o.cursor_line, close.cursor_line);
}

#[test]
fn add_surround_charwise_start_after_end_inserts_empty_pair() {
    let owned: Vec<String> = vec!["hello".to_string()];
    let c = ctx(&owned, 0, 4, 0, 1, true, false);
    let r = op_add_surround(&c, '"').unwrap();
    assert_eq!(r.new_text, "hell\"\"llo");
}

#[test]
fn add_surround_linewise_empty_line() {
    let owned: Vec<String> = vec!["".to_string()];
    let c = ctx(&owned, 0, 0, 0, 0, false, true);
    let r = op_add_surround(&c, '"').unwrap();
    assert_eq!(r.new_text, "\"\"");
    assert_eq!(r.cursor_col, 1);
}

#[test]
fn delete_surround_handles_nested_pairs() {
    let owned: Vec<String> = vec!["((hello))".to_string()];
    let c = ctx(&owned, 0, 0, 0, 8, true, false);
    let r = op_delete_surround(&c).unwrap();
    assert_eq!(r.new_text, "(hello)");
}

#[test]
fn change_surround_handles_nested_pairs() {
    let owned: Vec<String> = vec!["((hello))".to_string()];
    let c = ctx(&owned, 0, 0, 0, 8, true, false);
    let r = op_change_surround(&c, '(', '[').unwrap();
    // Only the outermost pair is changed.
    assert_eq!(r.new_text, "[(hello)]");
}

#[test]
fn delete_surround_no_matching_pair_noop() {
    let owned: Vec<String> = vec!["hello".to_string()];
    let c = ctx(&owned, 0, 0, 0, 4, true, false);
    let r = op_delete_surround(&c).unwrap();
    assert_eq!(r.new_text, "hello");
}

#[test]
fn change_surround_to_same_delimiter_is_identity() {
    let owned: Vec<String> = vec!["(hello)".to_string()];
    let c = ctx(&owned, 0, 0, 0, 6, true, false);
    let r = op_change_surround(&c, '(', '(').unwrap();
    assert_eq!(r.new_text, "(hello)");
}

#[test]
fn all_delimiter_pairs_are_recognized() {
    let owned: Vec<String> = vec!["hello".to_string()];
    let c = ctx(&owned, 0, 0, 0, 4, true, false);
    for delim in ['(', ')', '[', ']', '{', '}', '<', '>', '"', '\'', '`'] {
        op_add_surround(&c, delim).expect("delimiter should be valid");
    }
}

// =============================================================================
// QuickCheck properties
// =============================================================================

/// A randomly-generated operator context.
///
/// The generated text is ASCII-only so that case-swap properties hold
/// (Unicode case mappings are not always bijective, e.g. German ß).
#[derive(Clone, Debug)]
struct Ctx(OperatorContext<'static>);

impl Arbitrary for Ctx {
    fn arbitrary(g: &mut Gen) -> Self {
        let num_lines = usize::arbitrary(g) % 6;
        let lines: Vec<String> = (0..num_lines)
            .map(|_| {
                let len = usize::arbitrary(g) % 16;
                (0..len)
                    .map(|_| (b'a' + (u8::arbitrary(g) % 26)) as char)
                    .collect()
            })
            .collect();
        let lines: &'static [String] = Box::leak(lines.into_boxed_slice());
        Ctx(OperatorContext {
            lines,
            start_line: usize::arbitrary(g) % 8,
            start_col: usize::arbitrary(g) % 24,
            end_line: usize::arbitrary(g) % 8,
            end_col: usize::arbitrary(g) % 24,
            inclusive: bool::arbitrary(g),
            linewise: bool::arbitrary(g),
        })
    }
}

#[test]
fn upper_case_idempotent_exhaustive_small() {
    let strings: Vec<String> = vec!["".to_string(), "a".to_string(), "ab".to_string()];
    let line_sets: Vec<Vec<String>> = vec![
        vec![],
        vec![strings[0].clone()],
        vec![strings[1].clone()],
        vec![strings[2].clone()],
        vec![strings[1].clone(), strings[0].clone()],
        vec![strings[0].clone(), strings[1].clone()],
        vec![strings[1].clone(), strings[2].clone()],
        vec![strings[2].clone(), strings[1].clone()],
    ];
    for lines in &line_sets {
        for &start_line in &[0usize, 1, 2] {
            for &start_col in &[0usize, 1, 2] {
                for &end_line in &[0usize, 1, 2] {
                    for &end_col in &[0usize, 1, 2] {
                        for &inclusive in &[false, true] {
                            for &linewise in &[false, true] {
                                let ctx = OperatorContext {
                                    lines,
                                    start_line,
                                    start_col,
                                    end_line,
                                    end_col,
                                    inclusive,
                                    linewise,
                                };
                                let once = op_upper_case(&ctx);
                                let lines2: Vec<String> = split_lines(&once.new_text);
                                let ctx2 = OperatorContext {
                                    lines: &lines2,
                                    start_line,
                                    start_col,
                                    end_line,
                                    end_col,
                                    inclusive,
                                    linewise,
                                };
                                let twice = op_upper_case(&ctx2);
                                if once.new_text != twice.new_text {
                                    panic!(
                                        "FAIL upper\nlines: {:?}\nctx: {:?}\nonce: {:?}\nlines2: {:?}\ntwice: {:?}",
                                        lines, ctx, once, lines2, twice
                                    );
                                }
                            }
                        }
                    }
                }
            }
        }
    }
}

quickcheck! {
    fn prop_yank_preserves_text(ctx: Ctx) -> bool {
        op_yank(&ctx.0).new_text == ctx.0.lines.join("\n")
    }

    fn prop_fold_preserves_text(ctx: Ctx) -> TestResult {
        let original = ctx.0.lines.join("\n");
        let folded = match op_fold(&ctx.0) {
            Ok(r) => r,
            Err(_) => return TestResult::discard(),
        };
        let open = match op_fold_open(&ctx.0) {
            Ok(r) => r,
            Err(_) => return TestResult::discard(),
        };
        let close = match op_fold_close(&ctx.0) {
            Ok(r) => r,
            Err(_) => return TestResult::discard(),
        };
        if folded.new_text == original && open.new_text == original && close.new_text == original {
            TestResult::passed()
        } else {
            TestResult::failed()
        }
    }

    fn prop_upper_case_idempotent(ctx: Ctx) -> TestResult {
        let once = op_upper_case(&ctx.0);
        let lines: Vec<String> = split_lines(&once.new_text);
        let leaked: &'static [String] = Box::leak(lines.into_boxed_slice());
        let ctx2 = OperatorContext { lines: leaked, ..ctx.0 };
        let twice = op_upper_case(&ctx2);
        if once.new_text == twice.new_text {
            TestResult::passed()
        } else {
            TestResult::failed()
        }
    }

    fn prop_lower_case_idempotent(ctx: Ctx) -> TestResult {
        let once = op_lower_case(&ctx.0);
        let lines: Vec<String> = split_lines(&once.new_text);
        let leaked: &'static [String] = Box::leak(lines.into_boxed_slice());
        let ctx2 = OperatorContext { lines: leaked, ..ctx.0 };
        let twice = op_lower_case(&ctx2);
        if once.new_text == twice.new_text {
            TestResult::passed()
        } else {
            TestResult::failed()
        }
    }

    fn prop_swap_case_involution(ctx: Ctx) -> TestResult {
        // ASCII-only input guarantees to_uppercase/to_lowercase are bijective.
        let once = op_swap_case(&ctx.0);
        let lines: Vec<String> = split_lines(&once.new_text);
        let leaked: &'static [String] = Box::leak(lines.into_boxed_slice());
        let ctx2 = OperatorContext { lines: leaked, ..ctx.0 };
        let twice = op_swap_case(&ctx2);
        if twice.new_text == ctx.0.lines.join("\n") {
            TestResult::passed()
        } else {
            TestResult::failed()
        }
    }

    fn prop_shift_right_then_left_roundtrip(ctx: Ctx) -> TestResult {
        let shifted = op_shift_right(&ctx.0, 4);
        let lines: Vec<String> = split_lines(&shifted.new_text);
        let leaked: &'static [String] = Box::leak(lines.into_boxed_slice());
        let ctx2 = OperatorContext { lines: leaked, ..ctx.0 };
        let unshifted = op_shift_left(&ctx2, 4);
        if unshifted.new_text == ctx.0.lines.join("\n") {
            TestResult::passed()
        } else {
            TestResult::failed()
        }
    }

    fn prop_delete_yank_and_change_agree_on_selected_text(ctx: Ctx) -> bool {
        let expected = ctx.0.selected_text();
        op_delete(&ctx.0).yanked_text == Some(expected.clone())
            && op_yank(&ctx.0).yanked_text == Some(expected.clone())
            && op_change(&ctx.0).yanked_text == Some(expected)
    }

    fn prop_filter_always_returns_external_command_error(ctx: Ctx) -> bool {
        op_filter(&ctx.0, "cat") == Err(OperatorError::ExternalCommandNotSupported)
    }

    fn prop_add_surround_increases_single_line_char_count_by_two(ctx: Ctx) -> TestResult {
        let (sl, sc, el, ec, has_lines) = ctx.0.clamped();
        if !has_lines || ctx.0.linewise || sl != el {
            return TestResult::discard();
        }
        let line = &ctx.0.lines[sl];
        let chars: Vec<char> = line.chars().collect();
        let end = if ctx.0.inclusive { ec + 1 } else { ec };
        let end = end.min(chars.len());
        let start = sc.min(chars.len());
        if start >= end {
            return TestResult::discard();
        }
        let result = match op_add_surround(&ctx.0, '"') {
            Ok(r) => r,
            Err(_) => return TestResult::discard(),
        };
        let original_count: usize = ctx.0.lines.iter().map(|l| l.chars().count()).sum();
        let new_count: usize = result.new_text.lines().map(|l| l.chars().count()).sum();
        if new_count == original_count + 2 {
            TestResult::passed()
        } else {
            TestResult::failed()
        }
    }

    fn prop_delete_surround_never_increases_length(ctx: Ctx) -> TestResult {
        let (sl, _sc, el, _ec, has_lines) = ctx.0.clamped();
        if !has_lines || ctx.0.linewise || sl != el {
            return TestResult::discard();
        }
        let result = match op_delete_surround(&ctx.0) {
            Ok(r) => r,
            Err(_) => return TestResult::discard(),
        };
        let original_count: usize = ctx.0.lines.iter().map(|l| l.chars().count()).sum();
        let new_count: usize = result.new_text.lines().map(|l| l.chars().count()).sum();
        if new_count <= original_count {
            TestResult::passed()
        } else {
            TestResult::failed()
        }
    }

    fn prop_change_surround_to_same_delimiter_is_identity(ctx: Ctx) -> TestResult {
        let (sl, _sc, el, _ec, has_lines) = ctx.0.clamped();
        if !has_lines || ctx.0.linewise || sl != el {
            return TestResult::discard();
        }
        let result = match op_change_surround(&ctx.0, '(', '(') {
            Ok(r) => r,
            Err(_) => return TestResult::discard(),
        };
        if result.new_text == ctx.0.lines.join("\n") {
            TestResult::passed()
        } else {
            TestResult::failed()
        }
    }
}
