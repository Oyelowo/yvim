//! Terminal emulator that wraps a [`ProcessHandle`](crate::process::ProcessHandle).

use std::path::{Path, PathBuf};

use yvim_process::ProcessError;

use crate::parser::{Direction, VtAction, VtParser, apply_sgr};
use crate::process::{ProcessHandle, PtyProcess};
use crate::screen::Screen;

/// Errors that can occur when operating a [`TerminalEmulator`].
#[derive(thiserror::Error, Debug)]
pub enum TerminalError {
    /// No process is attached to this terminal.
    #[error("no process attached")]
    NoProcess,

    /// The process does not have stdin available.
    #[error("stdin not available")]
    StdinNotAvailable,

    /// Failed to spawn the process.
    #[error("spawn failed: {0}")]
    Spawn(#[from] ProcessError),
}

/// A terminal emulator instance backed by a process handle.
pub struct TerminalEmulator {
    pub id: u64,
    pub title: String,
    pub shell: String,
    pub cwd: PathBuf,
    pub size: (usize, usize),
    pub process: Option<Box<dyn ProcessHandle>>,
    pub screen: Screen,
    parser: VtParser,
    alternate_screen: bool,
    pub bracketed_paste: bool,
    pub focus_events: bool,
    pub mouse_mode: bool,
    main_screen: Screen,
    alt_screen: Screen,
}

impl TerminalEmulator {
    /// Create a new terminal emulator without an attached process.
    #[must_use]
    pub fn new(
        id: u64,
        shell: impl Into<String>,
        cwd: impl Into<PathBuf>,
        width: usize,
        height: usize,
    ) -> Self {
        let shell = shell.into();
        let cwd = cwd.into();
        Self {
            id,
            title: "terminal".to_string(),
            shell,
            cwd,
            size: (width, height),
            process: None,
            screen: Screen::new(width, height),
            parser: VtParser::new(),
            alternate_screen: false,
            bracketed_paste: false,
            focus_events: false,
            mouse_mode: false,
            main_screen: Screen::new(width, height),
            alt_screen: Screen::new(width, height),
        }
    }

    /// Spawn the configured shell inside a PTY and attach it.
    ///
    /// # Errors
    ///
    /// Returns an error if the PTY or child fails to spawn.
    pub async fn spawn(&mut self) -> Result<(), TerminalError> {
        let shell = self.shell.clone();
        let cwd = self.cwd.clone();
        let (cols, rows) = (self.size.0 as u16, self.size.1 as u16);
        let pty = tokio::task::spawn_blocking(move || {
            PtyProcess::spawn(shell, Vec::new(), Some(cwd), cols, rows)
        })
        .await
        .map_err(|e| TerminalError::Spawn(yvim_process::ProcessError::Pty(e.to_string())))??;
        self.process = Some(Box::new(pty));
        Ok(())
    }

    /// Attach an existing process handle to this emulator.
    pub fn attach_process(&mut self, process: Box<dyn ProcessHandle>) {
        self.process = Some(process);
    }

    /// Attach a real [`yvim_process::Process`] to this emulator.
    pub fn attach_yvim_process(&mut self, process: yvim_process::Process) {
        self.process = Some(Box::new(process));
    }

    /// Whether a process is currently attached.
    #[must_use]
    pub fn has_process(&self) -> bool {
        self.process.is_some()
    }

    /// Send raw input bytes to the attached process.
    ///
    /// # Errors
    ///
    /// Returns an error if no process is attached or stdin is unavailable.
    pub fn send_input(&self, data: &[u8]) -> Result<(), TerminalError> {
        let process = self.process.as_ref().ok_or(TerminalError::NoProcess)?;
        process.write_stdin_bytes(data)
    }

    /// Process a chunk of output from the attached process.
    pub fn process_output(&mut self, data: &[u8]) {
        for byte in data {
            let action = self.parser.feed(*byte);
            self.apply_action(action);
        }
    }

    /// Resize the terminal screen and notify the attached PTY.
    pub fn resize(&mut self, width: usize, height: usize) {
        self.size = (width, height);
        self.main_screen.resize(width, height);
        self.alt_screen.resize(width, height);
        self.screen = if self.alternate_screen {
            self.alt_screen.clone()
        } else {
            self.main_screen.clone()
        };
        if let Some(process) = self.process.as_ref() {
            let _ = process.resize(width as u16, height as u16);
        }
    }

    /// Read all available output from the attached process and feed it to the
    /// VT parser.
    ///
    /// Returns `true` if any bytes were processed.
    pub fn read_and_process_output(&mut self) -> bool {
        if let Some(process) = self.process.as_mut() {
            let bytes = process.read_stdout_bytes();
            if !bytes.is_empty() {
                self.process_output(&bytes);
                return true;
            }
        }
        false
    }

    /// Clear the screen.
    pub fn clear(&mut self) {
        self.screen.clear();
    }

    /// Return visible lines, trimming trailing empty rows.
    #[must_use]
    pub fn visible_lines(&self) -> Vec<String> {
        self.screen.visible_lines()
    }

    /// Return all screen rows as strings.
    #[must_use]
    pub fn rows_as_strings(&self) -> Vec<String> {
        self.screen.rows_as_strings()
    }

    /// Read all currently available stdout from the attached process.
    #[must_use]
    pub fn read_stdout(&mut self) -> Vec<String> {
        self.process
            .as_mut()
            .map(|p| p.read_stdout())
            .unwrap_or_default()
    }

    /// Read all currently available stderr from the attached process.
    #[must_use]
    pub fn read_stderr(&mut self) -> Vec<String> {
        self.process
            .as_mut()
            .map(|p| p.read_stderr())
            .unwrap_or_default()
    }

    /// Return a reference to the active screen.
    #[must_use]
    pub fn screen(&self) -> &Screen {
        &self.screen
    }

    /// Return the current shell path.
    #[must_use]
    pub fn shell(&self) -> &str {
        &self.shell
    }

    /// Return the current working directory.
    #[must_use]
    pub fn cwd(&self) -> &Path {
        &self.cwd
    }

    fn apply_action(&mut self, action: VtAction) {
        match action {
            VtAction::Print(ch) => self.screen.put_char(ch),
            VtAction::CarriageReturn => self.screen.carriage_return(),
            VtAction::LineFeed => self.screen.line_feed(),
            VtAction::Backspace => self.screen.backspace(),
            VtAction::Tab => self.screen.tab(),
            VtAction::Bell => {}
            VtAction::ClearScreen => self.screen.clear(),
            VtAction::ClearLine => self.screen.clear_line(),
            VtAction::ClearLineFromCursor => self.screen.clear_line_from_cursor(),
            VtAction::ClearLineToCursor => self.screen.clear_line_to_cursor(),
            VtAction::EraseDisplay(2) => self.screen.clear(),
            VtAction::EraseDisplay(3) => {
                self.screen.clear();
                self.screen.clear_scrollback();
            }
            VtAction::EraseDisplay(kind) => self.screen.erase_display(kind),
            VtAction::CursorHome => self.screen.cursor_home(),
            VtAction::CursorPosition { row, col } => {
                // VT positions are 1-based; convert to 0-based.
                self.screen
                    .move_cursor(row.saturating_sub(1), col.saturating_sub(1));
            }
            VtAction::CursorMove { direction, count } => {
                let count = count as isize;
                let (drow, dcol) = match direction {
                    Direction::Up => (-count, 0),
                    Direction::Down => (count, 0),
                    Direction::Forward => (0, count),
                    Direction::Backward => (0, -count),
                };
                self.screen.move_cursor_relative(drow, dcol);
            }
            VtAction::SaveCursor => self.screen.save_cursor(),
            VtAction::RestoreCursor => self.screen.restore_cursor(),
            VtAction::InsertLines(n) => self.screen.insert_lines(n),
            VtAction::DeleteLines(n) => self.screen.delete_lines(n),
            VtAction::ReverseIndex => self.screen.reverse_index(),
            VtAction::SetScrollRegion { top, bottom } => {
                // VT scroll region is 1-based and inclusive.
                self.screen
                    .set_scroll_region(top.saturating_sub(1), bottom.saturating_sub(1));
            }
            VtAction::SetStyle(params) => {
                let mut style = self.screen.current_style();
                apply_sgr(&params, &mut style);
                self.screen.set_style(style);
            }
            VtAction::AlternateScreen(enable) => self.set_alternate_screen(enable),
            VtAction::BracketedPaste(enable) => self.bracketed_paste = enable,
            VtAction::ShowCursor(show) => self.screen.set_cursor_visible(show),
            VtAction::SetAutoWrap(enable) => self.screen.set_auto_wrap(enable),
            VtAction::SetTitle(title) => self.title = title,
            VtAction::Unknown(_) | VtAction::None => {}
        }
    }

    fn set_alternate_screen(&mut self, enable: bool) {
        if enable == self.alternate_screen {
            return;
        }
        if enable {
            self.main_screen = self.screen.clone();
            self.alt_screen.clear();
            self.screen = self.alt_screen.clone();
        } else {
            self.alt_screen = self.screen.clone();
            self.screen = self.main_screen.clone();
        }
        self.alternate_screen = enable;
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::process::MockProcess;
    use crate::screen::Rgb;

    #[test]
    fn test_emulator_basic_output() {
        let mut emu = TerminalEmulator::new(1, "bash", "/tmp", 80, 24);
        emu.process_output(b"hello\r\nworld\r\n");
        assert_eq!(emu.visible_lines(), vec!["hello", "world"]);
    }

    #[test]
    fn test_emulator_cursor_movement() {
        let mut emu = TerminalEmulator::new(1, "bash", "/tmp", 10, 5);
        emu.process_output(b"abc\x1b[Dd");
        assert_eq!(emu.rows_as_strings()[0], "abd       ");
    }

    #[test]
    fn test_emulator_clear_screen() {
        let mut emu = TerminalEmulator::new(1, "bash", "/tmp", 10, 5);
        emu.process_output(b"hello\x1b[2Jworld");
        assert_eq!(emu.rows_as_strings()[0], "world     ");
    }

    #[test]
    fn test_emulator_sgr_colors() {
        let mut emu = TerminalEmulator::new(1, "bash", "/tmp", 10, 5);
        emu.process_output(b"\x1b[31m\x1b[42mX");
        let cell = emu.screen().cell(0, 0).unwrap();
        assert_eq!(cell.style.fg, Rgb::ansi(1));
        assert_eq!(cell.style.bg, Rgb::ansi(2));
    }

    #[test]
    fn test_emulator_sgr_truecolor() {
        let mut emu = TerminalEmulator::new(1, "bash", "/tmp", 10, 5);
        emu.process_output(b"\x1b[38;2;10;20;30mA");
        let cell = emu.screen().cell(0, 0).unwrap();
        assert_eq!(cell.style.fg, Rgb::new(10, 20, 30));
    }

    #[test]
    fn test_emulator_alternate_screen() {
        let mut emu = TerminalEmulator::new(1, "bash", "/tmp", 10, 5);
        emu.process_output(b"main\x1b[?1049halt\x1b[?1049l");
        assert_eq!(emu.visible_lines(), vec!["main"]);
    }

    #[test]
    fn test_emulator_bracketed_paste_awareness() {
        let mut emu = TerminalEmulator::new(1, "bash", "/tmp", 10, 5);
        assert!(!emu.bracketed_paste);
        emu.process_output(b"\x1b[?2004h");
        assert!(emu.bracketed_paste);
        emu.process_output(b"\x1b[?2004l");
        assert!(!emu.bracketed_paste);
    }

    #[test]
    fn test_emulator_title() {
        let mut emu = TerminalEmulator::new(1, "bash", "/tmp", 10, 5);
        emu.process_output(b"\x1b]2;my title\x07");
        assert_eq!(emu.title, "my title");
    }

    #[test]
    fn test_send_input_without_process() {
        let emu = TerminalEmulator::new(1, "bash", "/tmp", 10, 5);
        assert!(matches!(
            emu.send_input(b"x"),
            Err(TerminalError::NoProcess)
        ));
    }

    #[test]
    fn test_send_input_with_mock_process() {
        let mut emu = TerminalEmulator::new(1, "bash", "/tmp", 10, 5);
        let mock = MockProcess::new();
        emu.attach_process(Box::new(mock.clone()));
        emu.send_input(b"hello mock").unwrap();
        assert_eq!(mock.written_input(), b"hello mock");
    }

    #[tokio::test]
    async fn test_spawn_and_send_input() {
        let mut emu = TerminalEmulator::new(1, "cat", "/tmp", 80, 24);
        emu.spawn().await.unwrap();
        assert!(emu.has_process());
        emu.send_input(b"hello cat\n").unwrap();

        // Give the process a moment to echo back.
        tokio::time::sleep(std::time::Duration::from_millis(100)).await;

        let stdout = emu.read_stdout();
        assert!(stdout.iter().any(|line| line.contains("hello cat")));
    }

    #[test]
    fn test_emulator_clear() {
        let mut emu = TerminalEmulator::new(1, "bash", "/tmp", 10, 5);
        emu.process_output(b"hello");
        emu.clear();
        assert!(emu.visible_lines().is_empty());
        assert_eq!(emu.screen().cursor_row(), 0);
        assert_eq!(emu.screen().cursor_col(), 0);
    }

    #[test]
    fn test_emulator_read_stdout_without_process() {
        let mut emu = TerminalEmulator::new(1, "bash", "/tmp", 10, 5);
        assert!(emu.read_stdout().is_empty());
        assert!(emu.read_stderr().is_empty());
    }

    #[test]
    fn test_emulator_alternate_screen_content_isolated() {
        let mut emu = TerminalEmulator::new(1, "bash", "/tmp", 10, 5);
        emu.process_output(b"main\x1b[?1049halt\x1b[?1049l");
        assert_eq!(emu.rows_as_strings()[0].trim_end(), "main");
    }

    #[test]
    fn test_emulator_resize_zero() {
        let mut emu = TerminalEmulator::new(1, "bash", "/tmp", 10, 5);
        emu.process_output(b"hello");
        emu.resize(0, 0);
        assert_eq!(emu.size, (0, 0));
        assert_eq!(emu.screen().width(), 0);
        assert_eq!(emu.screen().height(), 0);
    }

    #[test]
    fn test_emulator_shell_and_cwd_accessors() {
        let emu = TerminalEmulator::new(1, "/bin/zsh", "/home", 80, 24);
        assert_eq!(emu.shell(), "/bin/zsh");
        assert_eq!(emu.cwd(), std::path::Path::new("/home"));
    }

    struct StdinErrorProcess;

    impl ProcessHandle for StdinErrorProcess {
        fn write_stdin_bytes(&self, _data: &[u8]) -> Result<(), TerminalError> {
            Err(TerminalError::StdinNotAvailable)
        }

        fn read_stdout(&mut self) -> Vec<String> {
            Vec::new()
        }

        fn read_stderr(&mut self) -> Vec<String> {
            Vec::new()
        }
    }

    #[test]
    fn test_send_input_stdin_error() {
        let mut emu = TerminalEmulator::new(1, "bash", "/tmp", 10, 5);
        emu.attach_process(Box::new(StdinErrorProcess));
        assert!(matches!(
            emu.send_input(b"x"),
            Err(TerminalError::StdinNotAvailable)
        ));
    }

    #[test]
    fn prop_process_output_never_panics() {
        fn prop(bytes: Vec<u8>) -> bool {
            let mut emu = TerminalEmulator::new(1, "bash", "/tmp", 10, 5);
            emu.process_output(&bytes);
            emu.visible_lines().len() <= emu.size.1
        }
        quickcheck::quickcheck(prop as fn(Vec<u8>) -> bool);
    }

    #[test]
    fn prop_resize_preserves_active_screen_dimensions() {
        fn prop(w1: u8, h1: u8, w2: u8, h2: u8) -> bool {
            let mut emu =
                TerminalEmulator::new(1, "bash", "/tmp", w1.max(1) as usize, h1.max(1) as usize);
            emu.resize(w2.max(1) as usize, h2.max(1) as usize);
            emu.screen().width() == emu.size.0
                && emu.screen().height() == emu.size.1
                && emu.main_screen.width() == emu.size.0
                && emu.main_screen.height() == emu.size.1
                && emu.alt_screen.width() == emu.size.0
                && emu.alt_screen.height() == emu.size.1
        }
        quickcheck::quickcheck(prop as fn(u8, u8, u8, u8) -> bool);
    }
}
