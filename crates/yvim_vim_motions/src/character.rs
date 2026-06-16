use crate::types::*;

pub fn motion_h(ctx: &MotionContext<'_>) -> MotionRange {
    let col = ctx.current_col.saturating_sub(ctx.count.max(1));
    MotionRange {
        start_line: ctx.current_line,
        start_col: col,
        end_line: ctx.current_line,
        end_col: col,
        inclusive: false,
        linewise: false,
    }
}

pub fn motion_l(ctx: &MotionContext<'_>) -> MotionRange {
    let line = ctx.current_text();
    let max_col = grapheme_count(line).saturating_sub(1);
    let col = (ctx.current_col + ctx.count.max(1)).min(max_col);
    MotionRange {
        start_line: ctx.current_line,
        start_col: col,
        end_line: ctx.current_line,
        end_col: col,
        inclusive: false,
        linewise: false,
    }
}

pub fn motion_j(ctx: &MotionContext<'_>) -> MotionRange {
    let line = (ctx.current_line + ctx.count.max(1)).min(ctx.line_count.saturating_sub(1));
    MotionRange {
        start_line: line,
        start_col: ctx.current_col,
        end_line: line,
        end_col: ctx.current_col,
        inclusive: false,
        linewise: false,
    }
}

pub fn motion_k(ctx: &MotionContext<'_>) -> MotionRange {
    let line = ctx.current_line.saturating_sub(ctx.count.max(1));
    MotionRange {
        start_line: line,
        start_col: ctx.current_col,
        end_line: line,
        end_col: ctx.current_col,
        inclusive: false,
        linewise: false,
    }
}
