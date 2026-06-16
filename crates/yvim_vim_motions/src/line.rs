use crate::types::*;

pub fn motion_0(ctx: &MotionContext<'_>) -> MotionRange {
    MotionRange {
        start_line: ctx.current_line,
        start_col: 0,
        end_line: ctx.current_line,
        end_col: 0,
        inclusive: false,
        linewise: false,
    }
}

pub fn motion_caret(ctx: &MotionContext<'_>) -> MotionRange {
    let text = ctx.current_text();
    let col = text.chars().position(|c| !c.is_whitespace()).unwrap_or(0);
    MotionRange {
        start_line: ctx.current_line,
        start_col: col,
        end_line: ctx.current_line,
        end_col: col,
        inclusive: false,
        linewise: false,
    }
}

pub fn motion_dollar(ctx: &MotionContext<'_>) -> MotionRange {
    let text = ctx.current_text();
    let col = grapheme_count(text).saturating_sub(1);
    MotionRange {
        start_line: ctx.current_line,
        start_col: col,
        end_line: ctx.current_line,
        end_col: col,
        inclusive: true,
        linewise: false,
    }
}

pub fn motion_g_(ctx: &MotionContext<'_>) -> MotionRange {
    let text = ctx.current_text();
    let col = grapheme_count(text.trim_end()).saturating_sub(1);
    MotionRange {
        start_line: ctx.current_line,
        start_col: col,
        end_line: ctx.current_line,
        end_col: col,
        inclusive: true,
        linewise: false,
    }
}

pub fn motion_plus(ctx: &MotionContext<'_>) -> MotionRange {
    let line = (ctx.current_line + ctx.count.max(1)).min(ctx.line_count.saturating_sub(1));
    let text = ctx.line_text(line);
    let col = text.chars().position(|c| !c.is_whitespace()).unwrap_or(0);
    MotionRange {
        start_line: line,
        start_col: col,
        end_line: line,
        end_col: col,
        inclusive: false,
        linewise: false,
    }
}

pub fn motion_minus(ctx: &MotionContext<'_>) -> MotionRange {
    let line = ctx.current_line.saturating_sub(ctx.count.max(1));
    let text = ctx.line_text(line);
    let col = text.chars().position(|c| !c.is_whitespace()).unwrap_or(0);
    MotionRange {
        start_line: line,
        start_col: col,
        end_line: line,
        end_col: col,
        inclusive: false,
        linewise: false,
    }
}

pub fn motion_underscore(ctx: &MotionContext<'_>) -> MotionRange {
    let line = (ctx.current_line + ctx.count.max(1) - 1).min(ctx.line_count.saturating_sub(1));
    let text = ctx.line_text(line);
    let col = text.chars().position(|c| !c.is_whitespace()).unwrap_or(0);
    MotionRange {
        start_line: line,
        start_col: col,
        end_line: line,
        end_col: col,
        inclusive: false,
        linewise: false,
    }
}
