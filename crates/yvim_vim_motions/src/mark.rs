//! Vim mark-based motions.
//!
//! Implements the two mark motion variants:
//! - `'` (apostrophe) jumps to the line of a mark, first non-blank column,
//!   as a linewise motion.
//! - `` ` `` (backtick) jumps to the exact position of a mark as a
//!   characterwise inclusive motion.
//!
//! Both functions return `None` when the requested mark is unset or belongs to
//! another buffer, letting callers handle missing marks gracefully.

use crate::types::*;
use yvim_vim_marks::MarkProvider;

/// Motion to the line of mark `name` (`'a`, `'B`, `'<`, etc.).
///
/// The destination column is the first non-blank character on the mark's line.
/// The returned range uses the destination as both start and end, matching the
/// convention of other cursor motions; operator callers set `start_*` to the
/// cursor position. `linewise` is `true` and `inclusive` is `true`.
pub fn motion_to_mark_line<P: MarkProvider>(
    ctx: &MotionContext<'_>,
    provider: &P,
    buffer_id: u64,
    name: char,
) -> Option<MotionRange> {
    let mark = provider.get_mark(name, buffer_id)?;
    if mark.buffer_id != buffer_id {
        return None;
    }
    let line = mark.pos.line.min(ctx.line_count.saturating_sub(1));
    let text = ctx.line_text(line);
    let col = text.chars().position(|c| !c.is_whitespace()).unwrap_or(0);
    Some(MotionRange {
        start_line: line,
        start_col: col,
        end_line: line,
        end_col: col,
        inclusive: true,
        linewise: true,
    })
}

/// Motion to the exact position of mark `name` (`` `a ``, `` `< ``, `` `` ``,
/// etc.).
///
/// The mark's byte column is converted to a grapheme column to match the rest
/// of the motion system. The returned range uses the destination as both start
/// and end. `linewise` is `false` and `inclusive` is `true`.
pub fn motion_to_mark_exact<P: MarkProvider>(
    ctx: &MotionContext<'_>,
    provider: &P,
    buffer_id: u64,
    name: char,
) -> Option<MotionRange> {
    let mark = provider.get_mark(name, buffer_id)?;
    if mark.buffer_id != buffer_id {
        return None;
    }
    let line = mark.pos.line.min(ctx.line_count.saturating_sub(1));
    let text = ctx.line_text(line);
    let col = byte_to_grapheme_col(text, mark.pos.col);
    let max_col = grapheme_count(text).saturating_sub(1);
    let col = col.min(max_col);
    Some(MotionRange {
        start_line: line,
        start_col: col,
        end_line: line,
        end_col: col,
        inclusive: true,
        linewise: false,
    })
}
