//! yvim_vim_operators — Vim operator implementations (delete, change, yank, shift, case, join, format, filter, fold, surround).

pub mod delete;
pub mod filter;
pub mod fold;
pub mod modify;
pub mod surround;
pub mod types;

pub use delete::*;
pub use filter::*;
pub use fold::*;
pub use modify::*;
pub use surround::*;
pub use types::*;

#[cfg(test)]
mod property_tests;

#[cfg(test)]
mod tests {
    use super::*;

    fn ctx(
        lines: &[String],
        sline: usize,
        scol: usize,
        eline: usize,
        ecol: usize,
        inclusive: bool,
        linewise: bool,
    ) -> OperatorContext<'_> {
        OperatorContext {
            lines,
            start_line: sline,
            start_col: scol,
            end_line: eline,
            end_col: ecol,
            inclusive,
            linewise,
        }
    }

    #[test]
    fn test_delete() {
        let owned: Vec<String> = vec!["hello world".to_string()];
        let c = ctx(&owned, 0, 0, 0, 4, true, false);
        let r = op_delete(&c);
        assert_eq!(r.new_text, " world");
    }

    #[test]
    fn test_yank() {
        let owned: Vec<String> = vec!["hello world".to_string()];
        let c = ctx(&owned, 0, 0, 0, 4, true, false);
        let r = op_yank(&c);
        assert_eq!(r.yanked_text, Some("hello".to_string()));
        assert_eq!(r.new_text, "hello world");
    }

    #[test]
    fn test_shift() {
        let owned: Vec<String> = vec!["hello".to_string(), "world".to_string()];
        let c = ctx(&owned, 0, 0, 1, 0, false, true);
        let r = op_shift_right(&c, 2);
        assert_eq!(r.new_text, "  hello\n  world");
    }

    #[test]
    fn test_case() {
        let owned: Vec<String> = vec!["Hello World".to_string()];
        let c = ctx(&owned, 0, 0, 0, 4, true, false);
        let r = op_upper_case(&c);
        assert_eq!(r.new_text, "HELLO World");
    }

    #[test]
    fn test_join() {
        let owned: Vec<String> = vec!["hello".to_string(), "world".to_string()];
        let c = ctx(&owned, 0, 0, 1, 0, false, true);
        let r = op_join(&c, true);
        assert_eq!(r.new_text, "hello world");
    }

    #[test]
    fn test_format() {
        let owned: Vec<String> = vec!["hello world foo bar baz qux".to_string()];
        let c = ctx(&owned, 0, 0, 0, 26, true, true);
        let r = op_format(&c, 10);
        assert!(r.new_text.contains("hello\nworld"));
    }

    // --- Bounds-checking tests ---

    #[test]
    fn test_delete_out_of_bounds() {
        let owned: Vec<String> = vec!["hello".to_string()];
        let c = ctx(&owned, 5, 0, 10, 0, true, true);
        let r = op_delete(&c);
        assert_eq!(r.new_text, "");
        assert_eq!(r.yanked_text, Some("hello\n".to_string()));
    }

    #[test]
    fn test_delete_empty_buffer() {
        let owned: Vec<String> = vec![];
        let c = ctx(&owned, 0, 0, 0, 0, true, true);
        let r = op_delete(&c);
        assert_eq!(r.new_text, "");
        assert_eq!(r.yanked_text, Some("".to_string()));
    }

    #[test]
    fn test_shift_right_out_of_bounds() {
        let owned: Vec<String> = vec!["hello".to_string()];
        let c = ctx(&owned, 2, 0, 5, 0, true, true);
        let r = op_shift_right(&c, 2);
        assert_eq!(r.new_text, "  hello");
    }

    #[test]
    fn test_shift_left_out_of_bounds() {
        let owned: Vec<String> = vec!["  hello".to_string()];
        let c = ctx(&owned, 2, 0, 5, 0, true, true);
        let r = op_shift_left(&c, 2);
        assert_eq!(r.new_text, "hello");
    }

    #[test]
    fn test_shift_left_adjusts_cursor_by_actual_removed() {
        // Only one leading space exists, so the cursor should move by 1, not 4.
        let owned: Vec<String> = vec![" hello".to_string()];
        let c = ctx(&owned, 0, 3, 0, 0, false, true);
        let r = op_shift_left(&c, 4);
        assert_eq!(r.new_text, "hello");
        assert_eq!(r.cursor_col, 2);
    }

    #[test]
    fn test_join_out_of_bounds() {
        let owned: Vec<String> = vec!["hello".to_string(), "world".to_string()];
        let c = ctx(&owned, 5, 0, 10, 0, true, true);
        let r = op_join(&c, true);
        assert_eq!(r.new_text, "hello\nworld");
    }

    #[test]
    fn test_format_out_of_bounds() {
        let owned: Vec<String> = vec!["hello world".to_string()];
        let c = ctx(&owned, 5, 0, 10, 0, true, true);
        let r = op_format(&c, 5);
        assert_eq!(r.new_text, "hello\nworld");
    }

    #[test]
    fn test_case_out_of_bounds() {
        let owned: Vec<String> = vec!["hello".to_string()];
        let c = ctx(&owned, 5, 0, 10, 0, true, true);
        let r = op_upper_case(&c);
        assert_eq!(r.new_text, "HELLO");
    }

    #[test]
    fn test_start_line_greater_than_end_line() {
        let owned: Vec<String> = vec!["hello".to_string(), "world".to_string()];
        let c = ctx(&owned, 1, 0, 0, 0, true, true);
        let r = op_delete(&c);
        assert_eq!(r.new_text, "hello");
        assert_eq!(r.yanked_text, Some("world\n".to_string()));
    }

    #[test]
    fn test_format_multibyte() {
        let owned: Vec<String> = vec!["αβγ δε ζη θι".to_string()];
        let c = ctx(&owned, 0, 0, 0, 10, true, true);
        let r = op_format(&c, 5);
        let lines: Vec<&str> = r.new_text.lines().collect();
        assert!(
            lines.len() > 1,
            "expected wrapping for multi-byte chars, got: {:?}",
            r.new_text
        );
    }

    // --- Edge-case tests ---

    #[test]
    fn test_op_delete_empty_buffer() {
        let owned: Vec<String> = vec![];
        let c = ctx(&owned, 0, 0, 0, 0, true, true);
        let r = op_delete(&c);
        assert_eq!(r.new_text, "");
        assert_eq!(r.yanked_text, Some("".to_string()));
        assert_eq!(r.cursor_line, 0);
        assert_eq!(r.cursor_col, 0);
    }

    #[test]
    fn test_delete_single_line() {
        let owned: Vec<String> = vec!["hello".to_string()];
        let c = ctx(&owned, 0, 0, 0, 4, true, false);
        let r = op_delete(&c);
        assert_eq!(r.new_text, "");
        assert_eq!(r.yanked_text, Some("hello".to_string()));
    }

    #[test]
    fn test_change_preserves_yank() {
        let owned: Vec<String> = vec!["hello world".to_string()];
        let c = ctx(&owned, 0, 0, 0, 4, true, false);
        let r = op_change(&c);
        assert_eq!(r.new_text, " world");
        assert_eq!(r.yanked_text, Some("hello".to_string()));
    }

    #[test]
    fn test_yank_multibyte() {
        let owned: Vec<String> = vec!["αβγ δε".to_string()];
        let c = ctx(&owned, 0, 0, 0, 2, true, false);
        let r = op_yank(&c);
        assert_eq!(r.yanked_text, Some("αβγ".to_string()));
        assert_eq!(r.new_text, "αβγ δε");
    }

    #[test]
    fn test_shift_left_at_zero() {
        let owned: Vec<String> = vec!["hello".to_string()];
        let c = ctx(&owned, 0, 0, 0, 0, true, true);
        let r = op_shift_left(&c, 2);
        assert_eq!(r.new_text, "hello");
        assert_eq!(r.cursor_col, 0);
    }

    #[test]
    fn test_join_single_line_noop() {
        let owned: Vec<String> = vec!["hello".to_string()];
        let c = ctx(&owned, 0, 0, 0, 0, true, true);
        let r = op_join(&c, true);
        assert_eq!(r.new_text, "hello");
    }

    #[test]
    fn test_format_empty_selection() {
        let owned: Vec<String> = vec!["".to_string()];
        let c = ctx(&owned, 0, 0, 0, 0, true, true);
        let r = op_format(&c, 10);
        assert_eq!(r.new_text, "");
    }

    #[test]
    fn test_upper_case_multibyte() {
        let owned: Vec<String> = vec!["αβγ".to_string()];
        let c = ctx(&owned, 0, 0, 0, 2, true, false);
        let r = op_upper_case(&c);
        assert_eq!(r.new_text, "ΑΒΓ");
    }

    #[test]
    fn test_swap_case_empty_range() {
        let owned: Vec<String> = vec!["hello".to_string()];
        let c = ctx(&owned, 0, 2, 0, 2, false, false);
        let r = op_swap_case(&c);
        assert_eq!(r.new_text, "hello");
    }

    #[test]
    fn test_delete_end_of_line() {
        let owned: Vec<String> = vec!["hello".to_string()];
        let c = ctx(&owned, 0, 2, 0, 4, true, false);
        let r = op_delete(&c);
        assert_eq!(r.new_text, "he");
        assert_eq!(r.yanked_text, Some("llo".to_string()));
    }

    // --- Filter operator tests ---

    #[test]
    fn test_filter_returns_error() {
        let owned: Vec<String> = vec!["hello world".to_string()];
        let c = ctx(&owned, 0, 0, 0, 4, true, false);
        let result = op_filter(&c, "tr a-z A-Z");
        assert_eq!(result, Err(OperatorError::ExternalCommandNotSupported));
    }

    #[test]
    fn test_filter_empty_selection_returns_error() {
        let owned: Vec<String> = vec!["".to_string()];
        let c = ctx(&owned, 0, 0, 0, 0, true, true);
        let result = op_filter(&c, "cat");
        assert_eq!(result, Err(OperatorError::ExternalCommandNotSupported));
    }

    // --- Fold operator tests ---

    #[test]
    fn test_fold_preserves_text() {
        let owned: Vec<String> = vec!["hello".to_string(), "world".to_string()];
        let c = ctx(&owned, 0, 0, 1, 0, false, true);
        let r = op_fold(&c).unwrap();
        assert_eq!(r.new_text, "hello\nworld");
        assert_eq!(r.cursor_line, 0);
        assert_eq!(r.cursor_col, 0);
    }

    #[test]
    fn test_fold_open_and_close_preserve_text() {
        let owned: Vec<String> = vec!["a".to_string(), "b".to_string(), "c".to_string()];
        let c = ctx(&owned, 1, 0, 2, 0, false, true);
        let open = op_fold_open(&c).unwrap();
        let close = op_fold_close(&c).unwrap();
        assert_eq!(open.new_text, "a\nb\nc");
        assert_eq!(close.new_text, "a\nb\nc");
        assert_eq!(open.cursor_line, 1);
        assert_eq!(close.cursor_line, 1);
    }

    #[test]
    fn test_fold_empty_buffer() {
        let owned: Vec<String> = vec![];
        let c = ctx(&owned, 0, 0, 0, 0, true, true);
        let r = op_fold(&c).unwrap();
        assert_eq!(r.new_text, "");
        assert_eq!(r.cursor_line, 0);
        assert_eq!(r.cursor_col, 0);
    }

    #[test]
    fn test_fold_out_of_bounds() {
        let owned: Vec<String> = vec!["hello".to_string()];
        let c = ctx(&owned, 5, 0, 10, 0, true, true);
        let r = op_fold(&c).unwrap();
        assert_eq!(r.new_text, "hello");
        assert_eq!(r.cursor_line, 0);
        assert_eq!(r.cursor_col, 0);
    }

    // --- Surround operator tests ---

    #[test]
    fn test_add_surround_charwise() {
        let owned: Vec<String> = vec!["hello world".to_string()];
        let c = ctx(&owned, 0, 0, 0, 4, true, false);
        let r = op_add_surround(&c, '(').unwrap();
        assert_eq!(r.new_text, "(hello) world");
        assert_eq!(r.cursor_col, 0);
    }

    #[test]
    fn test_add_surround_linewise() {
        let owned: Vec<String> = vec!["hello".to_string(), "world".to_string()];
        let c = ctx(&owned, 0, 0, 1, 0, false, true);
        let r = op_add_surround(&c, '"').unwrap();
        assert_eq!(r.new_text, "\"hello\"\n\"world\"");
        assert_eq!(r.cursor_col, 1);
    }

    #[test]
    fn test_add_surround_multiline_charwise() {
        let owned: Vec<String> = vec!["hello".to_string(), "world".to_string()];
        let c = ctx(&owned, 0, 0, 1, 4, true, false);
        let r = op_add_surround(&c, '{').unwrap();
        assert_eq!(r.new_text, "{hello\nworld}");
    }

    #[test]
    fn test_add_surround_multibyte() {
        let owned: Vec<String> = vec!["αβγ δε".to_string()];
        let c = ctx(&owned, 0, 0, 0, 2, true, false);
        let r = op_add_surround(&c, '"').unwrap();
        assert_eq!(r.new_text, "\"αβγ\" δε");
    }

    #[test]
    fn test_add_surround_invalid_delimiter() {
        let owned: Vec<String> = vec!["hello".to_string()];
        let c = ctx(&owned, 0, 0, 0, 4, true, false);
        let result = op_add_surround(&c, 'x');
        assert_eq!(
            result,
            Err(OperatorError::InvalidSurroundDelimiter("x".to_string()))
        );
    }

    #[test]
    fn test_delete_surround_charwise() {
        let owned: Vec<String> = vec!["(hello) world".to_string()];
        let c = ctx(&owned, 0, 0, 0, 6, true, false);
        let r = op_delete_surround(&c).unwrap();
        assert_eq!(r.new_text, "hello world");
    }

    #[test]
    fn test_delete_surround_quotes() {
        let owned: Vec<String> = vec!["say \"hello\" now".to_string()];
        let c = ctx(&owned, 0, 4, 0, 10, true, false);
        let r = op_delete_surround(&c).unwrap();
        assert_eq!(r.new_text, "say hello now");
    }

    #[test]
    fn test_delete_surround_linewise() {
        let owned: Vec<String> = vec!["(hello)".to_string(), "[world]".to_string()];
        let c = ctx(&owned, 0, 0, 1, 6, true, true);
        let r = op_delete_surround(&c).unwrap();
        assert_eq!(r.new_text, "hello\nworld");
    }

    #[test]
    fn test_delete_surround_multibyte() {
        let owned: Vec<String> = vec!["(αβγ)".to_string()];
        let c = ctx(&owned, 0, 0, 0, 4, true, false);
        let r = op_delete_surround(&c).unwrap();
        assert_eq!(r.new_text, "αβγ");
    }

    #[test]
    fn test_delete_surround_no_delimiter_is_noop() {
        let owned: Vec<String> = vec!["hello".to_string()];
        let c = ctx(&owned, 0, 0, 0, 4, true, false);
        let r = op_delete_surround(&c).unwrap();
        assert_eq!(r.new_text, "hello");
    }

    #[test]
    fn test_change_surround_charwise() {
        let owned: Vec<String> = vec!["(hello) world".to_string()];
        let c = ctx(&owned, 0, 0, 0, 6, true, false);
        let r = op_change_surround(&c, '(', '[').unwrap();
        assert_eq!(r.new_text, "[hello] world");
    }

    #[test]
    fn test_change_surround_quotes_to_braces() {
        let owned: Vec<String> = vec!["\"hello\"".to_string()];
        let c = ctx(&owned, 0, 0, 0, 6, true, false);
        let r = op_change_surround(&c, '"', '{').unwrap();
        assert_eq!(r.new_text, "{hello}");
    }

    #[test]
    fn test_change_surround_invalid_from_delimiter() {
        let owned: Vec<String> = vec!["hello".to_string()];
        let c = ctx(&owned, 0, 0, 0, 4, true, false);
        let result = op_change_surround(&c, 'x', '(');
        assert_eq!(
            result,
            Err(OperatorError::InvalidSurroundDelimiter("x".to_string()))
        );
    }

    #[test]
    fn test_change_surround_invalid_to_delimiter() {
        let owned: Vec<String> = vec!["(hello)".to_string()];
        let c = ctx(&owned, 0, 0, 0, 6, true, false);
        let result = op_change_surround(&c, '(', 'x');
        assert_eq!(
            result,
            Err(OperatorError::InvalidSurroundDelimiter("x".to_string()))
        );
    }

    #[test]
    fn test_surround_empty_selection() {
        let owned: Vec<String> = vec!["hello".to_string()];
        let c = ctx(&owned, 0, 2, 0, 2, false, false);
        let r = op_add_surround(&c, '"').unwrap();
        assert_eq!(r.new_text, "he\"\"llo");
    }

    #[test]
    fn test_surround_out_of_bounds() {
        let owned: Vec<String> = vec!["hello".to_string()];
        let c = ctx(&owned, 5, 0, 10, 0, true, true);
        let r = op_add_surround(&c, '(').unwrap();
        assert_eq!(r.new_text, "(hello)");
    }
}
