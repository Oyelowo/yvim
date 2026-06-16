//! Markdown-like formatting for help content.

/// Render markdown-like content to plain text with wrapping.
///
/// Supports:
/// - `# Heading` → underlined heading
/// - `## Subheading` → bold subheading
/// - `` `code` `` → inline code markers
/// - `- item` → bullet list
/// - `> quote` → indented quote
/// - `**bold**` → bold text (using ANSI if requested)
/// - `*italic*` → italic text
///
/// Lines are wrapped to `width` columns.
pub fn render(input: &str, width: usize) -> String {
    let mut output = Vec::new();
    for line in input.lines() {
        let trimmed = line.trim();

        if trimmed.starts_with("# ") {
            let title = trimmed.trim_start_matches("# ").trim();
            output.push(String::new());
            output.push(title.to_string());
            output.push("=".repeat(title.len().min(width)));
        } else if trimmed.starts_with("## ") {
            let title = trimmed.trim_start_matches("## ").trim();
            output.push(String::new());
            output.push(title.to_string());
            output.push("-".repeat(title.len().min(width)));
        } else if trimmed.starts_with("- ") || trimmed.starts_with("* ") {
            let item = trimmed
                .trim_start_matches("- ")
                .trim_start_matches("* ")
                .trim();
            let wrapped = wrap_text(&format!("  • {}", process_inline(item)), width);
            output.push(wrapped);
        } else if trimmed.starts_with("> ") {
            let quote = trimmed.trim_start_matches("> ").trim();
            let wrapped = wrap_text(&format!("  │ {}", process_inline(quote)), width);
            output.push(wrapped);
        } else if trimmed.is_empty() {
            output.push(String::new());
        } else {
            let wrapped = wrap_text(&process_inline(trimmed), width);
            output.push(wrapped);
        }
    }

    output.join("\n")
}

/// Process inline formatting: `code`, **bold**, *italic*.
///
/// - `` `code` `` → `'code'`
/// - `**bold**` → `*bold*`
/// - `*italic*` → `_italic_`
fn process_inline(line: &str) -> String {
    let mut result = line.to_string();
    // Replace `code` with 'code'
    let code_re = regex::Regex::new(r"`([^`]+)`").unwrap();
    result = code_re.replace_all(&result, "'$1'").to_string();

    // Protect **bold** markers with placeholders while processing *italic*,
    // then restore them as *bold*.
    let bold_re = regex::Regex::new(r"\*\*([^*]+)\*\*").unwrap();
    let mut bold_placeholders: Vec<(String, String)> = Vec::new();
    let mut idx = 0usize;
    result = bold_re
        .replace_all(&result, |caps: &regex::Captures| {
            let placeholder = format!("\u{0000}BOLD{idx}\u{0000}");
            let replacement = format!("*{}*", &caps[1]);
            bold_placeholders.push((placeholder.clone(), replacement));
            idx += 1;
            placeholder
        })
        .to_string();

    // Replace *italic* with _italic_
    let italic_re = regex::Regex::new(r"\*([^*]+)\*").unwrap();
    result = italic_re
        .replace_all(&result, |caps: &regex::Captures| format!("_{}_", &caps[1]))
        .to_string();

    for (placeholder, replacement) in bold_placeholders {
        result = result.replace(&placeholder, &replacement);
    }

    result
}

/// Simple word-wrap to `width` columns, preserving an indentation prefix.
///
/// If `text` starts with spaces, those spaces are preserved on every
/// output line.
fn wrap_text(text: &str, width: usize) -> String {
    if width == 0 {
        return text.to_string();
    }

    // Extract leading whitespace to use as prefix.
    let prefix: String = text.chars().take_while(|c| c.is_whitespace()).collect();
    let content = text.trim_start();

    let mut lines = Vec::new();
    let mut current = String::new();
    let effective_width = width.saturating_sub(prefix.len());

    for word in content.split_whitespace() {
        if current.is_empty() {
            current.push_str(word);
        } else if current.len() + 1 + word.len() > effective_width {
            lines.push(format!("{}{}", prefix, current));
            current = word.to_string();
        } else {
            current.push(' ');
            current.push_str(word);
        }
    }

    if !current.is_empty() {
        lines.push(format!("{}{}", prefix, current));
    }

    lines.join("\n")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_render_heading() {
        let input = "# My Heading\nSome text.";
        let out = render(input, 80);
        assert!(out.contains("My Heading"));
        assert!(out.contains("======="));
        assert!(out.contains("Some text"));
    }

    #[test]
    fn test_render_subheading() {
        let input = "## Sub\nText.";
        let out = render(input, 80);
        assert!(out.contains("Sub"));
        assert!(out.contains("---"));
    }

    #[test]
    fn test_render_list() {
        let input = "- first\n- second";
        let out = render(input, 80);
        assert!(out.contains("  • first"));
        assert!(out.contains("  • second"));
    }

    #[test]
    fn test_render_quote() {
        let input = "> important note";
        let out = render(input, 80);
        assert!(out.contains("  │ important note"));
    }

    #[test]
    fn test_inline_code() {
        let input = "Use `:w` to save.";
        let out = render(input, 80);
        assert!(out.contains("Use ':w' to save"));
    }

    #[test]
    fn test_wrap_text() {
        let text = "one two three four five";
        let wrapped = wrap_text(text, 10);
        assert!(wrapped.contains("\n"));
        assert!(wrapped.lines().all(|l| l.len() <= 10));
    }

    #[test]
    fn test_render_empty() {
        assert_eq!(render("", 80), "");
    }

    #[test]
    fn test_inline_bold() {
        let input = "This is **bold** text.";
        let out = render(input, 80);
        assert!(out.contains("*bold*"));
    }

    #[test]
    fn test_inline_italic() {
        let input = "This is *italic* text.";
        let out = render(input, 80);
        assert!(out.contains("_italic_"));
    }

    #[test]
    fn test_process_inline_directly() {
        assert_eq!(process_inline("*italic*"), "_italic_");
        assert_eq!(process_inline("**bold**"), "*bold*");
        assert_eq!(process_inline("`code`"), "'code'");
        assert_eq!(process_inline("**b** and *i*"), "*b* and _i_");
    }

    #[test]
    fn test_wrap_long_word() {
        // A single word longer than the width is placed on its own line.
        let text = "supercalifragilisticexpialidocious";
        let wrapped = wrap_text(text, 10);
        assert!(wrapped.contains("supercalifragilisticexpialidocious"));
    }

    #[test]
    fn test_wrap_preserves_prefix() {
        let text = "  one two three";
        let wrapped = wrap_text(text, 10);
        for line in wrapped.lines() {
            assert!(line.starts_with("  "));
        }
    }
}
