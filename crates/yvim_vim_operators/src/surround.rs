use crate::types::{OperatorContext, OperatorError, OperatorResult};

/// Map a user-supplied delimiter to its opening/closing pair.
fn delimiter_pair(delimiter: char) -> Result<(char, char), OperatorError> {
    match delimiter {
        '(' | ')' => Ok(('(', ')')),
        '[' | ']' => Ok(('[', ']')),
        '{' | '}' => Ok(('{', '}')),
        '<' | '>' => Ok(('<', '>')),
        '"' => Ok(('"', '"')),
        '\'' => Ok(('\'', '\'')),
        '`' => Ok(('`', '`')),
        _ => Err(OperatorError::InvalidSurroundDelimiter(
            delimiter.to_string(),
        )),
    }
}

/// Remove the outermost matching pair of `open`/`close` from `text`.
/// Returns `Some((prefix, inner, suffix))` if a pair was found.
fn strip_pair(text: &str, open: char, close: char) -> Option<(String, String, String)> {
    let chars = text.char_indices();
    let mut depth = 0;
    let mut open_idx = 0;

    for (idx, c) in chars {
        if c == open && (open != close || depth == 0) {
            if depth == 0 {
                open_idx = idx;
            }
            depth += 1;
        } else if c == close && depth > 0 {
            depth -= 1;
            if depth == 0 {
                let prefix: String = text[..open_idx].chars().collect();
                let inner: String = text[open_idx + open.len_utf8()..idx].chars().collect();
                let suffix: String = text[idx + close.len_utf8()..].chars().collect();
                return Some((prefix, inner, suffix));
            }
        }
    }
    None
}

/// Find and remove the outermost surround pair from `text`.
fn strip_any_pair(text: &str) -> Option<(String, String, String)> {
    let pairs = [
        ('(', ')'),
        ('[', ']'),
        ('{', '}'),
        ('<', '>'),
        ('"', '"'),
        ('\'', '\''),
        ('`', '`'),
    ];
    for (open, close) in pairs {
        if let Some(result) = strip_pair(text, open, close) {
            return Some(result);
        }
    }
    None
}

/// Add a surround delimiter pair around the selected text.
pub fn op_add_surround(
    ctx: &OperatorContext<'_>,
    delimiter: char,
) -> Result<OperatorResult, OperatorError> {
    let (open, close) = delimiter_pair(delimiter)?;
    let mut new_lines: Vec<String> = ctx.lines.to_vec();
    let (sl, sc, el, ec, has_lines) = ctx.clamped();

    if !has_lines {
        return Ok(OperatorResult {
            new_text: new_lines.join("\n"),
            cursor_line: sl,
            cursor_col: sc,
            yanked_text: None,
        });
    }

    if ctx.linewise {
        for line in &mut new_lines[sl..=el] {
            *line = format!("{}{}{}", open, line, close);
        }
        return Ok(OperatorResult {
            new_text: new_lines.join("\n"),
            cursor_line: sl,
            cursor_col: sc.saturating_add(1),
            yanked_text: None,
        });
    }

    if sl == el {
        let line = &mut new_lines[sl];
        let chars: Vec<char> = line.chars().collect();
        let end = if ctx.inclusive { ec + 1 } else { ec };
        let start = sc.min(chars.len());
        let end = end.min(chars.len());

        let mut result: String = chars[..start].iter().collect();
        result.push(open);
        if start < end {
            result.extend(&chars[start..end]);
        }
        result.push(close);
        result.extend(&chars[end..]);
        *line = result;

        Ok(OperatorResult {
            new_text: new_lines.join("\n"),
            cursor_line: sl,
            cursor_col: sc,
            yanked_text: None,
        })
    } else {
        // Multi-line charwise: place opening delimiter at the start of the
        // selection and closing delimiter at the end of the selection.
        {
            let start_line = &mut new_lines[sl];
            let chars: Vec<char> = start_line.chars().collect();
            let start = sc.min(chars.len());
            let mut result: String = chars[..start].iter().collect();
            result.push(open);
            result.extend(&chars[start..]);
            *start_line = result;
        }
        {
            let end_line = &mut new_lines[el];
            let chars: Vec<char> = end_line.chars().collect();
            let end = if ctx.inclusive { ec + 1 } else { ec };
            let end = end.min(chars.len());
            let mut result: String = chars[..end].iter().collect();
            result.push(close);
            result.extend(&chars[end..]);
            *end_line = result;
        }

        Ok(OperatorResult {
            new_text: new_lines.join("\n"),
            cursor_line: sl,
            cursor_col: sc,
            yanked_text: None,
        })
    }
}

/// Delete the outermost surround pair from the selected text.
pub fn op_delete_surround(ctx: &OperatorContext<'_>) -> Result<OperatorResult, OperatorError> {
    let mut new_lines: Vec<String> = ctx.lines.to_vec();
    let (sl, sc, el, ec, has_lines) = ctx.clamped();

    if !has_lines {
        return Ok(OperatorResult {
            new_text: new_lines.join("\n"),
            cursor_line: sl,
            cursor_col: sc,
            yanked_text: None,
        });
    }

    if ctx.linewise {
        for line in &mut new_lines[sl..=el] {
            if let Some((prefix, inner, suffix)) = strip_any_pair(line) {
                *line = format!("{}{}{}", prefix, inner, suffix);
            }
        }
        return Ok(OperatorResult {
            new_text: new_lines.join("\n"),
            cursor_line: sl,
            cursor_col: sc,
            yanked_text: None,
        });
    }

    if sl == el {
        let line = &mut new_lines[sl];
        let chars: Vec<char> = line.chars().collect();
        let end = if ctx.inclusive { ec + 1 } else { ec };
        let start = sc.min(chars.len());
        let end = end.min(chars.len());

        if start < end {
            let selected: String = chars[start..end].iter().collect();

            if let Some((prefix, inner, suffix)) = strip_any_pair(&selected) {
                let mut result: String = chars[..start].iter().collect();
                result.push_str(&prefix);
                result.push_str(&inner);
                result.push_str(&suffix);
                result.extend(&chars[end..]);
                *line = result;
            }
        }

        Ok(OperatorResult {
            new_text: new_lines.join("\n"),
            cursor_line: sl,
            cursor_col: sc,
            yanked_text: None,
        })
    } else {
        // Multi-line charwise: try to strip a surround from the whole selected
        // text and replace the affected start/end lines.
        let selected = ctx.selected_text();
        if let Some((prefix, inner, suffix)) = strip_any_pair(&selected) {
            // Rebuild the region by replacing the selection with prefix+inner+suffix.
            // This loses the original line boundaries, so we keep the start line
            // prefix and end line suffix.
            let start_line = &new_lines[sl];
            let start_chars: Vec<char> = start_line.chars().collect();
            let start = sc.min(start_chars.len());
            let start_prefix: String = start_chars[..start].iter().collect();

            let end_line = &new_lines[el];
            let end_chars: Vec<char> = end_line.chars().collect();
            let end = if ctx.inclusive { ec + 1 } else { ec };
            let end = end.min(end_chars.len());
            let end_suffix: String = end_chars[end..].iter().collect();

            let replacement = format!("{}{}{}", start_prefix, prefix, inner);
            let replacement = if suffix.is_empty() && end_suffix.is_empty() {
                replacement
            } else {
                format!("{}{}{}", replacement, suffix, end_suffix)
            };

            new_lines.drain(sl..=el);
            new_lines.insert(sl, replacement);
        }

        Ok(OperatorResult {
            new_text: new_lines.join("\n"),
            cursor_line: sl,
            cursor_col: sc,
            yanked_text: None,
        })
    }
}

/// Change the outermost `from` surround pair in the selected text to `to`.
pub fn op_change_surround(
    ctx: &OperatorContext<'_>,
    from: char,
    to: char,
) -> Result<OperatorResult, OperatorError> {
    let (from_open, from_close) = delimiter_pair(from)?;
    let (to_open, to_close) = delimiter_pair(to)?;
    let mut new_lines: Vec<String> = ctx.lines.to_vec();
    let (sl, sc, el, ec, has_lines) = ctx.clamped();

    if !has_lines {
        return Ok(OperatorResult {
            new_text: new_lines.join("\n"),
            cursor_line: sl,
            cursor_col: sc,
            yanked_text: None,
        });
    }

    let apply_change = |line: &mut String| {
        if let Some((prefix, inner, suffix)) = strip_pair(line, from_open, from_close) {
            *line = format!("{}{}{}{}{}", prefix, to_open, inner, to_close, suffix);
        }
    };

    if ctx.linewise {
        for line in &mut new_lines[sl..=el] {
            apply_change(line);
        }
        return Ok(OperatorResult {
            new_text: new_lines.join("\n"),
            cursor_line: sl,
            cursor_col: sc,
            yanked_text: None,
        });
    }

    if sl == el {
        let line = &mut new_lines[sl];
        let chars: Vec<char> = line.chars().collect();
        let end = if ctx.inclusive { ec + 1 } else { ec };
        let start = sc.min(chars.len());
        let end = end.min(chars.len());

        if start < end {
            let selected: String = chars[start..end].iter().collect();

            if let Some((prefix, inner, suffix)) = strip_pair(&selected, from_open, from_close) {
                let mut result: String = chars[..start].iter().collect();
                result.push_str(&prefix);
                result.push(to_open);
                result.push_str(&inner);
                result.push(to_close);
                result.push_str(&suffix);
                result.extend(&chars[end..]);
                *line = result;
            }
        }

        Ok(OperatorResult {
            new_text: new_lines.join("\n"),
            cursor_line: sl,
            cursor_col: sc,
            yanked_text: None,
        })
    } else {
        // Multi-line charwise: like delete, but replace the stripped pair with
        // the new pair.
        let selected = ctx.selected_text();
        if let Some((prefix, inner, suffix)) = strip_pair(&selected, from_open, from_close) {
            let start_line = &new_lines[sl];
            let start_chars: Vec<char> = start_line.chars().collect();
            let start = sc.min(start_chars.len());
            let start_prefix: String = start_chars[..start].iter().collect();

            let end_line = &new_lines[el];
            let end_chars: Vec<char> = end_line.chars().collect();
            let end = if ctx.inclusive { ec + 1 } else { ec };
            let end = end.min(end_chars.len());
            let end_suffix: String = end_chars[end..].iter().collect();

            let replacement = format!("{}{}{}{}", start_prefix, prefix, to_open, inner);
            let replacement = if suffix.is_empty() && end_suffix.is_empty() {
                replacement
            } else {
                format!("{}{}{}{}", replacement, to_close, suffix, end_suffix)
            };

            new_lines.drain(sl..=el);
            new_lines.insert(sl, replacement);
        }

        Ok(OperatorResult {
            new_text: new_lines.join("\n"),
            cursor_line: sl,
            cursor_col: sc,
            yanked_text: None,
        })
    }
}
