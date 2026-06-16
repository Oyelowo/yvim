use crate::delete::*;
use crate::types::*;
pub fn op_change(ctx: &OperatorContext<'_>) -> OperatorResult {
    let yanked = ctx.selected_text();
    let mut result = op_delete(ctx);
    result.yanked_text = Some(yanked);
    result
}

pub fn op_yank(ctx: &OperatorContext<'_>) -> OperatorResult {
    let yanked = ctx.selected_text();
    let (sl, sc, _, _, _) = ctx.clamped();
    OperatorResult {
        new_text: ctx.lines.join("\n"),
        cursor_line: sl,
        cursor_col: sc,
        yanked_text: Some(yanked),
    }
}

pub fn op_shift_right(ctx: &OperatorContext<'_>, shiftwidth: usize) -> OperatorResult {
    let mut new_lines: Vec<String> = ctx.lines.to_vec();
    let (sl, sc, el, _, has_lines) = ctx.clamped();
    if has_lines {
        let indent = " ".repeat(shiftwidth);
        for line in &mut new_lines[sl..=el] {
            *line = format!("{}{}", indent, line);
        }
    }
    OperatorResult {
        new_text: new_lines.join("\n"),
        cursor_line: sl,
        cursor_col: sc + shiftwidth,
        yanked_text: None,
    }
}

pub fn op_shift_left(ctx: &OperatorContext<'_>, shiftwidth: usize) -> OperatorResult {
    let mut new_lines: Vec<String> = ctx.lines.to_vec();
    let (sl, sc, el, _, has_lines) = ctx.clamped();
    let mut cursor_removed = 0;
    if has_lines {
        for (idx, line) in new_lines[sl..=el].iter_mut().enumerate() {
            let remove = line
                .chars()
                .take(shiftwidth)
                .take_while(|c| c.is_whitespace())
                .count();
            *line = line[remove..].to_string();
            if idx == 0 {
                cursor_removed = remove;
            }
        }
    }
    let new_col = sc.saturating_sub(cursor_removed);
    OperatorResult {
        new_text: new_lines.join("\n"),
        cursor_line: sl,
        cursor_col: new_col,
        yanked_text: None,
    }
}

pub fn op_indent(ctx: &OperatorContext<'_>, tabstop: usize, expandtab: bool) -> OperatorResult {
    let mut new_lines: Vec<String> = ctx.lines.to_vec();
    let (sl, _, el, _, has_lines) = ctx.clamped();
    if has_lines {
        let base_level = detect_indent_level_base(ctx.lines, sl);
        for line in &mut new_lines[sl..=el] {
            let trimmed = line.trim_start();
            let level =
                if trimmed.starts_with('}') || trimmed.starts_with(']') || trimmed.starts_with(')')
                {
                    base_level.saturating_sub(1)
                } else {
                    base_level
                };
            let indent = if expandtab {
                " ".repeat(level * tabstop)
            } else {
                "\t".repeat(level)
            };
            *line = format!("{}{}", indent, trimmed);
        }
    }
    OperatorResult {
        new_text: new_lines.join("\n"),
        cursor_line: sl,
        cursor_col: 0,
        yanked_text: None,
    }
}

/// Compute the base indent level from lines *before* `current`.
/// This is extracted so it can be called once rather than O(n) times.
fn detect_indent_level_base(all_lines: &[String], current: usize) -> usize {
    let mut level: usize = 0;
    for l in all_lines[..current.min(all_lines.len())].iter() {
        let trimmed = l.trim();
        if trimmed.ends_with('{') || trimmed.ends_with('[') || trimmed.ends_with('(') {
            level += 1;
        }
        if trimmed.starts_with('}') || trimmed.starts_with(']') || trimmed.starts_with(')') {
            level = level.saturating_sub(1);
        }
    }
    level
}

pub fn op_upper_case(ctx: &OperatorContext<'_>) -> OperatorResult {
    let mut new_lines: Vec<String> = ctx.lines.to_vec();
    let (sl, sc, el, ec, has_lines) = ctx.clamped();
    if !has_lines {
        return OperatorResult {
            new_text: new_lines.join("\n"),
            cursor_line: sl,
            cursor_col: sc,
            yanked_text: None,
        };
    }
    if ctx.linewise {
        for line in &mut new_lines[sl..=el] {
            *line = line.to_uppercase();
        }
    } else {
        let line = &mut new_lines[sl];
        let chars: Vec<char> = line.chars().collect();
        let end = if ctx.inclusive { ec + 1 } else { ec };
        let start = sc.min(chars.len());
        let end = end.min(chars.len());
        if start < end {
            let upper: String = chars[start..end].iter().collect::<String>().to_uppercase();
            let mut result: String = chars[..start].iter().collect();
            result.push_str(&upper);
            result.extend(&chars[end..]);
            *line = result;
        }
    }
    OperatorResult {
        new_text: new_lines.join("\n"),
        cursor_line: sl,
        cursor_col: sc,
        yanked_text: None,
    }
}

pub fn op_lower_case(ctx: &OperatorContext<'_>) -> OperatorResult {
    let mut new_lines: Vec<String> = ctx.lines.to_vec();
    let (sl, sc, el, ec, has_lines) = ctx.clamped();
    if !has_lines {
        return OperatorResult {
            new_text: new_lines.join("\n"),
            cursor_line: sl,
            cursor_col: sc,
            yanked_text: None,
        };
    }
    if ctx.linewise {
        for line in &mut new_lines[sl..=el] {
            *line = line.to_lowercase();
        }
    } else {
        let line = &mut new_lines[sl];
        let chars: Vec<char> = line.chars().collect();
        let end = if ctx.inclusive { ec + 1 } else { ec };
        let start = sc.min(chars.len());
        let end = end.min(chars.len());
        if start < end {
            let lower: String = chars[start..end].iter().collect::<String>().to_lowercase();
            let mut result: String = chars[..start].iter().collect();
            result.push_str(&lower);
            result.extend(&chars[end..]);
            *line = result;
        }
    }
    OperatorResult {
        new_text: new_lines.join("\n"),
        cursor_line: sl,
        cursor_col: sc,
        yanked_text: None,
    }
}

pub fn op_swap_case(ctx: &OperatorContext<'_>) -> OperatorResult {
    let swap = |c: char| {
        if c.is_uppercase() {
            c.to_lowercase().next().unwrap()
        } else {
            c.to_uppercase().next().unwrap()
        }
    };
    let mut new_lines: Vec<String> = ctx.lines.to_vec();
    let (sl, sc, el, ec, has_lines) = ctx.clamped();
    if !has_lines {
        return OperatorResult {
            new_text: new_lines.join("\n"),
            cursor_line: sl,
            cursor_col: sc,
            yanked_text: None,
        };
    }
    if ctx.linewise {
        for line in &mut new_lines[sl..=el] {
            *line = line.chars().map(swap).collect();
        }
    } else {
        let line = &mut new_lines[sl];
        let chars: Vec<char> = line.chars().collect();
        let end = if ctx.inclusive { ec + 1 } else { ec };
        let start = sc.min(chars.len());
        let end = end.min(chars.len());
        if start < end {
            let swapped: String = chars[start..end].iter().map(|&c| swap(c)).collect();
            let mut result: String = chars[..start].iter().collect();
            result.push_str(&swapped);
            result.extend(&chars[end..]);
            *line = result;
        }
    }
    OperatorResult {
        new_text: new_lines.join("\n"),
        cursor_line: sl,
        cursor_col: sc,
        yanked_text: None,
    }
}

pub fn op_join(ctx: &OperatorContext<'_>, add_space: bool) -> OperatorResult {
    let mut new_lines: Vec<String> = ctx.lines.to_vec();
    let (sl, sc, el, _, has_lines) = ctx.clamped();
    if !has_lines || sl >= el {
        return OperatorResult {
            new_text: new_lines.join("\n"),
            cursor_line: sl,
            cursor_col: sc,
            yanked_text: None,
        };
    }
    let joined = new_lines[sl..=el].join(if add_space { " " } else { "" });
    let joined = joined.trim_end().to_string();
    new_lines.drain(sl..=el);
    new_lines.insert(sl, joined);
    let col = new_lines[sl].chars().count();
    OperatorResult {
        new_text: new_lines.join("\n"),
        cursor_line: sl,
        cursor_col: col,
        yanked_text: None,
    }
}

pub fn op_format(ctx: &OperatorContext<'_>, textwidth: usize) -> OperatorResult {
    let mut new_lines: Vec<String> = ctx.lines.to_vec();
    let (sl, _, el, _, has_lines) = ctx.clamped();
    if !has_lines {
        return OperatorResult {
            new_text: new_lines.join("\n"),
            cursor_line: sl,
            cursor_col: 0,
            yanked_text: None,
        };
    }
    let mut paragraphs: Vec<Vec<String>> = Vec::new();
    let mut current = Vec::new();

    for line in &new_lines[sl..=el] {
        if line.trim().is_empty() {
            if !current.is_empty() {
                paragraphs.push(std::mem::take(&mut current));
            }
            current.push(line.clone());
            paragraphs.push(std::mem::take(&mut current));
        } else {
            current.push(line.clone());
        }
    }
    if !current.is_empty() {
        paragraphs.push(current);
    }

    let mut formatted = Vec::new();
    for para in paragraphs {
        if para.is_empty() {
            continue;
        }
        if para.iter().all(|l| l.trim().is_empty()) {
            formatted.extend(para);
            continue;
        }
        let text = para.join(" ");
        let words: Vec<&str> = text.split_whitespace().collect();
        let mut line = String::new();
        for word in words {
            let word_len = word.chars().count();
            let line_len = line.chars().count();
            let extra = if line.is_empty() { 0 } else { 1 };
            if line_len + word_len + extra > textwidth && !line.is_empty() {
                formatted.push(line.trim_end().to_string());
                line = word.to_string();
            } else {
                if !line.is_empty() {
                    line.push(' ');
                }
                line.push_str(word);
            }
        }
        if !line.is_empty() {
            formatted.push(line.trim_end().to_string());
        }
    }

    new_lines.splice(sl..=el, formatted);
    OperatorResult {
        new_text: new_lines.join("\n"),
        cursor_line: sl,
        cursor_col: 0,
        yanked_text: None,
    }
}
