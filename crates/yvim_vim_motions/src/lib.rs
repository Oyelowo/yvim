//! yvim_vim_motions — Exhaustive Vim motion implementations.
//!
//! All character, word, line, screen, search, text-object, and mark motions.

pub mod character;
pub mod extra;
pub mod find;
pub mod line;
pub mod mark;
pub mod paragraph;
pub mod screen;
pub mod search;
pub mod text_object;
pub mod text_object_paragraph;
pub mod types;
pub mod word;

// Re-export all public items for backward compatibility.
pub use character::*;
pub use extra::*;
pub use find::*;
pub use line::*;
pub use mark::*;
pub use paragraph::*;
pub use screen::*;
pub use search::*;
pub use text_object::*;
pub use text_object_paragraph::*;
pub use types::*;
pub use word::*;

#[cfg(test)]
mod tests {
    use super::*;

    fn ctx<'a>(lines: &'a [String], line: usize, col: usize) -> MotionContext<'a> {
        MotionContext {
            lines,
            current_line: line,
            current_col: col,
            count: 1,
            line_count: lines.len(),
            screen_height: None,
            top_line: None,
        }
    }

    #[test]
    fn test_word_motions() {
        let owned = vec!["hello world foo".to_string()];
        let c = ctx(&owned, 0, 0);
        let r = motion_w(&c);
        assert_eq!(r.end_col, 6);
        let r = motion_e(&c);
        assert_eq!(r.end_col, 4);
        let owned2 = vec!["hello world".to_string()];
        let r = motion_b(&ctx(&owned2, 0, 6));
        assert_eq!(r.end_col, 0);
    }

    #[test]
    fn test_line_motions() {
        let owned = vec!["  hello".to_string()];
        let c = ctx(&owned, 0, 5);
        let r = motion_caret(&c);
        assert_eq!(r.end_col, 2);
        let r = motion_dollar(&c);
        assert_eq!(r.end_col, 6);
    }

    #[test]
    fn test_bracket_matching() {
        let owned = vec!["(hello (world))".to_string()];
        let c = MotionContext {
            lines: &owned,
            current_line: 0,
            current_col: 0,
            count: 0,
            line_count: 1,
            screen_height: None,
            top_line: None,
        };
        let r = motion_percent(&c);
        assert_eq!(r.end_col, 14);
    }

    #[test]
    fn test_text_object_word() {
        let owned = vec!["hello world".to_string()];
        let c = ctx(&owned, 0, 2);
        let r = text_object_word(&c, true);
        assert_eq!(r.start_col, 0);
        assert_eq!(r.end_col, 4);
    }

    #[test]
    fn test_find_motions() {
        let owned = vec!["hello world".to_string()];
        let c = ctx(&owned, 0, 0);
        let r = motion_f(&c, 'o');
        assert_eq!(r.end_col, 4);
        let r = motion_t(&c, 'o');
        assert_eq!(r.end_col, 3);
    }

    #[test]
    fn test_sentence_motions() {
        let owned = vec!["First sentence. Second sentence! Third?".to_string()];
        let c = ctx(&owned, 0, 5);
        let r = motion_sentence_forward(&c);
        assert_eq!(r.end_col, 16);
        let r = motion_sentence_backward(&MotionContext { count: 1, ..c });
        assert_eq!(r.end_col, 0);
    }

    #[test]
    fn test_ge_motion() {
        let owned = vec!["hello world".to_string()];
        let c = MotionContext {
            lines: &owned,
            current_line: 0,
            current_col: 6,
            count: 1,
            line_count: 1,
            screen_height: None,
            top_line: None,
        };
        let r = motion_ge(&c);
        assert_eq!(r.end_col, 4);
    }

    #[test]
    fn test_goto_column() {
        let owned = vec!["hello world".to_string()];
        let c = MotionContext {
            lines: &owned,
            current_line: 0,
            current_col: 0,
            count: 5,
            line_count: 1,
            screen_height: None,
            top_line: None,
        };
        let r = motion_goto_column(&c);
        assert_eq!(r.end_col, 4);
    }

    #[test]
    fn test_text_object_sentence() {
        let owned = vec!["First. Second. Third.".to_string()];
        let c = ctx(&owned, 0, 8);
        let r = text_object_sentence(&c, true);
        assert_eq!(r.start_col, 7);
        assert_eq!(r.end_col, 12);
    }

    #[test]
    fn test_text_object_tag() {
        let owned = vec!["<div>hello world</div>".to_string()];
        let c = ctx(&owned, 0, 8);
        let r = text_object_tag(&c, true);
        assert_eq!(r.start_col, 5);
        assert_eq!(r.end_col, 15);
    }

    #[test]
    fn test_text_object_tag_multibyte() {
        // The tag name is plain ASCII, but content before the tag contains
        // multibyte characters.  This exercises byte-vs-char index handling.
        let owned = vec!["日本語<div>hello</div>".to_string()];
        let c = ctx(&owned, 0, 9);
        let r = text_object_tag(&c, true);
        assert_eq!(r.start_col, 8);
        assert_eq!(r.end_col, 12);
    }

    #[test]
    fn test_text_object_quote_cursor_on_closing_quote() {
        let owned = vec!["let x = \"hello\";".to_string()];
        // Cursor on the closing quote.
        let c = ctx(&owned, 0, 14);
        let r = text_object_quote(&c, '"', true);
        assert_eq!(r.start_col, 9);
        assert_eq!(r.end_col, 13);
    }

    #[test]
    fn test_text_object_quote_cursor_on_opening_quote() {
        let owned = vec!["let x = \"hello\";".to_string()];
        // Cursor on the opening quote.
        let c = ctx(&owned, 0, 8);
        let r = text_object_quote(&c, '"', true);
        assert_eq!(r.start_col, 9);
        assert_eq!(r.end_col, 13);
    }

    #[test]
    fn test_text_object_quote_escaped_quotes() {
        let owned = vec!["say \"hello \\\"world\"".to_string()];
        let c = ctx(&owned, 0, 10);
        let r = text_object_quote(&c, '"', true);
        assert_eq!(r.start_col, 5);
        assert_eq!(r.end_col, owned[0].chars().count() - 2);
    }

    #[test]
    fn test_grapheme_aware_motions() {
        // Test with combining characters: "e\u{0301}" (é as e + combining acute)
        // This is 2 chars but 1 grapheme cluster
        let owned = vec!["caf\u{0301}e".to_string()]; // "café" with combining char
        let c = ctx(&owned, 0, 0);
        let r = motion_dollar(&c);
        // grapheme_count("caf\u{0301}e") = 4 (c, a, f+́, e)
        assert_eq!(r.end_col, 3, "dollar should count graphemes, not chars");

        // Verify chars().count() would give wrong answer (5)
        assert_eq!(
            "caf\u{0301}e".chars().count(),
            5,
            "precondition: char count differs from grapheme count"
        );

        let owned2 = vec!["hello".to_string()];
        let c2 = ctx(&owned2, 0, 0);
        let r2 = motion_l(&c2);
        assert_eq!(r2.end_col, 1, "l with count=1 moves one position right");
    }

    #[test]
    fn test_screen_motions() {
        let owned: Vec<String> = (0..10).map(|i| format!("line{}", i)).collect();
        // Without viewport info: falls back to document-relative
        let c = ctx(&owned, 5, 0);
        let r = motion_H(&c);
        assert_eq!(r.end_line, 0);
        let r = motion_M(&c);
        assert_eq!(r.end_line, 5);
        let r = motion_L(&c);
        assert_eq!(r.end_line, 9);

        // With viewport info: viewport is lines 2..=5 (height 4)
        let c = MotionContext {
            lines: &owned,
            current_line: 5,
            current_col: 0,
            count: 1,
            line_count: owned.len(),
            screen_height: Some(4),
            top_line: Some(2),
        };
        let r = motion_H(&c);
        assert_eq!(r.end_line, 2);
        let r = motion_M(&c);
        assert_eq!(r.end_line, 4);
        let r = motion_L(&c);
        assert_eq!(r.end_line, 5);

        // H with count
        let c = MotionContext {
            lines: &owned,
            current_line: 5,
            current_col: 0,
            count: 3,
            line_count: owned.len(),
            screen_height: Some(4),
            top_line: Some(2),
        };
        let r = motion_H(&c);
        assert_eq!(r.end_line, 4);

        // L with count
        let c = MotionContext {
            lines: &owned,
            current_line: 5,
            current_col: 0,
            count: 2,
            line_count: owned.len(),
            screen_height: Some(4),
            top_line: Some(2),
        };
        let r = motion_L(&c);
        assert_eq!(r.end_line, 4);
    }

    // --- Edge-case tests ---

    #[test]
    fn test_empty_buffer_motions() {
        let owned: Vec<String> = vec![];
        let c = ctx(&owned, 0, 0);
        let r = motion_h(&c);
        assert_eq!(r.end_col, 0);
        let r = motion_l(&c);
        assert_eq!(r.end_col, 0);
        let r = motion_j(&c);
        assert_eq!(r.end_line, 0);
        let r = motion_k(&c);
        assert_eq!(r.end_line, 0);
        let r = motion_dollar(&c);
        assert_eq!(r.end_col, 0);
        let r = motion_gg(&c);
        assert_eq!(r.end_line, 0);
    }

    #[test]
    fn test_single_line_word_motions() {
        let owned = vec!["a".to_string()];
        let c = ctx(&owned, 0, 0);
        let r = motion_e(&c);
        assert_eq!(r.end_col, 0);
        let r = motion_E(&c);
        assert_eq!(r.end_col, 0);
        // `w` at the only word moves to the end of the line.
        let r = motion_w(&c);
        assert_eq!(r.end_col, 1);
        let r = motion_b(&c);
        assert_eq!(r.end_col, 0);
    }

    #[test]
    fn test_multibyte_word_motion() {
        let owned = vec!["αβγ".to_string()];
        let c = ctx(&owned, 0, 0);
        // `w` skips the whole word and lands at the end of the line.
        let r = motion_w(&c);
        assert_eq!(r.end_col, 3);
        let r = motion_e(&c);
        assert_eq!(r.end_col, 2);
        let r = motion_b(&MotionContext {
            current_col: 2,
            ..c
        });
        assert_eq!(r.end_col, 0);
    }

    #[test]
    fn test_repeated_word_motions() {
        let owned = vec!["one two three".to_string()];
        let c = MotionContext {
            count: 2,
            ..ctx(&owned, 0, 0)
        };
        let r = motion_w(&c);
        assert_eq!(r.end_col, 8); // "three"
        let c = MotionContext {
            count: 2,
            ..ctx(&owned, 0, 12)
        };
        let r = motion_b(&c);
        assert_eq!(r.end_col, 4); // "two"
    }

    #[test]
    fn test_out_of_bounds_line_motions() {
        let owned = vec!["hello".to_string()];
        let c = MotionContext {
            current_line: 100,
            current_col: 100,
            ..ctx(&owned, 0, 0)
        };
        let r = motion_j(&c);
        assert_eq!(r.end_line, 0);
        let r = motion_plus(&c);
        assert_eq!(r.end_line, 0);
        let r = motion_underscore(&c);
        assert_eq!(r.end_line, 0);
    }

    #[test]
    fn test_text_object_empty_line() {
        let owned = vec!["".to_string()];
        let c = ctx(&owned, 0, 0);
        let r = text_object_word(&c, true);
        assert_eq!(r.start_col, 0);
        assert_eq!(r.end_col, 0);
        let r = text_object_line(&c, true);
        assert_eq!(r.start_col, 0);
        assert_eq!(r.end_col, 0);
    }

    #[test]
    fn test_text_object_multibyte() {
        let owned = vec!["αβγ δε".to_string()];
        let c = ctx(&owned, 0, 1);
        let r = text_object_word(&c, true);
        assert_eq!(r.start_col, 0);
        assert_eq!(r.end_col, 2);
    }

    #[test]
    fn test_text_object_bracket_multiline() {
        let owned = vec!["(".to_string(), "  hello".to_string(), ")".to_string()];
        let c = ctx(&owned, 1, 4);
        let r = text_object_bracket(&c, '(', ')', true);
        assert_eq!(r.start_line, 0);
        assert_eq!(r.start_col, 1);
        assert_eq!(r.end_line, 2);
        // Empty inner content: start and end are clamped to the same column.
        assert_eq!(r.end_col, 1);
    }

    #[test]
    fn test_find_motion_count() {
        let owned = vec!["abac".to_string()];
        let c = MotionContext {
            count: 2,
            ..ctx(&owned, 0, 0)
        };
        let r = motion_f(&c, 'a');
        assert_eq!(r.end_col, 2);
        let r = motion_F(
            &MotionContext {
                count: 2,
                ..ctx(&owned, 0, 3)
            },
            'a',
        );
        assert_eq!(r.end_col, 0);
    }
}

#[cfg(test)]
mod mark_tests {
    use super::*;
    use std::collections::HashMap;
    use yvim_vim_marks::{Mark, MarkPosition, MarkProvider};

    struct MockProvider {
        marks: HashMap<char, Mark>,
    }

    impl MockProvider {
        fn new() -> Self {
            Self {
                marks: HashMap::new(),
            }
        }

        fn with_mark(mut self, name: char, buffer_id: u64, line: usize, col: usize) -> Self {
            self.marks.insert(
                name,
                Mark {
                    buffer_id,
                    pos: MarkPosition { line, col },
                    global: false,
                },
            );
            self
        }
    }

    impl MarkProvider for MockProvider {
        fn get_mark(&self, name: char, _buffer_id: u64) -> Option<Mark> {
            self.marks.get(&name).copied()
        }
    }

    fn ctx<'a>(lines: &'a [String], line: usize, col: usize) -> MotionContext<'a> {
        MotionContext {
            lines,
            current_line: line,
            current_col: col,
            count: 1,
            line_count: lines.len(),
            screen_height: None,
            top_line: None,
        }
    }

    #[test]
    fn test_motion_to_mark_line_local() {
        let owned = vec![
            "  alpha".to_string(),
            "  beta".to_string(),
            "  gamma".to_string(),
        ];
        let provider = MockProvider::new().with_mark('a', 1, 1, 5);
        let c = ctx(&owned, 0, 0);
        let r = motion_to_mark_line(&c, &provider, 1, 'a').unwrap();
        assert_eq!(r.end_line, 1);
        assert_eq!(r.end_col, 2); // first non-blank
        assert!(r.linewise);
        assert!(r.inclusive);
    }

    #[test]
    fn test_motion_to_mark_exact_local() {
        let owned = vec!["alpha beta".to_string(), "gamma delta".to_string()];
        // byte offset of 'd' in "gamma delta" is 6.
        let provider = MockProvider::new().with_mark('b', 1, 1, 6);
        let c = ctx(&owned, 0, 0);
        let r = motion_to_mark_exact(&c, &provider, 1, 'b').unwrap();
        assert_eq!(r.end_line, 1);
        assert_eq!(r.end_col, 6);
        assert!(!r.linewise);
        assert!(r.inclusive);
    }

    #[test]
    fn test_motion_to_mark_missing() {
        let owned = vec!["hello".to_string()];
        let provider = MockProvider::new();
        let c = ctx(&owned, 0, 0);
        assert!(motion_to_mark_line(&c, &provider, 1, 'a').is_none());
        assert!(motion_to_mark_exact(&c, &provider, 1, 'a').is_none());
    }

    #[test]
    fn test_motion_to_mark_other_buffer() {
        let owned = vec!["hello".to_string()];
        let provider = MockProvider::new().with_mark('a', 2, 0, 0);
        let c = ctx(&owned, 0, 0);
        assert!(motion_to_mark_line(&c, &provider, 1, 'a').is_none());
        assert!(motion_to_mark_exact(&c, &provider, 1, 'a').is_none());
    }

    #[test]
    fn test_motion_to_mark_special() {
        let owned = vec!["first".to_string(), "  second".to_string()];
        let provider = MockProvider::new().with_mark('.', 1, 1, 4);
        let c = ctx(&owned, 0, 0);
        let r = motion_to_mark_exact(&c, &provider, 1, '.').unwrap();
        assert_eq!(r.end_line, 1);
        assert_eq!(r.end_col, 4);
    }

    #[test]
    fn test_motion_to_mark_line_clamps_line() {
        let owned = vec!["hello".to_string()];
        let provider = MockProvider::new().with_mark('a', 1, 10, 0);
        let c = ctx(&owned, 0, 0);
        let r = motion_to_mark_line(&c, &provider, 1, 'a').unwrap();
        assert_eq!(r.end_line, 0);
    }

    #[test]
    fn test_motion_to_mark_exact_clamps_col() {
        let owned = vec!["hi".to_string()];
        let provider = MockProvider::new().with_mark('a', 1, 0, 100);
        let c = ctx(&owned, 0, 0);
        let r = motion_to_mark_exact(&c, &provider, 1, 'a').unwrap();
        assert_eq!(r.end_col, 1); // last grapheme of "hi"
    }

    #[test]
    fn test_motion_to_mark_exact_multibyte() {
        let owned = vec!["日本語".to_string()];
        // Byte offset 6 is the start of the third grapheme (語).
        let provider = MockProvider::new().with_mark('a', 1, 0, 6);
        let c = ctx(&owned, 0, 0);
        let r = motion_to_mark_exact(&c, &provider, 1, 'a').unwrap();
        assert_eq!(r.end_col, 2);
    }

    #[test]
    fn test_motion_with_mark_manager() {
        let mut marks = yvim_vim_marks::MarkManager::new();
        marks.set('a', 1, 1, 3).unwrap();
        let owned = vec!["alpha".to_string(), "beta gamma".to_string()];
        let c = ctx(&owned, 0, 0);

        let r = motion_to_mark_exact(&c, &marks, 1, 'a').unwrap();
        assert_eq!(r.end_line, 1);
        assert_eq!(r.end_col, 3);

        let r = motion_to_mark_line(&c, &marks, 1, 'a').unwrap();
        assert_eq!(r.end_line, 1);
        assert_eq!(r.end_col, 0); // first non-blank
        assert!(r.linewise);
    }

    #[test]
    fn test_motion_with_mark_manager_global_same_buffer() {
        let mut marks = yvim_vim_marks::MarkManager::new();
        marks.set('A', 1, 2, 0).unwrap();
        let owned = vec!["one".to_string(), "two".to_string(), "three".to_string()];
        let c = ctx(&owned, 0, 0);
        let r = motion_to_mark_line(&c, &marks, 1, 'A').unwrap();
        assert_eq!(r.end_line, 2);
    }

    #[test]
    fn test_motion_with_mark_manager_global_other_buffer() {
        let mut marks = yvim_vim_marks::MarkManager::new();
        marks.set('A', 2, 1, 0).unwrap();
        let owned = vec!["one".to_string(), "two".to_string()];
        let c = ctx(&owned, 0, 0);
        assert!(motion_to_mark_line(&c, &marks, 1, 'A').is_none());
    }

    #[test]
    fn test_motion_to_last_jump_mark() {
        let mut marks = yvim_vim_marks::MarkManager::new();
        marks.set_last_jump(1, MarkPosition { line: 1, col: 2 });
        let owned = vec!["one".to_string(), "two".to_string()];
        let c = ctx(&owned, 0, 0);
        let r = motion_to_mark_exact(&c, &marks, 1, '`').unwrap();
        assert_eq!(r.end_line, 1);
        assert_eq!(r.end_col, 2);
    }

    #[test]
    fn test_motion_to_special_visual_marks() {
        let mut marks = yvim_vim_marks::MarkManager::new();
        marks.set_last_visual(
            1,
            MarkPosition { line: 0, col: 0 },
            MarkPosition { line: 2, col: 4 },
        );
        let owned = vec!["one".to_string(), "two".to_string(), "three".to_string()];
        let c = ctx(&owned, 0, 0);

        let r = motion_to_mark_line(&c, &marks, 1, '<').unwrap();
        assert_eq!(r.end_line, 0);

        let r = motion_to_mark_exact(&c, &marks, 1, '>').unwrap();
        assert_eq!(r.end_line, 2);
        assert_eq!(r.end_col, 4);
    }
}

#[cfg(test)]
mod motion_tests;
