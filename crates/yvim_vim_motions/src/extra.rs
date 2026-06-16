use crate::line::*;
use crate::types::*;

pub fn motion_ge(ctx: &MotionContext<'_>) -> MotionRange {
    let mut line = ctx.current_line;
    let mut col = ctx.current_col;
    for i in 0..ctx.count.max(1) {
        let text = ctx.line_text(line);
        let chars: Vec<(usize, char)> = text.char_indices().collect();
        if col == 0 && line > 0 {
            line -= 1;
            let prev = ctx.line_text(line);
            col = prev.chars().count().saturating_sub(1);
            continue;
        }
        if chars.is_empty() {
            break;
        }
        // Move back one char
        col = col.saturating_sub(1);
        // Skip whitespace backward
        while col > 0 && classify_char(chars[col].1) == CharClass::Whitespace {
            col -= 1;
        }
        if col == 0 && i + 1 < ctx.count.max(1) {
            continue;
        }
        // If not the last iteration, skip to start of this word so next iteration finds previous
        if i + 1 < ctx.count.max(1) {
            let word_class = classify_char(chars[col].1);
            while col > 0 && classify_char(chars[col.saturating_sub(1)].1) == word_class {
                col -= 1;
            }
        }
    }
    MotionRange {
        start_line: line,
        start_col: col,
        end_line: line,
        end_col: col,
        inclusive: true,
        linewise: false,
    }
}

#[allow(non_snake_case)]
pub fn motion_gE(ctx: &MotionContext<'_>) -> MotionRange {
    let mut line = ctx.current_line;
    let mut col = ctx.current_col;
    for _ in 0..ctx.count.max(1) {
        let text = ctx.line_text(line);
        let chars: Vec<(usize, char)> = text.char_indices().collect();
        if col == 0 && line > 0 {
            line -= 1;
            let prev = ctx.line_text(line);
            col = prev.chars().count().saturating_sub(1);
            continue;
        }
        if chars.is_empty() {
            break;
        }
        col = col.saturating_sub(1);
        while col > 0 && chars[col].1.is_whitespace() {
            col -= 1;
        }
        while col > 0 && !chars[col.saturating_sub(1)].1.is_whitespace() {
            col -= 1;
        }
    }
    MotionRange {
        start_line: line,
        start_col: col,
        end_line: line,
        end_col: col,
        inclusive: true,
        linewise: false,
    }
}

pub fn motion_goto_column(ctx: &MotionContext<'_>) -> MotionRange {
    let col = ctx.count.max(1).saturating_sub(1);
    let text = ctx.current_text();
    let max_col = text.chars().count().saturating_sub(1);
    let col = col.min(max_col);
    MotionRange {
        start_line: ctx.current_line,
        start_col: col,
        end_line: ctx.current_line,
        end_col: col,
        inclusive: false,
        linewise: false,
    }
}

pub fn motion_gj(ctx: &MotionContext<'_>) -> MotionRange {
    // Screen line down — for now same as j (no wrapping)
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

pub fn motion_gk(ctx: &MotionContext<'_>) -> MotionRange {
    // Screen line up — for now same as k (no wrapping)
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

pub fn motion_g0(ctx: &MotionContext<'_>) -> MotionRange {
    // Screen line start — same as 0 when no wrapping
    motion_0(ctx)
}

pub fn motion_gcaret(ctx: &MotionContext<'_>) -> MotionRange {
    // Screen line first non-blank — same as ^ when no wrapping
    motion_caret(ctx)
}

pub fn motion_gdollar(ctx: &MotionContext<'_>) -> MotionRange {
    // Screen line end — same as $ when no wrapping
    motion_dollar(ctx)
}

pub fn motion_gm(ctx: &MotionContext<'_>) -> MotionRange {
    // Middle of screen line
    let text = ctx.current_text();
    let col = text.chars().count() / 2;
    MotionRange {
        start_line: ctx.current_line,
        start_col: col,
        end_line: ctx.current_line,
        end_col: col,
        inclusive: false,
        linewise: false,
    }
}
