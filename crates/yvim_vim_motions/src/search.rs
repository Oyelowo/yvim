use crate::types::*;
use regex::Regex;

pub fn motion_search_forward(ctx: &MotionContext<'_>, pattern: &str) -> Option<MotionRange> {
    let re = Regex::new(pattern).ok()?;
    let start_line = ctx.current_line;
    let start_col = ctx.current_col;

    // Search from current position to end
    for line in start_line..ctx.line_count {
        let text = ctx.line_text(line);
        let byte_offset = if line == start_line {
            text.char_indices()
                .nth(start_col + 1)
                .map(|(i, _)| i)
                .unwrap_or(text.len())
        } else {
            0
        };
        if let Some(m) = re.find_at(text, byte_offset) {
            let col = text[..m.start()].chars().count();
            return Some(MotionRange {
                start_line: line,
                start_col: col,
                end_line: line,
                end_col: col,
                inclusive: false,
                linewise: false,
            });
        }
    }

    // Wrap around
    for line in 0..=start_line {
        let text = ctx.line_text(line);
        let search_end = if line == start_line {
            text.char_indices()
                .nth(start_col)
                .map(|(i, _)| i)
                .unwrap_or(text.len())
        } else {
            text.len()
        };
        if let Some(m) = re.find(&text[..search_end]) {
            let col = text[..m.start()].chars().count();
            return Some(MotionRange {
                start_line: line,
                start_col: col,
                end_line: line,
                end_col: col,
                inclusive: false,
                linewise: false,
            });
        }
    }

    None
}

pub fn motion_search_backward(ctx: &MotionContext<'_>, pattern: &str) -> Option<MotionRange> {
    let re = Regex::new(pattern).ok()?;
    let start_line = ctx.current_line;
    let start_col = ctx.current_col;

    // Search backward from current
    for line in (0..=start_line).rev() {
        let text = ctx.line_text(line);
        let byte_end = if line == start_line {
            text.char_indices()
                .nth(start_col)
                .map(|(i, _)| i)
                .unwrap_or(text.len())
        } else {
            text.len()
        };
        let mut last = None;
        for m in re.find_iter(&text[..byte_end]) {
            last = Some(m);
        }
        if let Some(m) = last {
            let col = text[..m.start()].chars().count();
            return Some(MotionRange {
                start_line: line,
                start_col: col,
                end_line: line,
                end_col: col,
                inclusive: false,
                linewise: false,
            });
        }
    }

    // Wrap around
    for line in (start_line..ctx.line_count).rev() {
        let text = ctx.line_text(line);
        let byte_start = if line == start_line {
            text.char_indices()
                .nth(start_col + 1)
                .map(|(i, _)| i)
                .unwrap_or(text.len())
        } else {
            0
        };
        let mut last = None;
        for m in re.find_iter(&text[byte_start..]) {
            last = Some(m);
        }
        if let Some(m) = last {
            let col =
                text[..byte_start].chars().count() + text[byte_start..m.start()].chars().count();
            return Some(MotionRange {
                start_line: line,
                start_col: col,
                end_line: line,
                end_col: col,
                inclusive: false,
                linewise: false,
            });
        }
    }

    None
}
