//! Bracket/paren/brace text object.

use crate::types::*;

pub fn text_object_bracket(
    ctx: &MotionContext<'_>,
    open: char,
    close: char,
    inner: bool,
) -> MotionRange {
    // Search backward for opening bracket across multiple lines
    let mut start = None;
    let mut depth = 0;

    {
        let text = ctx.line_text(ctx.current_line);
        let chars: Vec<(usize, char)> = text.char_indices().collect();
        let col = ctx.current_col.min(chars.len().saturating_sub(1));
        for i in (0..=col).rev() {
            if chars[i].1 == close {
                depth += 1;
            } else if chars[i].1 == open {
                if depth == 0 {
                    start = Some((ctx.current_line, i));
                    break;
                } else {
                    depth -= 1;
                }
            }
        }
    }

    if start.is_none() {
        'outer: for line_idx in (0..ctx.current_line).rev() {
            let text = ctx.line_text(line_idx);
            let chars: Vec<(usize, char)> = text.char_indices().collect();
            for i in (0..chars.len()).rev() {
                if chars[i].1 == close {
                    depth += 1;
                } else if chars[i].1 == open {
                    if depth == 0 {
                        start = Some((line_idx, i));
                        break 'outer;
                    } else {
                        depth -= 1;
                    }
                }
            }
        }
    }

    let Some((start_line, start_col)) = start else {
        return MotionRange {
            start_line: ctx.current_line,
            start_col: ctx.current_col,
            end_line: ctx.current_line,
            end_col: ctx.current_col,
            inclusive: false,
            linewise: false,
        };
    };

    // Search forward from start for closing bracket across multiple lines
    let mut end = None;
    let mut depth = 0;

    {
        let text = ctx.line_text(start_line);
        let chars: Vec<(usize, char)> = text.char_indices().collect();
        for (i, &(_, ch)) in chars.iter().enumerate().skip(start_col) {
            if ch == open {
                depth += 1;
            } else if ch == close {
                depth -= 1;
                if depth == 0 {
                    end = Some((start_line, i));
                    break;
                }
            }
        }
    }

    if end.is_none() {
        'outer: for line_idx in (start_line + 1)..ctx.line_count {
            let text = ctx.line_text(line_idx);
            let chars: Vec<(usize, char)> = text.char_indices().collect();
            for (i, &(_, ch)) in chars.iter().enumerate() {
                if ch == open {
                    depth += 1;
                } else if ch == close {
                    depth -= 1;
                    if depth == 0 {
                        end = Some((line_idx, i));
                        break 'outer;
                    }
                }
            }
        }
    }

    let Some((end_line, end_col)) = end else {
        return MotionRange {
            start_line: ctx.current_line,
            start_col: ctx.current_col,
            end_line: ctx.current_line,
            end_col: ctx.current_col,
            inclusive: false,
            linewise: false,
        };
    };

    let result_start_col = if inner { start_col + 1 } else { start_col };
    let result_end_col = if inner {
        end_col.saturating_sub(1).max(result_start_col)
    } else {
        end_col
    };
    MotionRange {
        start_line,
        start_col: result_start_col,
        end_line,
        end_col: result_end_col,
        inclusive: true,
        linewise: false,
    }
}
