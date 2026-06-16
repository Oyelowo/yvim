//! yvim_ui_terminal — Terminal emulation and management.

pub mod emulator;
pub mod input;
pub mod manager;
pub mod parser;
pub mod process;
pub mod screen;

pub use emulator::{TerminalEmulator, TerminalError};
pub use manager::TerminalManager;
pub use parser::{Direction, VtAction, VtParser};
pub use process::{MockProcess, ProcessHandle, PtyProcess};
pub use screen::{Cell, CellStyle, Rgb, Screen};

/// Terminal mode for a window.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TermMode {
    Normal,
    Insert,
    Visual,
}

/// A simple terminal instance backed by scrollback lines.
///
/// Kept for backward compatibility; new code should prefer [`TerminalEmulator`].
pub struct Terminal {
    pub id: u64,
    pub title: String,
    pub shell: String,
    pub cwd: std::path::PathBuf,
    pub mode: TermMode,
    pub scrollback: Vec<String>,
    pub scrollback_limit: usize,
    pub cursor_line: usize,
    pub cursor_col: usize,
    pub size: (usize, usize),
    pub alternate_screen: bool,
    pub bracketed_paste: bool,
    pub focus_events: bool,
    pub mouse_mode: bool,
}

impl Terminal {
    pub fn new(
        id: u64,
        shell: impl Into<String>,
        cwd: impl Into<std::path::PathBuf>,
        width: usize,
        height: usize,
    ) -> Self {
        Self {
            id,
            title: "terminal".to_string(),
            shell: shell.into(),
            cwd: cwd.into(),
            mode: TermMode::Insert,
            scrollback: Vec::new(),
            scrollback_limit: 10000,
            cursor_line: 0,
            cursor_col: 0,
            size: (width, height),
            alternate_screen: false,
            bracketed_paste: false,
            focus_events: false,
            mouse_mode: false,
        }
    }

    pub fn push_output(&mut self, data: &[u8]) {
        let text = String::from_utf8_lossy(data);
        for line in text.lines() {
            self.scrollback.push(line.to_string());
        }
        if self.scrollback.len() > self.scrollback_limit {
            let excess = self.scrollback.len() - self.scrollback_limit;
            self.scrollback.drain(0..excess);
        }
        self.cursor_line = self.scrollback.len().saturating_sub(1);
    }

    pub fn visible_lines(&self) -> Vec<&str> {
        let height = self.size.1;
        let end = (self.cursor_line + 1).min(self.scrollback.len());
        let start = end.saturating_sub(height);
        self.scrollback[start..end]
            .iter()
            .map(|s| s.as_str())
            .collect()
    }

    pub fn scroll_up(&mut self, lines: usize) {
        self.cursor_line = self.cursor_line.saturating_sub(lines);
    }

    pub fn scroll_down(&mut self, lines: usize) {
        self.cursor_line = (self.cursor_line + lines).min(self.scrollback.len().saturating_sub(1));
    }

    pub fn scroll_to_bottom(&mut self) {
        self.cursor_line = self.scrollback.len().saturating_sub(1);
    }

    pub fn clear(&mut self) {
        self.scrollback.clear();
        self.cursor_line = 0;
        self.cursor_col = 0;
    }

    pub fn resize(&mut self, width: usize, height: usize) {
        self.size = (width, height);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_terminal_output() {
        let mut t = Terminal::new(1, "bash", "/tmp", 80, 24);
        t.push_output(b"hello\nworld\n");
        assert_eq!(t.scrollback.len(), 2);
        assert_eq!(t.visible_lines(), vec!["hello", "world"]);
    }

    #[test]
    fn test_terminal_scroll() {
        let mut t = Terminal::new(1, "bash", "/tmp", 80, 1);
        t.push_output(b"line1\nline2\nline3\n");
        assert_eq!(t.visible_lines(), vec!["line3"]);
        t.scroll_up(1);
        assert_eq!(t.visible_lines(), vec!["line2"]);
    }

    #[test]
    fn test_terminal_push_output_no_trailing_newline() {
        let mut t = Terminal::new(1, "bash", "/tmp", 80, 24);
        t.push_output(b"hello");
        assert_eq!(t.scrollback.len(), 1);
        assert_eq!(t.visible_lines(), vec!["hello"]);
    }

    #[test]
    fn test_terminal_push_output_empty() {
        let mut t = Terminal::new(1, "bash", "/tmp", 80, 24);
        t.push_output(b"");
        assert!(t.scrollback.is_empty());
    }

    #[test]
    fn test_terminal_scrollback_limit() {
        let mut t = Terminal::new(1, "bash", "/tmp", 80, 24);
        t.scrollback_limit = 5;
        for i in 0..10 {
            t.push_output(format!("line{}\n", i).as_bytes());
        }
        assert_eq!(t.scrollback.len(), 5);
        assert_eq!(t.scrollback.first().unwrap(), "line5");
        assert_eq!(t.scrollback.last().unwrap(), "line9");
    }

    #[test]
    fn test_terminal_scroll_down_past_bottom() {
        let mut t = Terminal::new(1, "bash", "/tmp", 80, 24);
        t.push_output(b"a\nb\nc\n");
        t.scroll_to_bottom();
        t.scroll_down(100);
        assert_eq!(t.cursor_line, t.scrollback.len() - 1);
    }

    #[test]
    fn test_terminal_scroll_up_at_top() {
        let mut t = Terminal::new(1, "bash", "/tmp", 80, 24);
        t.push_output(b"line1\nline2\n");
        t.scroll_to_bottom();
        t.scroll_up(100);
        assert_eq!(t.cursor_line, 0);
    }

    #[test]
    fn test_terminal_resize_updates_size() {
        let mut t = Terminal::new(1, "bash", "/tmp", 80, 24);
        t.resize(100, 50);
        assert_eq!(t.size, (100, 50));
    }

    #[test]
    fn test_terminal_clear() {
        let mut t = Terminal::new(1, "bash", "/tmp", 80, 24);
        t.push_output(b"hello\n");
        t.clear();
        assert!(t.scrollback.is_empty());
        assert_eq!(t.cursor_line, 0);
        assert_eq!(t.cursor_col, 0);
    }

    #[test]
    fn test_terminal_visible_lines_height_bound() {
        let mut t = Terminal::new(1, "bash", "/tmp", 10, 2);
        t.push_output(b"a\nb\nc\n");
        assert_eq!(t.visible_lines().len(), 2);
    }
}
