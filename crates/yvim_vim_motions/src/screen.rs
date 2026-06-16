use crate::types::*;

pub fn motion_gg(ctx: &MotionContext<'_>) -> MotionRange {
    let line = ctx
        .count
        .max(1)
        .saturating_sub(1)
        .min(ctx.line_count.saturating_sub(1));
    MotionRange {
        start_line: line,
        start_col: 0,
        end_line: line,
        end_col: 0,
        inclusive: false,
        linewise: true,
    }
}

#[allow(non_snake_case)]
pub fn motion_G(ctx: &MotionContext<'_>) -> MotionRange {
    let line = if ctx.count > 1 {
        ctx.count
            .saturating_sub(1)
            .min(ctx.line_count.saturating_sub(1))
    } else {
        ctx.line_count.saturating_sub(1)
    };
    MotionRange {
        start_line: line,
        start_col: 0,
        end_line: line,
        end_col: 0,
        inclusive: false,
        linewise: true,
    }
}

#[allow(non_snake_case)]
pub fn motion_H(ctx: &MotionContext<'_>) -> MotionRange {
    let top = ctx.top_line.unwrap_or(0);
    let height = ctx.screen_height.unwrap_or(ctx.line_count);
    let line = (top + ctx.count.max(1) - 1)
        .min(top + height.saturating_sub(1))
        .min(ctx.line_count.saturating_sub(1));
    MotionRange {
        start_line: line,
        start_col: 0,
        end_line: line,
        end_col: 0,
        inclusive: false,
        linewise: true,
    }
}

#[allow(non_snake_case)]
pub fn motion_M(ctx: &MotionContext<'_>) -> MotionRange {
    let top = ctx.top_line.unwrap_or(0);
    let height = ctx.screen_height.unwrap_or(ctx.line_count);
    let line = (top + height / 2).min(ctx.line_count.saturating_sub(1));
    MotionRange {
        start_line: line,
        start_col: 0,
        end_line: line,
        end_col: 0,
        inclusive: false,
        linewise: true,
    }
}

#[allow(non_snake_case)]
pub fn motion_L(ctx: &MotionContext<'_>) -> MotionRange {
    let top = ctx.top_line.unwrap_or(0);
    let height = ctx.screen_height.unwrap_or(ctx.line_count);
    let line = (top + height.saturating_sub(1))
        .saturating_sub(ctx.count.max(1) - 1)
        .min(ctx.line_count.saturating_sub(1));
    MotionRange {
        start_line: line,
        start_col: 0,
        end_line: line,
        end_col: 0,
        inclusive: false,
        linewise: true,
    }
}

pub fn motion_percent(ctx: &MotionContext<'_>) -> MotionRange {
    let pct = ctx.count;
    if pct == 0 || pct > 100 {
        // Match bracket pair
        motion_matching_bracket(ctx)
    } else {
        let line =
            ((ctx.line_count.saturating_sub(1)) * pct / 100).min(ctx.line_count.saturating_sub(1));
        MotionRange {
            start_line: line,
            start_col: 0,
            end_line: line,
            end_col: 0,
            inclusive: false,
            linewise: false,
        }
    }
}

fn motion_matching_bracket(ctx: &MotionContext<'_>) -> MotionRange {
    let text = ctx.current_text();
    let chars: Vec<(usize, char)> = text.char_indices().collect();
    if ctx.current_col >= chars.len() {
        return MotionRange {
            start_line: ctx.current_line,
            start_col: ctx.current_col,
            end_line: ctx.current_line,
            end_col: ctx.current_col,
            inclusive: false,
            linewise: false,
        };
    }
    let ch = chars[ctx.current_col].1;
    let pairs = [('(', ')'), ('[', ']'), ('{', '}'), ('<', '>')];
    for &(open, close) in &pairs {
        if ch == open {
            if let Some(pos) = find_matching_forward(text, ctx.current_col, open, close) {
                return MotionRange {
                    start_line: ctx.current_line,
                    start_col: pos,
                    end_line: ctx.current_line,
                    end_col: pos,
                    inclusive: true,
                    linewise: false,
                };
            }
        } else if ch == close
            && let Some(pos) = find_matching_backward(text, ctx.current_col, open, close)
        {
            return MotionRange {
                start_line: ctx.current_line,
                start_col: pos,
                end_line: ctx.current_line,
                end_col: pos,
                inclusive: true,
                linewise: false,
            };
        }
    }
    MotionRange {
        start_line: ctx.current_line,
        start_col: ctx.current_col,
        end_line: ctx.current_line,
        end_col: ctx.current_col,
        inclusive: false,
        linewise: false,
    }
}

fn find_matching_forward(text: &str, from: usize, open: char, close: char) -> Option<usize> {
    let chars: Vec<(usize, char)> = text.char_indices().collect();
    let mut depth = 0;
    for (i, &(_, ch)) in chars.iter().enumerate().skip(from) {
        if ch == open {
            depth += 1;
        } else if ch == close {
            depth -= 1;
        }
        if depth == 0 {
            return Some(i);
        }
    }
    None
}

fn find_matching_backward(text: &str, from: usize, open: char, close: char) -> Option<usize> {
    let chars: Vec<(usize, char)> = text.char_indices().collect();
    let mut depth = 0;
    for i in (0..=from).rev() {
        if chars[i].1 == close {
            depth += 1;
        } else if chars[i].1 == open {
            depth -= 1;
        }
        if depth == 0 {
            return Some(i);
        }
    }
    None
}
