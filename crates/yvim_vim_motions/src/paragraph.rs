use crate::types::*;

pub fn motion_paragraph_forward(ctx: &MotionContext<'_>) -> MotionRange {
    let mut line = ctx.current_line;
    for _ in 0..ctx.count.max(1) {
        line += 1;
        while line < ctx.line_count && !ctx.line_text(line).trim().is_empty() {
            line += 1;
        }
        while line < ctx.line_count && ctx.line_text(line).trim().is_empty() {
            line += 1;
        }
    }
    let line = line.min(ctx.line_count.saturating_sub(1));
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

pub fn motion_paragraph_backward(ctx: &MotionContext<'_>) -> MotionRange {
    let mut line = ctx.current_line;
    for _ in 0..ctx.count.max(1) {
        if line == 0 {
            break;
        }
        line -= 1;
        while line > 0 && !ctx.line_text(line).trim().is_empty() {
            line -= 1;
        }
        while line > 0 && ctx.line_text(line).trim().is_empty() {
            line -= 1;
        }
    }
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

pub fn motion_sentence_forward(ctx: &MotionContext<'_>) -> MotionRange {
    if ctx.line_count == 0 {
        return MotionRange {
            start_line: 0,
            start_col: 0,
            end_line: 0,
            end_col: 0,
            inclusive: false,
            linewise: false,
        };
    }
    let mut line = ctx.current_line;
    let mut col = ctx.current_col;
    for _ in 0..ctx.count.max(1) {
        let text = ctx.line_text(line);
        let chars: Vec<(usize, char)> = text.char_indices().collect();
        if chars.is_empty() {
            // Empty line: move to the next non-empty line.
            line += 1;
            while line < ctx.line_count && ctx.line_text(line).trim().is_empty() {
                line += 1;
            }
            col = 0;
            continue;
        }
        // Find next sentence end: . ! ? followed by space or end of line
        let mut found = false;
        let start = col;
        for i in start..chars.len() {
            if matches!(chars[i].1, '.' | '!' | '?') {
                // Skip repeated punctuation
                let mut j = i + 1;
                while j < chars.len() && matches!(chars[j].1, '.' | '!' | '?') {
                    j += 1;
                }
                // Skip whitespace
                while j < chars.len() && chars[j].1.is_whitespace() {
                    j += 1;
                }
                if j < chars.len() || (i + 1 < chars.len() && chars[i + 1].1.is_whitespace()) {
                    col = j;
                    found = true;
                    break;
                }
            }
        }
        if !found {
            // Move to next non-empty line
            line += 1;
            while line < ctx.line_count && ctx.line_text(line).trim().is_empty() {
                line += 1;
            }
            col = 0;
        }
    }
    let line = line.min(ctx.line_count.saturating_sub(1));
    let text = ctx.line_text(line);
    let col = col.min(text.chars().count().saturating_sub(1));
    MotionRange {
        start_line: line,
        start_col: col,
        end_line: line,
        end_col: col,
        inclusive: false,
        linewise: false,
    }
}

pub fn motion_sentence_backward(ctx: &MotionContext<'_>) -> MotionRange {
    if ctx.line_count == 0 {
        return MotionRange {
            start_line: 0,
            start_col: 0,
            end_line: 0,
            end_col: 0,
            inclusive: false,
            linewise: false,
        };
    }
    let mut line = ctx.current_line;
    let mut col = ctx.current_col;
    for _ in 0..ctx.count.max(1) {
        let text = ctx.line_text(line);
        let chars: Vec<(usize, char)> = text.char_indices().collect();
        if chars.is_empty() {
            // Empty line: move to the previous non-empty line.
            if line > 0 {
                line -= 1;
                while line > 0 && ctx.line_text(line).trim().is_empty() {
                    line -= 1;
                }
                let new_text = ctx.line_text(line);
                col = new_text.chars().count().saturating_sub(1);
            }
            continue;
        }
        // Find previous sentence end
        let mut found = false;
        let end = col.saturating_sub(1).min(chars.len() - 1);
        for i in (0..=end).rev() {
            if matches!(chars[i].1, '.' | '!' | '?') {
                // Skip repeated punctuation backward
                let mut j = i.saturating_sub(1);
                while j > 0 && matches!(chars[j].1, '.' | '!' | '?') {
                    j -= 1;
                }
                // Skip whitespace before the sentence end
                let mut k = j;
                while k > 0 && chars[k].1.is_whitespace() {
                    k -= 1;
                }
                if k > 0 || i > 0 {
                    col = k + 1;
                    found = true;
                    break;
                }
            }
        }
        if !found {
            // No sentence end before cursor — go to start of line / previous line
            if col > 0 {
                col = 0;
            } else if line > 0 {
                line -= 1;
                while line > 0 && ctx.line_text(line).trim().is_empty() {
                    line -= 1;
                }
                let new_text = ctx.line_text(line);
                col = new_text.chars().count().saturating_sub(1);
            }
        }
    }
    let line = line.min(ctx.line_count.saturating_sub(1));
    let text = ctx.line_text(line);
    let col = col.min(text.chars().count().saturating_sub(1));
    MotionRange {
        start_line: line,
        start_col: col,
        end_line: line,
        end_col: col,
        inclusive: false,
        linewise: false,
    }
}
