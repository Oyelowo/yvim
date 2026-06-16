use crate::types::*;

pub fn motion_w(ctx: &MotionContext<'_>) -> MotionRange {
    let mut line = ctx.current_line;
    let mut col = ctx.current_col;
    for _ in 0..ctx.count.max(1) {
        let text = ctx.line_text(line);
        let chars: Vec<(usize, char)> = text.char_indices().collect();
        if col >= chars.len() && line + 1 < ctx.line_count {
            line += 1;
            col = 0;
            continue;
        }
        if chars.is_empty() {
            break;
        }
        let start_class = classify_char(chars[col.min(chars.len() - 1)].1);
        // Skip current word
        while col < chars.len()
            && classify_char(chars[col].1) == start_class
            && start_class != CharClass::Whitespace
        {
            col += 1;
        }
        // Skip whitespace
        while col < chars.len() && classify_char(chars[col].1) == CharClass::Whitespace {
            col += 1;
        }
        if col >= chars.len() && line + 1 < ctx.line_count {
            line += 1;
            col = 0;
        }
    }
    MotionRange {
        start_line: line,
        start_col: col,
        end_line: line,
        end_col: col,
        inclusive: false,
        linewise: false,
    }
}

pub fn motion_b(ctx: &MotionContext<'_>) -> MotionRange {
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
        // Skip whitespace backward
        while col > 0 && classify_char(chars[col.saturating_sub(1)].1) == CharClass::Whitespace {
            col -= 1;
        }
        if col == 0 {
            continue;
        }
        let target_class = classify_char(chars[col.saturating_sub(1)].1);
        while col > 0 && classify_char(chars[col.saturating_sub(1)].1) == target_class {
            col -= 1;
        }
    }
    MotionRange {
        start_line: line,
        start_col: col,
        end_line: line,
        end_col: col,
        inclusive: false,
        linewise: false,
    }
}

pub fn motion_e(ctx: &MotionContext<'_>) -> MotionRange {
    let mut line = ctx.current_line;
    let mut col = ctx.current_col;
    for _ in 0..ctx.count.max(1) {
        let text = ctx.line_text(line);
        let chars: Vec<(usize, char)> = text.char_indices().collect();
        if col >= chars.len() {
            if line + 1 < ctx.line_count {
                line += 1;
                col = 0;
                continue;
            } else if chars.is_empty() {
                break;
            } else {
                col = chars.len() - 1;
                break;
            }
        }
        if chars.is_empty() {
            break;
        }
        // Move to next char if at whitespace
        while col + 1 < chars.len() && classify_char(chars[col].1) == CharClass::Whitespace {
            col += 1;
        }
        if col >= chars.len() {
            if line + 1 < ctx.line_count {
                line += 1;
                col = 0;
                continue;
            } else {
                col = chars.len().saturating_sub(1);
                break;
            }
        }
        let word_class = classify_char(chars[col].1);
        // Move to end of word
        while col + 1 < chars.len()
            && classify_char(chars[col + 1].1) == word_class
            && word_class != CharClass::Whitespace
        {
            col += 1;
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
pub fn motion_W(ctx: &MotionContext<'_>) -> MotionRange {
    let mut line = ctx.current_line;
    let mut col = ctx.current_col;
    for _ in 0..ctx.count.max(1) {
        let text = ctx.line_text(line);
        let chars: Vec<(usize, char)> = text.char_indices().collect();
        if col >= chars.len() && line + 1 < ctx.line_count {
            line += 1;
            col = 0;
            continue;
        }
        while col < chars.len() && !chars[col].1.is_whitespace() {
            col += 1;
        }
        while col < chars.len() && chars[col].1.is_whitespace() {
            col += 1;
        }
        if col >= chars.len() && line + 1 < ctx.line_count {
            line += 1;
            col = 0;
        }
    }
    MotionRange {
        start_line: line,
        start_col: col,
        end_line: line,
        end_col: col,
        inclusive: false,
        linewise: false,
    }
}

#[allow(non_snake_case)]
pub fn motion_B(ctx: &MotionContext<'_>) -> MotionRange {
    let mut line = ctx.current_line;
    let mut col = ctx.current_col;
    for _ in 0..ctx.count.max(1) {
        let text = ctx.line_text(line);
        let chars: Vec<(usize, char)> = text.char_indices().collect();
        if col == 0 && line > 0 {
            line -= 1;
            col = ctx.line_text(line).chars().count().saturating_sub(1);
            continue;
        }
        while col > 0 && chars[col.saturating_sub(1)].1.is_whitespace() {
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
        inclusive: false,
        linewise: false,
    }
}

#[allow(non_snake_case)]
pub fn motion_E(ctx: &MotionContext<'_>) -> MotionRange {
    let mut line = ctx.current_line;
    let mut col = ctx.current_col;
    for _ in 0..ctx.count.max(1) {
        let text = ctx.line_text(line);
        let chars: Vec<(usize, char)> = text.char_indices().collect();
        if col >= chars.len() && line + 1 < ctx.line_count {
            line += 1;
            col = 0;
            continue;
        }
        while col + 1 < chars.len() && chars[col].1.is_whitespace() {
            col += 1;
        }
        while col + 1 < chars.len() && !chars[col + 1].1.is_whitespace() {
            col += 1;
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
