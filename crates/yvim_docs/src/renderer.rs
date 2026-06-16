//! Terminal help renderer.
//!
//! [`HelpRenderer`] formats a [`HelpTopic`] into a list of terminal lines,
//! applying simple ANSI highlighting for headings, code blocks, bullet lists
//! and inline code.

use crate::HelpTopic;

/// Renders help topics as terminal lines with optional ANSI highlighting.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct HelpRenderer {
    /// Maximum width of output lines.
    width: usize,
    /// Whether to emit ANSI escape sequences.
    use_ansi: bool,
}

impl HelpRenderer {
    /// Create a new renderer for the given terminal width.
    pub fn new(width: usize) -> Self {
        Self {
            width,
            use_ansi: true,
        }
    }

    /// Disable ANSI highlighting.
    pub fn no_ansi(mut self) -> Self {
        self.use_ansi = false;
        self
    }

    /// Enable or disable ANSI highlighting.
    pub fn with_ansi(mut self, enabled: bool) -> Self {
        self.use_ansi = enabled;
        self
    }

    /// Render a topic into terminal lines.
    ///
    /// The output includes the topic title, a separator, and the formatted
    /// content with headings, code blocks, bullet lists, block quotes and
    /// wrapped paragraphs.
    pub fn render(&self, topic: &HelpTopic) -> Vec<String> {
        let mut lines = Vec::new();

        // Title block.
        let title = &topic.title;
        let title_line = if self.use_ansi {
            format!("\x1b[1m{}\x1b[0m", title)
        } else {
            title.clone()
        };
        lines.push(title_line);
        lines.push("─".repeat(self.width.min(title.len())));
        lines.push(String::new());

        // Body.
        lines.extend(self.render_content(&topic.content));

        // See also.
        if !topic.see_also.is_empty() {
            lines.push(String::new());
            let see_also = topic.see_also.join(", ");
            let text = format!("See also: {}", see_also);
            lines.extend(self.wrap_line(&text, ""));
        }

        // Tags.
        if !topic.tags.is_empty() {
            let tags = topic
                .tags
                .iter()
                .map(|t| format!("#{}", t))
                .collect::<Vec<_>>()
                .join(" ");
            let text = format!("Tags: {}", tags);
            lines.extend(self.wrap_line(&text, ""));
        }

        lines
    }

    /// Render markdown-like content into terminal lines.
    fn render_content(&self, content: &str) -> Vec<String> {
        let mut lines = Vec::new();
        let mut in_code_block = false;
        let mut code_buffer = Vec::new();

        for raw_line in content.lines() {
            let trimmed = raw_line.trim();

            if trimmed.starts_with("```") {
                if in_code_block {
                    lines.extend(self.render_code_block(&code_buffer));
                    code_buffer.clear();
                }
                in_code_block = !in_code_block;
                continue;
            }

            if in_code_block {
                code_buffer.push(raw_line);
                continue;
            }

            if trimmed.starts_with("# ") {
                let heading = trimmed.trim_start_matches("# ").trim();
                lines.push(String::new());
                lines.push(self.highlight_heading(heading));
                lines.push("=".repeat(self.width.min(heading.len())));
            } else if trimmed.starts_with("## ") {
                let heading = trimmed.trim_start_matches("## ").trim();
                lines.push(String::new());
                lines.push(self.highlight_subheading(heading));
                lines.push("-".repeat(self.width.min(heading.len())));
            } else if trimmed.starts_with("- ") || trimmed.starts_with("* ") {
                let item = trimmed
                    .trim_start_matches("- ")
                    .trim_start_matches("* ")
                    .trim();
                let rendered = self.process_inline(item);
                lines.extend(self.wrap_line(&format!("• {}", rendered), "  "));
            } else if trimmed.starts_with("> ") {
                let quote = trimmed.trim_start_matches("> ").trim();
                let rendered = self.process_inline(quote);
                lines.extend(self.wrap_line(&format!("│ {}", rendered), "  "));
            } else if trimmed.is_empty() {
                lines.push(String::new());
            } else {
                let rendered = self.process_inline(trimmed);
                lines.extend(self.wrap_line(&rendered, ""));
            }
        }

        // Handle unclosed code block gracefully.
        if !code_buffer.is_empty() {
            lines.extend(self.render_code_block(&code_buffer));
        }

        lines
    }

    /// Render a fenced code block as indented, dimmed lines.
    fn render_code_block(&self, block: &[&str]) -> Vec<String> {
        let mut lines = Vec::new();
        lines.push(String::new());
        for line in block {
            let trimmed = line.trim_end();
            let rendered = if self.use_ansi {
                format!("  \x1b[2m{}\x1b[0m", trimmed)
            } else {
                format!("  {}", trimmed)
            };
            lines.push(rendered);
        }
        lines.push(String::new());
        lines
    }

    /// Highlight a top-level heading.
    fn highlight_heading(&self, text: &str) -> String {
        if self.use_ansi {
            format!("\x1b[1;4m{}\x1b[0m", text)
        } else {
            text.to_string()
        }
    }

    /// Highlight a subheading.
    fn highlight_subheading(&self, text: &str) -> String {
        if self.use_ansi {
            format!("\x1b[1m{}\x1b[0m", text)
        } else {
            text.to_string()
        }
    }

    /// Apply inline highlighting to `code`, **bold** and *italic*.
    fn process_inline(&self, line: &str) -> String {
        let mut result = line.to_string();

        // Code spans.
        let code_re = regex::Regex::new(r"`([^`]+)`").unwrap();
        result = code_re
            .replace_all(&result, |caps: &regex::Captures| {
                if self.use_ansi {
                    format!("\x1b[36m'{}'\x1b[0m", &caps[1])
                } else {
                    format!("'{}'", &caps[1])
                }
            })
            .to_string();

        // Bold.
        let bold_re = regex::Regex::new(r"\*\*([^*]+)\*\*").unwrap();
        let mut bold_placeholders: Vec<(String, String)> = Vec::new();
        let mut idx = 0usize;
        result = bold_re
            .replace_all(&result, |caps: &regex::Captures| {
                let placeholder = format!("\u{0000}BOLD{idx}\u{0000}");
                let replacement = if self.use_ansi {
                    format!("\x1b[1m{}\x1b[0m", &caps[1])
                } else {
                    caps[1].to_string()
                };
                bold_placeholders.push((placeholder.clone(), replacement));
                idx += 1;
                placeholder
            })
            .to_string();

        // Italic.
        let italic_re = regex::Regex::new(r"\*([^*]+)\*").unwrap();
        result = italic_re
            .replace_all(&result, |caps: &regex::Captures| {
                if self.use_ansi {
                    format!("\x1b[3m{}\x1b[0m", &caps[1])
                } else {
                    format!("_{}_", &caps[1])
                }
            })
            .to_string();

        for (placeholder, replacement) in bold_placeholders {
            result = result.replace(&placeholder, &replacement);
        }

        result
    }

    /// Wrap a line of text to the configured width while preserving a prefix.
    fn wrap_line(&self, text: &str, prefix: &str) -> Vec<String> {
        wrap_text(text, self.width, prefix)
    }
}

/// Word-wrap `text` to `width` while preserving `prefix` on continuation lines.
fn wrap_text(text: &str, width: usize, prefix: &str) -> Vec<String> {
    if width == 0 {
        return vec![text.to_string()];
    }

    let effective_width = width.saturating_sub(prefix.len()).max(1);
    let mut lines = Vec::new();
    let mut current = String::new();

    for word in text.split_whitespace() {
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

    lines
}

#[cfg(test)]
mod tests {
    use super::*;

    fn topic() -> HelpTopic {
        HelpTopic::new("motion_w", "Word motion", "Move forward by word.")
            .with_tag("motion")
            .with_see_also("motion_b")
    }

    #[test]
    fn render_includes_title() {
        let renderer = HelpRenderer::new(80);
        let lines = renderer.render(&topic());
        assert!(lines.iter().any(|l| l.contains("Word motion")));
    }

    #[test]
    fn render_includes_content() {
        let renderer = HelpRenderer::new(80);
        let lines = renderer.render(&topic());
        assert!(lines.iter().any(|l| l.contains("Move forward by word")));
    }

    #[test]
    fn render_includes_tags_and_see_also() {
        let renderer = HelpRenderer::new(80);
        let lines = renderer.render(&topic());
        assert!(lines.iter().any(|l| l.contains("#motion")));
        assert!(lines.iter().any(|l| l.contains("See also")));
        assert!(lines.iter().any(|l| l.contains("motion_b")));
    }

    #[test]
    fn render_heading() {
        let topic = HelpTopic::new("t", "T", "# Heading\nBody text.");
        let lines = HelpRenderer::new(80).no_ansi().render(&topic);
        assert!(lines.iter().any(|l| l == "Heading"));
        assert!(lines.iter().any(|l| l.starts_with("===")));
        assert!(lines.iter().any(|l| l == "Body text."));
    }

    #[test]
    fn render_code_block() {
        let topic = HelpTopic::new("t", "T", "```\n:w[rite]\n:w path\n```");
        let lines = HelpRenderer::new(80).no_ansi().render(&topic);
        assert!(lines.iter().any(|l| l.contains(":w[rite]")));
        assert!(lines.iter().any(|l| l.starts_with("  ")));
    }

    #[test]
    fn render_bullet_list() {
        let topic = HelpTopic::new("t", "T", "- first\n- second");
        let lines = HelpRenderer::new(80).no_ansi().render(&topic);
        assert!(lines.iter().any(|l| l.contains("• first")));
        assert!(lines.iter().any(|l| l.contains("• second")));
    }

    #[test]
    fn render_inline_code_no_ansi() {
        let topic = HelpTopic::new("t", "T", "Use `:w` to save.");
        let lines = HelpRenderer::new(80).no_ansi().render(&topic);
        assert!(lines.iter().any(|l| l.contains("Use ':w' to save")));
    }

    #[test]
    fn render_wraps_paragraphs() {
        let topic = HelpTopic::new("t", "T", "one two three four five six seven");
        let lines = HelpRenderer::new(12).no_ansi().render(&topic);
        assert!(lines.len() > 2);
        for line in &lines {
            assert!(line.len() <= 12);
        }
    }

    #[test]
    fn render_ansi_enabled() {
        let topic = HelpTopic::new("t", "T", "Use `:w` to save.");
        let lines = HelpRenderer::new(80).render(&topic);
        assert!(lines.iter().any(|l| l.contains("\x1b[")));
    }
}
