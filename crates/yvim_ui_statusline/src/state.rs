//! Statusline state.

use crate::StatuslineMode;

/// Statusline configuration and state.
pub struct Statusline {
    pub mode: StatuslineMode,
    pub git_branch: Option<String>,
    pub git_diff_added: usize,
    pub git_diff_modified: usize,
    pub git_diff_removed: usize,
    pub diagnostics_errors: usize,
    pub diagnostics_warnings: usize,
    pub diagnostics_info: usize,
    pub diagnostics_hints: usize,
    pub file_path: String,
    pub file_type: Option<String>,
    pub encoding: String,
    pub file_format: String,
    pub line: usize,
    pub col: usize,
    pub total_lines: usize,
    pub percent: usize,
    pub modified: bool,
    pub readonly: bool,
    pub lsp_status: Option<String>,
    pub macro_recording: Option<char>,
    pub search_count: Option<(usize, usize)>,
    pub show_mode: bool,
    pub show_git: bool,
    pub show_diagnostics: bool,
    pub show_position: bool,
    pub global_statusline: bool,
}

impl Default for Statusline {
    fn default() -> Self {
        Self::new()
    }
}

impl Statusline {
    /// Create a new statusline with sensible defaults.
    pub fn new() -> Self {
        Self {
            mode: StatuslineMode::Normal,
            git_branch: None,
            git_diff_added: 0,
            git_diff_modified: 0,
            git_diff_removed: 0,
            diagnostics_errors: 0,
            diagnostics_warnings: 0,
            diagnostics_info: 0,
            diagnostics_hints: 0,
            file_path: String::new(),
            file_type: None,
            encoding: "utf-8".to_string(),
            file_format: "unix".to_string(),
            line: 1,
            col: 1,
            total_lines: 1,
            percent: 0,
            modified: false,
            readonly: false,
            lsp_status: None,
            macro_recording: None,
            search_count: None,
            show_mode: true,
            show_git: true,
            show_diagnostics: true,
            show_position: true,
            global_statusline: false,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn statusline_default_values() {
        let sl = Statusline::new();
        assert_eq!(sl.mode, StatuslineMode::Normal);
        assert_eq!(sl.git_branch, None);
        assert_eq!(sl.git_diff_added, 0);
        assert_eq!(sl.git_diff_modified, 0);
        assert_eq!(sl.git_diff_removed, 0);
        assert_eq!(sl.diagnostics_errors, 0);
        assert_eq!(sl.diagnostics_warnings, 0);
        assert_eq!(sl.diagnostics_info, 0);
        assert_eq!(sl.diagnostics_hints, 0);
        assert_eq!(sl.file_path, "");
        assert_eq!(sl.file_type, None);
        assert_eq!(sl.encoding, "utf-8");
        assert_eq!(sl.file_format, "unix");
        assert_eq!(sl.line, 1);
        assert_eq!(sl.col, 1);
        assert_eq!(sl.total_lines, 1);
        assert_eq!(sl.percent, 0);
        assert!(!sl.modified);
        assert!(!sl.readonly);
        assert_eq!(sl.lsp_status, None);
        assert_eq!(sl.macro_recording, None);
        assert_eq!(sl.search_count, None);
        assert!(sl.show_mode);
        assert!(sl.show_git);
        assert!(sl.show_diagnostics);
        assert!(sl.show_position);
        assert!(!sl.global_statusline);
    }

    #[test]
    fn statusline_default_uses_new() {
        let sl: Statusline = Default::default();
        assert_eq!(sl.mode, StatuslineMode::Normal);
        assert_eq!(sl.encoding, "utf-8");
    }
}
