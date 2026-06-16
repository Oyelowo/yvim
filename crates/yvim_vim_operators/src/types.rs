//! yvim_vim_operators — Vim operator implementations.
//!
//! change, delete, yank, shift, indent, case swap, format, join, fold,
//! filter, and surround.

/// Result of applying an operator to a range.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct OperatorResult {
    pub new_text: String,
    pub cursor_line: usize,
    pub cursor_col: usize,
    pub yanked_text: Option<String>,
}

/// Errors that can occur while executing an operator.
#[derive(Clone, Debug, thiserror::Error, PartialEq, Eq)]
pub enum OperatorError {
    #[error("external command execution is not supported in this context")]
    ExternalCommandNotSupported,
    #[error("invalid surround delimiter: {0}")]
    InvalidSurroundDelimiter(String),
    #[error("no surrounding delimiter pair found")]
    NoSurroundingDelimiter,
    #[error("selection is empty")]
    EmptySelection,
    #[error("fold state management is not available")]
    FoldsNotSupported,
}

/// Operator execution context.
#[derive(Clone, Debug)]
pub struct OperatorContext<'a> {
    pub lines: &'a [String],
    pub start_line: usize,
    pub start_col: usize,
    pub end_line: usize,
    pub end_col: usize,
    pub inclusive: bool,
    pub linewise: bool,
}

impl<'a> OperatorContext<'a> {
    /// Clamp bounds so that all line indices are valid and `start_line <= end_line`.
    /// Returns `(start_line, start_col, end_line, end_col, has_lines)`.
    pub(crate) fn clamped(&self) -> (usize, usize, usize, usize, bool) {
        let len = self.lines.len();
        if len == 0 {
            return (0, 0, 0, 0, false);
        }
        let start_line = self.start_line.min(len.saturating_sub(1));
        let end_line = self.end_line.max(start_line).min(len.saturating_sub(1));
        (start_line, self.start_col, end_line, self.end_col, true)
    }

    pub(crate) fn selected_text(&self) -> String {
        let (sl, sc, el, ec, has_lines) = self.clamped();
        if !has_lines {
            return String::new();
        }
        if self.linewise {
            self.lines[sl..=el].join("\n") + "\n"
        } else if sl == el {
            let line = &self.lines[sl];
            let chars: Vec<char> = line.chars().collect();
            let end = if self.inclusive { ec + 1 } else { ec };
            let start = sc.min(chars.len());
            let end = end.min(chars.len());
            if start >= end {
                return String::new();
            }
            chars[start..end].iter().collect()
        } else {
            let mut result = String::new();
            for line_idx in sl..=el {
                let text = &self.lines[line_idx];
                let chars: Vec<char> = text.chars().collect();
                let start = if line_idx == sl {
                    sc.min(chars.len())
                } else {
                    0
                };
                let end = if line_idx == el {
                    if self.inclusive { ec + 1 } else { ec }
                } else {
                    chars.len()
                };
                result.push_str(
                    &chars[start..end.min(chars.len())]
                        .iter()
                        .collect::<String>(),
                );
                if line_idx < el {
                    result.push('\n');
                }
            }
            result
        }
    }
}
