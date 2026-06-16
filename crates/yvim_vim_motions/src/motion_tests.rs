//! Additional unit and property tests for `yvim_vim_motions`.

mod character;
mod extra;
mod find;
mod line;
mod paragraph;
mod screen;
mod search;
mod text_objects;
mod types;
mod word;

use crate::types::*;

pub(crate) fn ctx<'a>(lines: &'a [String], line: usize, col: usize) -> MotionContext<'a> {
    MotionContext {
        lines,
        current_line: line,
        current_col: col,
        count: 1,
        line_count: lines.len(),
        screen_height: None,
        top_line: None,
    }
}

pub(crate) fn ctx_count<'a>(
    lines: &'a [String],
    line: usize,
    col: usize,
    count: usize,
) -> MotionContext<'a> {
    MotionContext {
        lines,
        current_line: line,
        current_col: col,
        count,
        line_count: lines.len(),
        screen_height: None,
        top_line: None,
    }
}

pub(crate) fn ctx_screen<'a>(
    lines: &'a [String],
    line: usize,
    col: usize,
    screen_height: usize,
    top_line: usize,
) -> MotionContext<'a> {
    MotionContext {
        lines,
        current_line: line,
        current_col: col,
        count: 1,
        line_count: lines.len(),
        screen_height: Some(screen_height),
        top_line: Some(top_line),
    }
}
