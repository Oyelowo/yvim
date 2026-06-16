//! Quote text object.

use crate::types::*;

/// Find the nearest unescaped `quote` at or before `col` on `line`.
fn find_quote_backward(
    lines: &[String],
    line: usize,
    col: usize,
    quote: char,
) -> Option<(usize, usize)> {
    let text = lines.get(line)?.as_str();
    let chars: Vec<(usize, char)> = text.char_indices().collect();
    let col = col.min(chars.len().saturating_sub(1));
    for (i, &(_, ch)) in chars.iter().enumerate().take(col + 1).rev() {
        if ch == quote && !is_escaped(text, i) {
            return Some((line, i));
        }
    }
    for line_idx in (0..line).rev() {
        let text = lines.get(line_idx)?.as_str();
        let chars: Vec<(usize, char)> = text.char_indices().collect();
        for (i, &(_, ch)) in chars.iter().enumerate().rev() {
            if ch == quote && !is_escaped(text, i) {
                return Some((line_idx, i));
            }
        }
    }
    None
}

/// Find the nearest unescaped `quote` at or after `col` on `line`.
fn find_quote_forward(
    lines: &[String],
    line: usize,
    col: usize,
    quote: char,
) -> Option<(usize, usize)> {
    let text = lines.get(line)?.as_str();
    let chars: Vec<(usize, char)> = text.char_indices().collect();
    if col < chars.len() {
        for (i, &(_, ch)) in chars.iter().enumerate().skip(col) {
            if ch == quote && !is_escaped(text, i) {
                return Some((line, i));
            }
        }
    }
    for line_idx in (line + 1)..lines.len() {
        let text = lines.get(line_idx)?.as_str();
        let chars: Vec<(usize, char)> = text.char_indices().collect();
        for (i, &(_, ch)) in chars.iter().enumerate() {
            if ch == quote && !is_escaped(text, i) {
                return Some((line_idx, i));
            }
        }
    }
    None
}

/// Return `true` if the character at char index `idx` is escaped by an odd
/// number of consecutive backslashes.
fn is_escaped(text: &str, idx: usize) -> bool {
    let chars: Vec<char> = text.chars().collect();
    let mut backslashes = 0;
    let mut i = idx;
    while i > 0 {
        i -= 1;
        if chars.get(i) == Some(&'\\') {
            backslashes += 1;
        } else {
            break;
        }
    }
    backslashes % 2 == 1
}

/// Count unescaped quotes of the given kind before `col` on `line`.
fn count_quotes_before(lines: &[String], line: usize, col: usize, quote: char) -> usize {
    let mut count = 0;
    for line_idx in 0..=line {
        let text = lines.get(line_idx).map(|s| s.as_str()).unwrap_or("");
        let chars: Vec<(usize, char)> = text.char_indices().collect();
        let end = if line_idx == line {
            col.min(chars.len())
        } else {
            chars.len()
        };
        for (i, &(_, ch)) in chars.iter().enumerate().take(end) {
            if ch == quote && !is_escaped(text, i) {
                count += 1;
            }
        }
    }
    count
}

pub fn text_object_quote(ctx: &MotionContext<'_>, quote: char, inner: bool) -> MotionRange {
    let start_line = ctx.current_line;
    let start_col = ctx.current_col;

    // If the cursor sits on a quote, decide whether it is the opening or
    // closing delimiter by counting unescaped quotes before it.
    let cursor_on_quote = ctx
        .line_text(start_line)
        .chars()
        .nth(start_col)
        .map(|c| c == quote)
        .unwrap_or(false);

    let quote_start = if cursor_on_quote {
        let before = count_quotes_before(ctx.lines, start_line, start_col, quote);
        if before.is_multiple_of(2) {
            // Cursor is on the opening quote.
            Some((start_line, start_col))
        } else {
            // Cursor is on the closing quote; find the matching opening quote.
            find_quote_backward(ctx.lines, start_line, start_col.saturating_sub(1), quote)
        }
    } else {
        // Cursor is inside the quoted region: find the opening quote.
        find_quote_backward(ctx.lines, start_line, start_col, quote)
    };

    let Some((open_line, open_col)) = quote_start else {
        return MotionRange {
            start_line,
            start_col,
            end_line: start_line,
            end_col: start_col,
            inclusive: false,
            linewise: false,
        };
    };

    let quote_end = find_quote_forward(ctx.lines, open_line, open_col + 1, quote);

    let Some((close_line, close_col)) = quote_end else {
        return MotionRange {
            start_line,
            start_col,
            end_line: start_line,
            end_col: start_col,
            inclusive: false,
            linewise: false,
        };
    };

    let result_start_col = if inner { open_col + 1 } else { open_col };
    let result_end_col = if inner {
        close_col.saturating_sub(1)
    } else {
        close_col
    };
    MotionRange {
        start_line: open_line,
        start_col: result_start_col,
        end_line: close_line,
        end_col: result_end_col,
        inclusive: true,
        linewise: false,
    }
}
