//! Word and WORD text objects.

use crate::types::*;

pub fn text_object_word(ctx: &MotionContext<'_>, inner: bool) -> MotionRange {
    let text = ctx.current_text();
    let chars: Vec<(usize, char)> = text.char_indices().collect();
    if chars.is_empty() {
        return MotionRange {
            start_line: ctx.current_line,
            start_col: 0,
            end_line: ctx.current_line,
            end_col: 0,
            inclusive: true,
            linewise: false,
        };
    }
    let col = ctx.current_col.min(chars.len() - 1);
    let class = classify_char(chars[col].1);

    // Expand backward
    let mut start = col;
    while start > 0 && classify_char(chars[start - 1].1) == class && class != CharClass::Whitespace
    {
        start -= 1;
    }

    // Expand forward
    let mut end = col;
    while end + 1 < chars.len()
        && classify_char(chars[end + 1].1) == class
        && class != CharClass::Whitespace
    {
        end += 1;
    }

    if !inner && class != CharClass::Whitespace {
        // a-w includes trailing whitespace
        while end + 1 < chars.len() && chars[end + 1].1.is_whitespace() {
            end += 1;
        }
    }

    MotionRange {
        start_line: ctx.current_line,
        start_col: start,
        end_line: ctx.current_line,
        end_col: end,
        inclusive: true,
        linewise: false,
    }
}

pub fn text_object_big_word(ctx: &MotionContext<'_>, inner: bool) -> MotionRange {
    let text = ctx.current_text();
    let chars: Vec<(usize, char)> = text.char_indices().collect();
    if chars.is_empty() {
        return MotionRange {
            start_line: ctx.current_line,
            start_col: 0,
            end_line: ctx.current_line,
            end_col: 0,
            inclusive: true,
            linewise: false,
        };
    }
    let col = ctx.current_col.min(chars.len() - 1);
    let is_ws = chars[col].1.is_whitespace();

    let mut start = col;
    while start > 0 && chars[start - 1].1.is_whitespace() == is_ws && !is_ws {
        start -= 1;
    }

    let mut end = col;
    while end + 1 < chars.len() && chars[end + 1].1.is_whitespace() == is_ws && !is_ws {
        end += 1;
    }

    if !inner && !is_ws {
        while end + 1 < chars.len() && chars[end + 1].1.is_whitespace() {
            end += 1;
        }
    }

    MotionRange {
        start_line: ctx.current_line,
        start_col: start,
        end_line: ctx.current_line,
        end_col: end,
        inclusive: true,
        linewise: false,
    }
}
