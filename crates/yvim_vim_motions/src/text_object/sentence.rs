//! Sentence text object.

use crate::types::*;

pub fn text_object_sentence(ctx: &MotionContext<'_>, inner: bool) -> MotionRange {
    let text = ctx.current_text();
    let chars: Vec<(usize, char)> = text.char_indices().collect();
    let col = ctx.current_col.min(chars.len().saturating_sub(1));

    // Find sentence boundaries in current line
    // A sentence ends with . ! ? followed by space or end of line
    let mut sentence_starts: Vec<usize> = vec![0];
    let mut i = 0;
    while i < chars.len() {
        if matches!(chars[i].1, '.' | '!' | '?') {
            let mut j = i + 1;
            while j < chars.len() && matches!(chars[j].1, '.' | '!' | '?') {
                j += 1;
            }
            while j < chars.len() && chars[j].1.is_whitespace() {
                j += 1;
            }
            if j < chars.len() {
                sentence_starts.push(j);
            }
            i = j;
        } else {
            i += 1;
        }
    }

    // Find which sentence contains the cursor
    let mut sent_idx = sentence_starts.len().saturating_sub(1);
    for (idx, &s) in sentence_starts.iter().enumerate() {
        if col < s {
            sent_idx = idx.saturating_sub(1);
            break;
        }
    }

    let sent_start = sentence_starts[sent_idx];
    let sent_end = if sent_idx + 1 < sentence_starts.len() {
        sentence_starts[sent_idx + 1].saturating_sub(1)
    } else {
        chars.len().saturating_sub(1)
    };

    if inner {
        // Skip leading whitespace
        let mut s = sent_start;
        while s < chars.len() && chars[s].1.is_whitespace() {
            s += 1;
        }
        // Skip trailing whitespace/punctuation for inner
        let mut e = sent_end;
        while e > s && (chars[e].1.is_whitespace() || matches!(chars[e].1, '.' | '!' | '?')) {
            e -= 1;
        }
        MotionRange {
            start_line: ctx.current_line,
            start_col: s,
            end_line: ctx.current_line,
            end_col: e,
            inclusive: true,
            linewise: false,
        }
    } else {
        // Include trailing whitespace/punctuation
        MotionRange {
            start_line: ctx.current_line,
            start_col: sent_start,
            end_line: ctx.current_line,
            end_col: sent_end,
            inclusive: true,
            linewise: false,
        }
    }
}
