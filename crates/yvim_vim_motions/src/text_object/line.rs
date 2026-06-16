//! Line text object (inner/around line).

use crate::types::*;

pub fn text_object_line(ctx: &MotionContext<'_>, inner: bool) -> MotionRange {
    let text = ctx.current_text();
    if inner {
        let trimmed = text.trim_start();
        let start = text.len() - trimmed.len();
        let content = trimmed.trim_end();
        if content.is_empty() {
            return MotionRange {
                start_line: ctx.current_line,
                start_col: 0,
                end_line: ctx.current_line,
                end_col: 0,
                inclusive: true,
                linewise: false,
            };
        }
        let start_col = text[..start].chars().count();
        let end_col = start_col + content.chars().count().saturating_sub(1);
        MotionRange {
            start_line: ctx.current_line,
            start_col,
            end_line: ctx.current_line,
            end_col,
            inclusive: true,
            linewise: false,
        }
    } else {
        let end_col = text.chars().count().saturating_sub(1);
        MotionRange {
            start_line: ctx.current_line,
            start_col: 0,
            end_line: ctx.current_line,
            end_col,
            inclusive: true,
            linewise: false,
        }
    }
}
