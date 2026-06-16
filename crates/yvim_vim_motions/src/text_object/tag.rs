//! HTML/XML tag text object.

use crate::types::*;

/// Convert a byte offset in `text` to a char (grapheme-unaware) column index.
fn byte_to_col(text: &str, byte_offset: usize) -> usize {
    text[..byte_offset.min(text.len())].chars().count()
}

pub fn text_object_tag(ctx: &MotionContext<'_>, inner: bool) -> MotionRange {
    let text = ctx.current_text();
    let col = ctx.current_col;

    // Byte offset of the cursor position in the current line.
    let cursor_byte = text
        .char_indices()
        .nth(col)
        .map(|(i, _)| i)
        .unwrap_or(text.len());

    // Find opening <tag> before cursor.
    let before = &text[..cursor_byte];
    let mut start_tag = None;
    for (i, _) in before.match_indices('<') {
        if let Some(close) = before[i..].find('>') {
            let tag_content = &before[i + 1..i + close];
            if !tag_content.starts_with('/')
                && !tag_content.starts_with('!')
                && !tag_content.starts_with('?')
            {
                start_tag = Some((
                    i,
                    i + close + 1,
                    tag_content
                        .split_whitespace()
                        .next()
                        .unwrap_or(tag_content)
                        .to_string(),
                ));
            }
        }
    }

    let Some((start_open_byte, end_open_byte, tag_name)) = start_tag else {
        return MotionRange {
            start_line: ctx.current_line,
            start_col: col,
            end_line: ctx.current_line,
            end_col: col,
            inclusive: false,
            linewise: false,
        };
    };

    // Find closing </tag> after the opening tag.
    let after = &text[end_open_byte..];
    let close_pat = format!("</{}>", tag_name);
    let Some(close_pos) = after.find(&close_pat) else {
        return MotionRange {
            start_line: ctx.current_line,
            start_col: col,
            end_line: ctx.current_line,
            end_col: col,
            inclusive: false,
            linewise: false,
        };
    };

    let end_close_byte = end_open_byte + close_pos + close_pat.len();

    let start_open_col = byte_to_col(text, start_open_byte);
    let end_open_col = byte_to_col(text, end_open_byte);
    let end_close_col = byte_to_col(text, end_close_byte);

    if inner {
        let inner_start_col = end_open_col;
        let inner_end_col = byte_to_col(text, end_open_byte + close_pos).saturating_sub(1);
        MotionRange {
            start_line: ctx.current_line,
            start_col: inner_start_col,
            end_line: ctx.current_line,
            end_col: inner_end_col.max(inner_start_col),
            inclusive: true,
            linewise: false,
        }
    } else {
        MotionRange {
            start_line: ctx.current_line,
            start_col: start_open_col,
            end_line: ctx.current_line,
            end_col: end_close_col.saturating_sub(1),
            inclusive: true,
            linewise: false,
        }
    }
}
