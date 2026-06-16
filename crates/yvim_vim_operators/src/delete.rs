use crate::types::*;
pub fn op_delete(ctx: &OperatorContext<'_>) -> OperatorResult {
    let yanked = ctx.selected_text();
    let mut new_lines: Vec<String> = ctx.lines.to_vec();
    let (sl, sc, el, ec, has_lines) = ctx.clamped();

    if !has_lines {
        return OperatorResult {
            new_text: String::new(),
            cursor_line: 0,
            cursor_col: 0,
            yanked_text: Some(yanked),
        };
    }

    if ctx.linewise {
        new_lines.drain(sl..=el);
        let cursor_line = sl.min(new_lines.len().saturating_sub(1));
        let cursor_col = new_lines
            .get(cursor_line)
            .map(|l| l.chars().position(|c| !c.is_whitespace()).unwrap_or(0))
            .unwrap_or(0);
        OperatorResult {
            new_text: new_lines.join("\n"),
            cursor_line,
            cursor_col,
            yanked_text: Some(yanked),
        }
    } else if sl == el {
        let line = &mut new_lines[sl];
        let chars: Vec<char> = line.chars().collect();
        let end = if ctx.inclusive { ec + 1 } else { ec };
        let start = sc.min(chars.len());
        let end = end.min(chars.len());
        if start < end {
            let mut new_chars: Vec<char> = chars[..start].to_vec();
            new_chars.extend(&chars[end..]);
            *line = new_chars.into_iter().collect();
        }
        OperatorResult {
            new_text: new_lines.join("\n"),
            cursor_line: sl,
            cursor_col: sc,
            yanked_text: Some(yanked),
        }
    } else {
        let mut result = String::new();
        for (i, line) in new_lines.iter().enumerate() {
            if i < sl || i > el {
                if !result.is_empty() {
                    result.push('\n');
                }
                result.push_str(line);
            } else if i == sl {
                let chars: Vec<char> = line.chars().collect();
                if !result.is_empty() {
                    result.push('\n');
                }
                result.push_str(&chars[..sc.min(chars.len())].iter().collect::<String>());
            } else if i == el {
                let chars: Vec<char> = line.chars().collect();
                let end = if ctx.inclusive { ec + 1 } else { ec };
                result.push_str(&chars[end.min(chars.len())..].iter().collect::<String>());
            }
        }
        OperatorResult {
            new_text: result,
            cursor_line: sl,
            cursor_col: sc,
            yanked_text: Some(yanked),
        }
    }
}
