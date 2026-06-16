//! Leap bigram search and distance scoring.

use yvim_vim_motions::{MotionContext, MotionRange, byte_to_grapheme_col, grapheme_col_to_byte};

use crate::state::LeapDirection;

/// Find the nearest occurrence of a two-character string in `ctx`.
///
/// Returns a [`MotionRange`] whose `end_line`/`end_col` points at the first
/// character of the match. If no match is found the range points at the
/// current cursor position.
pub fn find_bigram(ctx: &MotionContext<'_>, target: &str, direction: LeapDirection) -> MotionRange {
    let current_line = ctx.current_line;
    let current_col = ctx.current_col;

    if target.is_empty() {
        return MotionRange {
            start_line: current_line,
            start_col: current_col,
            end_line: current_line,
            end_col: current_col,
            inclusive: true,
            linewise: false,
        };
    }

    let mut best: Option<(usize, usize, usize)> = None; // (line, grapheme_col, distance)

    for (line_idx, line) in ctx.lines.iter().enumerate() {
        let mut byte_start = 0;
        while let Some(byte_pos) = line[byte_start..].find(target) {
            let byte_col = byte_start + byte_pos;
            let grapheme_col = byte_to_grapheme_col(line, byte_col);
            let distance = match direction {
                LeapDirection::Forward => {
                    forward_distance(current_line, current_col, line_idx, grapheme_col)
                }
                LeapDirection::Backward => {
                    backward_distance(current_line, current_col, line_idx, grapheme_col)
                }
            };
            if distance != usize::MAX {
                let is_better = best
                    .map(|(_, _, best_dist)| distance < best_dist)
                    .unwrap_or(true);
                if is_better {
                    best = Some((line_idx, grapheme_col, distance));
                }
            }
            // Advance by one grapheme cluster so overlapping matches are considered.
            byte_start = grapheme_col_to_byte(line, grapheme_col + 1);
            if byte_start >= line.len() {
                break;
            }
        }
    }

    let (target_line, target_col) = best
        .map(|(l, c, _)| (l, c))
        .unwrap_or((current_line, current_col));

    MotionRange {
        start_line: current_line,
        start_col: current_col,
        end_line: target_line,
        end_col: target_col,
        inclusive: true,
        linewise: false,
    }
}

fn forward_distance(current_line: usize, current_col: usize, line_idx: usize, col: usize) -> usize {
    if line_idx < current_line || (line_idx == current_line && col <= current_col) {
        return usize::MAX;
    }
    let line_delta = line_idx - current_line;
    let col_delta = col.saturating_sub(current_col);
    line_delta.saturating_mul(10_000).saturating_add(col_delta)
}

fn backward_distance(
    current_line: usize,
    current_col: usize,
    line_idx: usize,
    col: usize,
) -> usize {
    if line_idx > current_line || (line_idx == current_line && col >= current_col) {
        return usize::MAX;
    }
    let line_delta = current_line - line_idx;
    let col_delta = current_col.saturating_sub(col);
    line_delta.saturating_mul(10_000).saturating_add(col_delta)
}

#[cfg(test)]
mod tests {
    use super::*;
    use yvim_vim_motions::MotionContext;

    struct Ctx {
        owned: Vec<String>,
    }

    impl Ctx {
        fn new(lines: &[&str]) -> Self {
            Self {
                owned: lines.iter().map(|s| s.to_string()).collect(),
            }
        }

        fn motion(&self, line: usize, col: usize) -> MotionContext<'_> {
            MotionContext {
                lines: &self.owned,
                current_line: line,
                current_col: col,
                count: 1,
                line_count: self.owned.len(),
                screen_height: None,
                top_line: None,
            }
        }
    }

    #[test]
    fn test_leap_forward_find() {
        let ctx = Ctx::new(&["hello world", "foo bar baz", "qux leap"]);
        let c = ctx.motion(0, 0);
        let range = find_bigram(&c, "le", LeapDirection::Forward);
        assert_eq!(range.end_line, 2);
        assert_eq!(range.end_col, 4);
    }

    #[test]
    fn test_leap_forward_skips_current_position() {
        let ctx = Ctx::new(&["abracadabra"]);
        let c = ctx.motion(0, 1); // cursor on 'b'
        let range = find_bigram(&c, "br", LeapDirection::Forward);
        // Should jump to the second "br" at col 8, not the first at col 1.
        assert_eq!(range.end_col, 8);
    }

    #[test]
    fn test_leap_backward_find() {
        let ctx = Ctx::new(&["alpha beta", "gamma delta", "epsilon zeta"]);
        let c = ctx.motion(2, 0);
        let range = find_bigram(&c, "ta", LeapDirection::Backward);
        assert_eq!(range.end_line, 1);
        assert_eq!(range.end_col, 9);
    }

    #[test]
    fn test_leap_no_match_stays_put() {
        let ctx = Ctx::new(&["hello world"]);
        let c = ctx.motion(0, 3);
        let range = find_bigram(&c, "zz", LeapDirection::Forward);
        assert_eq!(range.end_line, 0);
        assert_eq!(range.end_col, 3);
    }

    #[test]
    fn test_leap_backward_from_end() {
        let ctx = Ctx::new(&["alpha beta", "gamma delta"]);
        let c = ctx.motion(1, 5); // middle of second line
        let range = find_bigram(&c, "al", LeapDirection::Backward);
        assert_eq!(range.end_line, 0);
        assert_eq!(range.end_col, 0); // "al" in "alpha"
    }

    #[test]
    fn test_leap_backward_skips_current() {
        let ctx = Ctx::new(&["abracadabra"]);
        let c = ctx.motion(0, 8); // cursor on second 'br'
        let range = find_bigram(&c, "br", LeapDirection::Backward);
        // Should jump to the first "br" at col 1, not the second at col 8
        assert_eq!(range.end_col, 1);
    }

    #[test]
    fn test_leap_same_line_forward() {
        let ctx = Ctx::new(&["foo bar baz qux"]);
        let c = ctx.motion(0, 0);
        let range = find_bigram(&c, "ba", LeapDirection::Forward);
        assert_eq!(range.end_line, 0);
        assert_eq!(range.end_col, 4); // "ba" in "bar"
    }

    #[test]
    fn test_leap_same_line_backward() {
        let ctx = Ctx::new(&["foo bar baz qux"]);
        let c = ctx.motion(0, 15);
        let range = find_bigram(&c, "ba", LeapDirection::Backward);
        assert_eq!(range.end_line, 0);
        assert_eq!(range.end_col, 8); // "ba" in "baz"
    }

    #[test]
    fn test_empty_buffer_stays_put() {
        let ctx = Ctx::new(&[]);
        let c = ctx.motion(0, 0);
        let range = find_bigram(&c, "ab", LeapDirection::Forward);
        assert_eq!(range.end_line, 0);
        assert_eq!(range.end_col, 0);
    }

    #[test]
    fn test_single_match_forward() {
        let ctx = Ctx::new(&["hello"]);
        let c = ctx.motion(0, 0);
        let range = find_bigram(&c, "el", LeapDirection::Forward);
        assert_eq!(range.end_line, 0);
        assert_eq!(range.end_col, 1);
    }

    #[test]
    fn test_skip_only_match_at_cursor() {
        let ctx = Ctx::new(&["hello"]);
        let c = ctx.motion(0, 0);
        let range = find_bigram(&c, "he", LeapDirection::Forward);
        // "he" starts at cursor, so it is skipped; no other match exists.
        assert_eq!(range.end_line, 0);
        assert_eq!(range.end_col, 0);
    }

    #[test]
    fn test_backward_prefers_closer_match() {
        // "ab" appears at col 0, 4, and 8. Cursor at end (col 10).
        let ctx = Ctx::new(&["abxyabxyab"]);
        let c = ctx.motion(0, 10);
        let range = find_bigram(&c, "ab", LeapDirection::Backward);
        // Nearest "ab" before the cursor is at col 8, not col 0.
        assert_eq!(range.end_col, 8);
    }

    #[test]
    fn test_empty_target_returns_cursor() {
        let ctx = Ctx::new(&["hello world"]);
        let c = ctx.motion(0, 3);
        let range = find_bigram(&c, "", LeapDirection::Forward);
        assert_eq!(range.end_line, 0);
        assert_eq!(range.end_col, 3);
    }

    #[test]
    fn test_single_char_target() {
        let ctx = Ctx::new(&["hello"]);
        let c = ctx.motion(0, 0);
        let range = find_bigram(&c, "l", LeapDirection::Forward);
        // Nearest 'l' after cursor is at grapheme col 2.
        assert_eq!(range.end_col, 2);
    }

    #[test]
    fn test_three_char_target() {
        let ctx = Ctx::new(&["abcdef"]);
        let c = ctx.motion(0, 0);
        let range = find_bigram(&c, "cde", LeapDirection::Forward);
        assert_eq!(range.end_col, 2);
    }

    #[test]
    fn test_multibyte_forward_find() {
        // "日本語" — each CJK character is one grapheme cluster.
        let ctx = Ctx::new(&["日本語"]);
        let c = ctx.motion(0, 0);
        let range = find_bigram(&c, "本語", LeapDirection::Forward);
        assert_eq!(range.end_line, 0);
        assert_eq!(range.end_col, 1); // grapheme-based, not byte-based
    }

    #[test]
    fn test_multibyte_backward_find() {
        let ctx = Ctx::new(&["日本語"]);
        let c = ctx.motion(0, 2);
        let range = find_bigram(&c, "日本", LeapDirection::Backward);
        assert_eq!(range.end_line, 0);
        assert_eq!(range.end_col, 0);
    }

    #[test]
    fn test_multibyte_skips_match_at_cursor() {
        // Two occurrences of "日本" at grapheme cols 0 and 2.
        let ctx = Ctx::new(&["日本日本"]);
        let c = ctx.motion(0, 0);
        let range = find_bigram(&c, "日本", LeapDirection::Forward);
        // Skip the match starting at the cursor and jump to the next one.
        assert_eq!(range.end_col, 2);
    }

    #[test]
    fn test_combining_character_columns() {
        // "café" written as "caf" + combining acute + "e" is 4 graphemes but 5 chars.
        let ctx = Ctx::new(&["caf\u{0301}e"]);
        let c = ctx.motion(0, 0);
        let range = find_bigram(&c, "f\u{0301}e", LeapDirection::Forward);
        // Match starts at grapheme col 2 (the combining cluster).
        assert_eq!(range.end_col, 2);
    }

    #[test]
    fn test_skip_only_match_at_cursor_backward() {
        let ctx = Ctx::new(&["hello"]);
        let c = ctx.motion(0, 3);
        let range = find_bigram(&c, "lo", LeapDirection::Backward);
        // "lo" starts at cursor col 3, so it is skipped; no earlier match exists.
        assert_eq!(range.end_line, 0);
        assert_eq!(range.end_col, 3);
    }

    #[test]
    fn test_no_match_at_buffer_end_stays_put() {
        let ctx = Ctx::new(&["hello"]);
        let c = ctx.motion(0, 5);
        let range = find_bigram(&c, "zz", LeapDirection::Forward);
        assert_eq!(range.end_line, 0);
        assert_eq!(range.end_col, 5);
    }

    #[test]
    fn test_no_match_at_buffer_start_stays_put() {
        let ctx = Ctx::new(&["hello"]);
        let c = ctx.motion(0, 0);
        let range = find_bigram(&c, "zz", LeapDirection::Backward);
        assert_eq!(range.end_line, 0);
        assert_eq!(range.end_col, 0);
    }

    #[test]
    fn test_overlapping_matches_forward() {
        // "aaa" has overlapping "aa" matches at col 0 and col 1.
        let ctx = Ctx::new(&["aaa"]);
        let c = ctx.motion(0, 0);
        let range = find_bigram(&c, "aa", LeapDirection::Forward);
        // Skip col 0 (at cursor) and jump to col 1.
        assert_eq!(range.end_col, 1);
    }

    #[test]
    fn test_overlapping_matches_backward() {
        let ctx = Ctx::new(&["aaa"]);
        let c = ctx.motion(0, 2);
        let range = find_bigram(&c, "aa", LeapDirection::Backward);
        // Nearest "aa" before col 2 starts at col 1.
        assert_eq!(range.end_col, 1);
    }

    #[test]
    fn test_multiline_forward_prefers_same_line() {
        let ctx = Ctx::new(&["abcd", "abxx"]);
        let c = ctx.motion(0, 0);
        let range = find_bigram(&c, "ab", LeapDirection::Forward);
        // Match at cursor is skipped; next same-line match does not exist,
        // so jump to the first match on the next line.
        assert_eq!(range.end_line, 1);
        assert_eq!(range.end_col, 0);
    }

    #[test]
    fn test_multiline_backward_prefers_same_line() {
        let ctx = Ctx::new(&["abxx", "abcd"]);
        let c = ctx.motion(1, 0);
        let range = find_bigram(&c, "ab", LeapDirection::Backward);
        // Match at cursor is skipped; jump to match on previous line.
        assert_eq!(range.end_line, 0);
        assert_eq!(range.end_col, 0);
    }

    #[test]
    fn test_distance_prefers_nearer_line_forward() {
        let ctx = Ctx::new(&["ab", "xy", "ab"]);
        let c = ctx.motion(0, 0);
        let range = find_bigram(&c, "ab", LeapDirection::Forward);
        // Skip match at cursor, nearest remaining is two lines away at line 2.
        assert_eq!(range.end_line, 2);
        assert_eq!(range.end_col, 0);
    }

    #[test]
    fn test_distance_prefers_nearer_line_backward() {
        let ctx = Ctx::new(&["ab", "xy", "ab"]);
        let c = ctx.motion(2, 0);
        let range = find_bigram(&c, "ab", LeapDirection::Backward);
        // Skip match at cursor, nearest remaining is two lines away at line 0.
        assert_eq!(range.end_line, 0);
        assert_eq!(range.end_col, 0);
    }

    #[test]
    fn test_range_fields_are_populated() {
        let ctx = Ctx::new(&["hello world"]);
        let c = ctx.motion(0, 0);
        let range = find_bigram(&c, "or", LeapDirection::Forward);
        assert_eq!(range.start_line, 0);
        assert_eq!(range.start_col, 0);
        assert_eq!(range.end_line, 0);
        assert_eq!(range.end_col, 7);
        assert!(range.inclusive);
        assert!(!range.linewise);
    }

    #[test]
    fn test_target_at_end_of_line_forward() {
        let ctx = Ctx::new(&["hello"]);
        let c = ctx.motion(0, 0);
        let range = find_bigram(&c, "lo", LeapDirection::Forward);
        assert_eq!(range.end_col, 3);
    }

    #[test]
    fn test_target_at_start_of_line_backward() {
        let ctx = Ctx::new(&["hello world"]);
        let c = ctx.motion(0, 5);
        let range = find_bigram(&c, "he", LeapDirection::Backward);
        assert_eq!(range.end_col, 0);
    }

    #[test]
    fn test_whitespace_target() {
        let ctx = Ctx::new(&["hello world"]);
        let c = ctx.motion(0, 0);
        let range = find_bigram(&c, " ", LeapDirection::Forward);
        assert_eq!(range.end_col, 5);
    }

    // --- Property tests ---

    #[test]
    fn prop_find_bigram_preserves_start_position() {
        fn prop(
            lines: Vec<String>,
            line: usize,
            col: usize,
            target: String,
            direction: LeapDirection,
        ) -> bool {
            let line_count = lines.len().max(1);
            let current_line = line % line_count;
            let current_col = if lines.is_empty() {
                col
            } else {
                col % (lines[current_line].chars().count().max(1) + 1)
            };
            let ctx = MotionContext {
                lines: &lines,
                current_line,
                current_col,
                count: 1,
                line_count,
                screen_height: None,
                top_line: None,
            };
            let range = find_bigram(&ctx, &target, direction);
            range.start_line == current_line && range.start_col == current_col
        }
        quickcheck::quickcheck(
            prop as fn(Vec<String>, usize, usize, String, LeapDirection) -> bool,
        );
    }

    #[test]
    fn prop_find_bigram_stays_put_on_empty_target() {
        fn prop(lines: Vec<String>, line: usize, col: usize, direction: LeapDirection) -> bool {
            let line_count = lines.len().max(1);
            let current_line = line % line_count;
            let current_col = if lines.is_empty() {
                col
            } else {
                col % (lines[current_line].chars().count().max(1) + 1)
            };
            let ctx = MotionContext {
                lines: &lines,
                current_line,
                current_col,
                count: 1,
                line_count,
                screen_height: None,
                top_line: None,
            };
            let range = find_bigram(&ctx, "", direction);
            range.end_line == current_line && range.end_col == current_col
        }
        quickcheck::quickcheck(prop as fn(Vec<String>, usize, usize, LeapDirection) -> bool);
    }

    /// Reference implementation for a single line: returns the expected target
    /// grapheme column or the cursor column when there is no eligible match.
    fn reference_single_line(
        text: &str,
        target: &str,
        cursor_col: usize,
        direction: LeapDirection,
    ) -> usize {
        if target.is_empty() {
            return cursor_col;
        }
        let mut positions = Vec::new();
        let mut byte_start = 0;
        while let Some(byte_pos) = text[byte_start..].find(target) {
            let byte_col = byte_start + byte_pos;
            let grapheme_col = yvim_vim_motions::byte_to_grapheme_col(text, byte_col);
            positions.push(grapheme_col);
            byte_start = yvim_vim_motions::grapheme_col_to_byte(text, grapheme_col + 1);
            if byte_start >= text.len() {
                break;
            }
        }
        match direction {
            LeapDirection::Forward => positions
                .into_iter()
                .filter(|c| *c > cursor_col)
                .min()
                .unwrap_or(cursor_col),
            LeapDirection::Backward => positions
                .into_iter()
                .filter(|c| *c < cursor_col)
                .max()
                .unwrap_or(cursor_col),
        }
    }

    #[test]
    fn prop_find_bigram_matches_reference_on_single_line() {
        fn prop(text: String, target: String, cursor_col: usize, direction: LeapDirection) -> bool {
            let lines = vec![text.clone()];
            let total_graphemes = yvim_vim_motions::grapheme_count(&text);
            let clamped_col = cursor_col % (total_graphemes.max(1) + 1);
            let ctx = MotionContext {
                lines: &lines,
                current_line: 0,
                current_col: clamped_col,
                count: 1,
                line_count: 1,
                screen_height: None,
                top_line: None,
            };
            let range = find_bigram(&ctx, &target, direction);
            let expected = reference_single_line(&text, &target, clamped_col, direction);
            range.end_col == expected && range.end_line == 0
        }
        quickcheck::quickcheck(prop as fn(String, String, usize, LeapDirection) -> bool);
    }

    #[test]
    fn prop_find_bigram_returns_valid_match_when_moving() {
        fn prop(text: String, target: String, cursor_col: usize, direction: LeapDirection) -> bool {
            if target.is_empty() {
                return true;
            }
            let lines = vec![text.clone()];
            let total_graphemes = yvim_vim_motions::grapheme_count(&text);
            let clamped_col = cursor_col % (total_graphemes.max(1) + 1);
            let ctx = MotionContext {
                lines: &lines,
                current_line: 0,
                current_col: clamped_col,
                count: 1,
                line_count: 1,
                screen_height: None,
                top_line: None,
            };
            let range = find_bigram(&ctx, &target, direction);
            if range.end_col == clamped_col {
                return true;
            }
            let byte_offset = yvim_vim_motions::grapheme_col_to_byte(&text, range.end_col);
            text[byte_offset..].starts_with(&target)
        }
        quickcheck::quickcheck(prop as fn(String, String, usize, LeapDirection) -> bool);
    }
}
