use crate::types::*;

pub fn motion_f(ctx: &MotionContext<'_>, target: char) -> MotionRange {
    let text = ctx.current_text();
    let chars: Vec<(usize, char)> = text.char_indices().collect();
    let mut found = None;
    for _ in 0..ctx.count.max(1) {
        let start = found.map(|i| i + 1).unwrap_or(ctx.current_col + 1);
        let start = start.min(chars.len());
        found = chars[start..]
            .iter()
            .position(|&(_, c)| c == target)
            .map(|i| start + i)
            .or(found);
    }
    let col = found.unwrap_or(ctx.current_col);
    MotionRange {
        start_line: ctx.current_line,
        start_col: col,
        end_line: ctx.current_line,
        end_col: col,
        inclusive: true,
        linewise: false,
    }
}

#[allow(non_snake_case)]
pub fn motion_F(ctx: &MotionContext<'_>, target: char) -> MotionRange {
    let text = ctx.current_text();
    let chars: Vec<(usize, char)> = text.char_indices().collect();
    let mut found = None;
    for _ in 0..ctx.count.max(1) {
        let end = found.unwrap_or(ctx.current_col);
        let end = end.min(chars.len());
        found = chars[..end]
            .iter()
            .rposition(|&(_, c)| c == target)
            .or(found);
    }
    let col = found.unwrap_or(ctx.current_col);
    MotionRange {
        start_line: ctx.current_line,
        start_col: col,
        end_line: ctx.current_line,
        end_col: col,
        inclusive: false,
        linewise: false,
    }
}

pub fn motion_t(ctx: &MotionContext<'_>, target: char) -> MotionRange {
    let mut r = motion_f(ctx, target);
    if r.end_col > 0 {
        r.end_col -= 1;
        r.inclusive = true;
    }
    r
}

#[allow(non_snake_case)]
pub fn motion_T(ctx: &MotionContext<'_>, target: char) -> MotionRange {
    let mut r = motion_F(ctx, target);
    if r.end_col != ctx.current_col && r.end_col + 1 < ctx.current_text().chars().count() {
        r.end_col += 1;
    }
    r
}
