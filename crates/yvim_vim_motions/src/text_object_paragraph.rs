use crate::types::*;

pub fn text_object_paragraph(ctx: &MotionContext<'_>, inner: bool) -> MotionRange {
    let mut start = ctx.current_line;
    while start > 0 && !ctx.line_text(start).trim().is_empty() {
        start -= 1;
    }
    let mut end = ctx.current_line;
    while end + 1 < ctx.line_count && !ctx.line_text(end + 1).trim().is_empty() {
        end += 1;
    }
    if !inner {
        while start > 0 && ctx.line_text(start - 1).trim().is_empty() {
            start -= 1;
        }
        while end + 1 < ctx.line_count && ctx.line_text(end + 1).trim().is_empty() {
            end += 1;
        }
    }
    MotionRange {
        start_line: start,
        start_col: 0,
        end_line: end,
        end_col: ctx.line_text(end).chars().count().saturating_sub(1),
        inclusive: true,
        linewise: true,
    }
}
