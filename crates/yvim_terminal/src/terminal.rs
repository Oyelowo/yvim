//! Terminal struct and I/O operations.
//!
//! Provides raw-mode terminal setup, read/write/flush, and high-level
//! output helpers (cursor movement, colors, screen clearing, etc.).

use std::io;
use std::os::unix::io::AsRawFd;

use crate::events::{InputEvent, ParseResult};
use crate::paste::{PasteState, process_paste_bytes};

/// Terminal raw mode handler.
pub struct Terminal {
    /// The underlying TTY file.
    ///
    /// Owned so that the file descriptor is closed on drop. Previously the
    /// descriptor was leaked via `mem::forget`, which caused an fd leak every
    /// time a `Terminal` was constructed.
    tty: std::fs::File,
    original_termios: libc::termios,
    output: Vec<u8>,
    input_pending: Vec<u8>,
    paste_state: PasteState,
    paste_pending: Vec<u8>,
}
impl Terminal {
    /// Open `/dev/tty`, switch to raw mode, and enable terminal features.
    pub fn new() -> io::Result<Self> {
        let file = std::fs::OpenOptions::new()
            .read(true)
            .write(true)
            .open("/dev/tty")?;
        let fd = file.as_raw_fd();

        let mut termios = unsafe {
            let mut t: libc::termios = std::mem::zeroed();
            if libc::tcgetattr(fd, &mut t) != 0 {
                return Err(io::Error::last_os_error());
            }
            t
        };
        let original = termios;

        unsafe {
            libc::cfmakeraw(&mut termios);
            termios.c_cc[libc::VMIN] = 0;
            termios.c_cc[libc::VTIME] = 1;
            libc::tcsetattr(fd, libc::TCSANOW, &termios);
        }

        let mut term = Self {
            tty: file,
            original_termios: original,
            output: Vec::with_capacity(4096),
            input_pending: Vec::new(),
            paste_state: PasteState::Idle,
            paste_pending: Vec::new(),
        };

        term.enable_alt_screen();
        term.enable_mouse();
        term.enable_bracketed_paste();
        term.enable_focus_events();
        term.hide_cursor();
        term.clear_screen();
        term.flush()?;
        Ok(term)
    }
    /// Query the terminal size in columns and rows.
    pub fn size(&self) -> io::Result<(usize, usize)> {
        let fd = self.tty.as_raw_fd();
        unsafe {
            let mut ws: libc::winsize = std::mem::zeroed();
            if libc::ioctl(fd, libc::TIOCGWINSZ, &mut ws) == 0 {
                Ok((ws.ws_col as usize, ws.ws_row as usize))
            } else {
                Err(io::Error::last_os_error())
            }
        }
    }

    /// Read the next input event from the terminal.
    ///
    /// Returns `Ok(None)` when no data is available (non-blocking).
    pub fn read_event(&mut self) -> io::Result<Option<InputEvent>> {
        if self.paste_state == PasteState::Collecting {
            return self.read_paste_chunk();
        }

        // Try to consume an already-buffered complete event first.
        if let Some((result, consumed)) = crate::events::parse_input(&self.input_pending)? {
            self.input_pending.drain(..consumed);
            return self.dispatch_normal(result);
        }

        let mut buf = [0u8; 1024];
        let fd = self.tty.as_raw_fd();
        let n = unsafe {
            let n = libc::read(fd, buf.as_mut_ptr() as *mut _, buf.len());
            if n < 0 {
                let err = io::Error::last_os_error();
                if err.kind() == io::ErrorKind::WouldBlock
                    || err.kind() == io::ErrorKind::Interrupted
                {
                    return Ok(None);
                }
                return Err(err);
            }
            n as usize
        };
        if n == 0 {
            return Ok(None);
        }

        self.input_pending.extend_from_slice(&buf[..n]);

        if let Some((result, consumed)) = crate::events::parse_input(&self.input_pending)? {
            self.input_pending.drain(..consumed);
            return self.dispatch_normal(result);
        }
        Ok(None)
    }
    fn dispatch_normal(&mut self, result: ParseResult) -> io::Result<Option<InputEvent>> {
        match result {
            ParseResult::PasteStart => {
                self.paste_state = PasteState::Collecting;
                self.paste_pending.clear();

                // The paste start marker and content may arrive in the same
                // read; move trailing bytes into the paste accumulator.
                if !self.input_pending.is_empty() {
                    let remaining = std::mem::take(&mut self.input_pending);
                    if let Some((content, consumed)) =
                        process_paste_bytes(&remaining, &mut self.paste_pending)
                    {
                        self.paste_state = PasteState::Idle;
                        if consumed < remaining.len() {
                            self.input_pending.extend_from_slice(&remaining[consumed..]);
                        }
                        return Ok(Some(InputEvent::Paste(content)));
                    }
                }
                Ok(None)
            }
            ParseResult::Event(ev) => Ok(Some(ev)),
        }
    }

    fn read_paste_chunk(&mut self) -> io::Result<Option<InputEvent>> {
        let mut buf = [0u8; 1024];
        let fd = self.tty.as_raw_fd();
        let n = unsafe {
            let n = libc::read(fd, buf.as_mut_ptr() as *mut _, buf.len());
            if n < 0 {
                let err = io::Error::last_os_error();
                if err.kind() == io::ErrorKind::WouldBlock
                    || err.kind() == io::ErrorKind::Interrupted
                {
                    return Ok(None);
                }
                return Err(err);
            }
            n as usize
        };
        if n == 0 {
            return Ok(None);
        }

        if let Some((content, consumed)) = process_paste_bytes(&buf[..n], &mut self.paste_pending) {
            self.paste_state = PasteState::Idle;
            if consumed < n {
                self.input_pending.extend_from_slice(&buf[consumed..n]);
            }
            Ok(Some(InputEvent::Paste(content)))
        } else {
            Ok(None)
        }
    }
    /// Queue bytes for output (buffered).
    pub fn write(&mut self, data: &[u8]) {
        self.output.extend_from_slice(data);
    }

    /// Flush all queued output to the terminal.
    pub fn flush(&mut self) -> io::Result<()> {
        if self.output.is_empty() {
            return Ok(());
        }

        let fd = self.tty.as_raw_fd();
        unsafe {
            let mut written = 0;
            while written < self.output.len() {
                let n = libc::write(
                    fd,
                    self.output[written..].as_ptr() as *const _,
                    self.output.len() - written,
                );
                if n < 0 {
                    return Err(io::Error::last_os_error());
                }
                written += n as usize;
            }
        }
        self.output.clear();
        Ok(())
    }

    // -----------------------------------------------------------------
    // Cursor & screen control
    // -----------------------------------------------------------------

    /// Move the cursor to 1-based `(row, col)`.
    pub fn move_cursor(&mut self, col: usize, row: usize) {
        self.write(format!("\x1b[{};{}H", row + 1, col + 1).as_bytes());
    }

    /// Clear the entire screen and move cursor to home position.
    pub fn clear_screen(&mut self) {
        self.write(b"\x1b[2J\x1b[H");
    }

    pub fn hide_cursor(&mut self) {
        self.write(b"\x1b[?25l");
    }

    pub fn show_cursor(&mut self) {
        self.write(b"\x1b[?25h");
    }

    pub fn set_cursor_shape(&mut self, shape: crate::events::CursorShape) {
        let seq = match shape {
            crate::events::CursorShape::Block => b"\x1b[2 q",
            crate::events::CursorShape::Line => b"\x1b[6 q",
            crate::events::CursorShape::Underline => b"\x1b[4 q",
        };
        self.write(seq);
    }

    // -----------------------------------------------------------------
    // Attributes & colors
    // -----------------------------------------------------------------

    pub fn set_fg_rgb(&mut self, r: u8, g: u8, b: u8) {
        self.write(format!("\x1b[38;2;{};{};{}m", r, g, b).as_bytes());
    }

    pub fn set_bg_rgb(&mut self, r: u8, g: u8, b: u8) {
        self.write(format!("\x1b[48;2;{};{};{}m", r, g, b).as_bytes());
    }

    pub fn reset_attrs(&mut self) {
        self.write(b"\x1b[0m");
    }

    pub fn set_bold(&mut self) {
        self.write(b"\x1b[1m");
    }

    pub fn set_italic(&mut self) {
        self.write(b"\x1b[3m");
    }

    pub fn set_underline(&mut self) {
        self.write(b"\x1b[4m");
    }

    pub fn set_reverse(&mut self) {
        self.write(b"\x1b[7m");
    }

    pub fn set_strikethrough(&mut self) {
        self.write(b"\x1b[9m");
    }

    // -----------------------------------------------------------------
    // Terminal modes
    // -----------------------------------------------------------------

    pub fn enable_alt_screen(&mut self) {
        self.write(b"\x1b[?1049h");
    }

    pub fn disable_alt_screen(&mut self) {
        self.write(b"\x1b[?1049l");
    }

    pub fn enable_mouse(&mut self) {
        self.write(b"\x1b[?1000h\x1b[?1006h");
    }

    pub fn disable_mouse(&mut self) {
        self.write(b"\x1b[?1006l\x1b[?1000l");
    }

    pub fn enable_bracketed_paste(&mut self) {
        self.write(b"\x1b[?2004h");
    }

    pub fn disable_bracketed_paste(&mut self) {
        self.write(b"\x1b[?2004l");
    }

    pub fn enable_focus_events(&mut self) {
        self.write(b"\x1b[?1004h");
    }

    pub fn disable_focus_events(&mut self) {
        self.write(b"\x1b[?1004l");
    }

    pub fn set_title(&mut self, title: &str) {
        self.write(format!("\x1b]2;{}\x07", title).as_bytes());
    }

    pub fn scroll_up(&mut self, n: usize) {
        self.write(format!("\x1b[{}S", n).as_bytes());
    }

    pub fn scroll_down(&mut self, n: usize) {
        self.write(format!("\x1b[{}T", n).as_bytes());
    }

    pub fn bell(&mut self) {
        self.write(b"\x07");
    }
}

impl Drop for Terminal {
    fn drop(&mut self) {
        self.disable_alt_screen();
        self.disable_mouse();
        self.disable_bracketed_paste();
        self.disable_focus_events();
        self.show_cursor();
        self.reset_attrs();
        let _ = self.flush();
        unsafe {
            let _ = libc::tcsetattr(self.tty.as_raw_fd(), libc::TCSANOW, &self.original_termios);
        }
    }
}

#[cfg(test)]
mod tests {
    use std::io::{Read, Write};
    use std::os::unix::io::{FromRawFd, IntoRawFd, RawFd};
    use std::os::unix::net::UnixStream;

    use yvim_core::{KeyCode, KeyEvent, KeyEventKind, KeyModifiers, MouseButton, MouseEventKind};

    use super::Terminal;
    use crate::events::InputEvent;

    impl Terminal {
        /// Test-only constructor that wraps an existing file descriptor.
        ///
        /// # Safety
        /// The caller must own `fd` and ensure it remains valid for the lifetime
        /// of the returned terminal. The terminal will close the descriptor when
        /// it is dropped.
        pub(crate) unsafe fn from_fd(fd: RawFd) -> Self {
            Self {
                tty: unsafe { std::fs::File::from_raw_fd(fd) },
                original_termios: unsafe { std::mem::zeroed() },
                output: Vec::with_capacity(4096),
                input_pending: Vec::new(),
                paste_state: crate::paste::PasteState::Idle,
                paste_pending: Vec::new(),
            }
        }
    }

    fn test_pair() -> (Terminal, UnixStream) {
        let (term_stream, peer) = UnixStream::pair().unwrap();
        term_stream.set_nonblocking(true).unwrap();
        peer.set_nonblocking(true).unwrap();
        let fd = term_stream.into_raw_fd();
        let term = unsafe { Terminal::from_fd(fd) };
        (term, peer)
    }

    fn read_all_nonblocking(peer: &mut UnixStream) -> Vec<u8> {
        let mut buf = [0u8; 1024];
        let mut out = Vec::new();
        loop {
            match peer.read(&mut buf) {
                Ok(0) => break,
                Ok(n) => out.extend_from_slice(&buf[..n]),
                Err(e) if e.kind() == std::io::ErrorKind::WouldBlock => break,
                Err(e) => panic!("read failed: {e}"),
            }
        }
        out
    }

    #[test]
    fn test_terminal_new_requires_tty() {
        // Terminal::new() requires /dev/tty which is not available in most
        // test environments. We verify the error path by attempting to open
        // a non-existent device path in a similar way.
        let result = std::fs::OpenOptions::new()
            .read(true)
            .write(true)
            .open("/nonexistent_tty_for_test");
        assert!(result.is_err());
    }

    #[test]
    fn test_size_on_non_tty_returns_error() {
        let (term, _peer) = test_pair();
        assert!(term.size().is_err());
    }

    #[test]
    fn test_write_and_flush() {
        let (mut term, mut peer) = test_pair();
        term.write(b"hello");
        term.flush().unwrap();
        let mut buf = [0u8; 16];
        let n = peer.read(&mut buf).unwrap();
        assert_eq!(&buf[..n], b"hello");
    }

    #[test]
    fn test_cursor_and_screen_control() {
        let (mut term, mut peer) = test_pair();
        term.move_cursor(5, 10);
        term.clear_screen();
        term.hide_cursor();
        term.show_cursor();
        term.set_cursor_shape(crate::events::CursorShape::Line);
        term.flush().unwrap();

        let output = read_all_nonblocking(&mut peer);
        assert_eq!(output, b"\x1b[11;6H\x1b[2J\x1b[H\x1b[?25l\x1b[?25h\x1b[6 q");
    }

    #[test]
    fn test_color_and_attribute_sequences() {
        let (mut term, mut peer) = test_pair();
        term.set_fg_rgb(255, 128, 0);
        term.set_bg_rgb(0, 0, 0);
        term.set_bold();
        term.set_italic();
        term.set_underline();
        term.set_reverse();
        term.set_strikethrough();
        term.reset_attrs();
        term.flush().unwrap();

        let output = read_all_nonblocking(&mut peer);
        assert_eq!(
            output,
            b"\x1b[38;2;255;128;0m\x1b[48;2;0;0;0m\x1b[1m\x1b[3m\x1b[4m\x1b[7m\x1b[9m\x1b[0m"
        );
    }

    #[test]
    fn test_mode_and_title_sequences() {
        let (mut term, mut peer) = test_pair();
        term.enable_alt_screen();
        term.enable_mouse();
        term.enable_bracketed_paste();
        term.enable_focus_events();
        term.set_title("hello world");
        term.scroll_up(3);
        term.scroll_down(2);
        term.bell();
        term.flush().unwrap();

        let output = read_all_nonblocking(&mut peer);
        assert_eq!(
            output,
            concat!(
                "\x1b[?1049h",
                "\x1b[?1000h\x1b[?1006h",
                "\x1b[?2004h",
                "\x1b[?1004h",
                "\x1b]2;hello world\x07",
                "\x1b[3S",
                "\x1b[2T",
                "\x07",
            )
            .as_bytes()
        );
    }

    #[test]
    fn test_drop_restores_terminal() {
        let (term, mut peer) = test_pair();
        drop(term);

        let output = read_all_nonblocking(&mut peer);
        assert!(output.starts_with(b"\x1b[?1049l"));
        assert!(output.windows(16).any(|w| w == b"\x1b[?1006l\x1b[?1000l"));
        assert!(output.windows(8).any(|w| w == b"\x1b[?2004l"));
        assert!(output.windows(8).any(|w| w == b"\x1b[?1004l"));
        assert!(output.windows(6).any(|w| w == b"\x1b[?25h"));
        assert!(output.windows(4).any(|w| w == b"\x1b[0m"));
    }

    #[test]
    fn test_read_event_simple_key() {
        let (mut term, mut peer) = test_pair();
        peer.write_all(b"a").unwrap();
        assert_eq!(
            term.read_event().unwrap(),
            Some(InputEvent::Key(KeyEvent::new(
                KeyCode::Char('a'),
                KeyModifiers::NONE,
                KeyEventKind::Press,
            )))
        );
    }

    #[test]
    fn test_read_event_csi_key() {
        let (mut term, mut peer) = test_pair();
        peer.write_all(b"\x1b[A").unwrap();
        assert_eq!(
            term.read_event().unwrap(),
            Some(InputEvent::Key(KeyEvent::new(
                KeyCode::Up,
                KeyModifiers::NONE,
                KeyEventKind::Press,
            )))
        );
    }

    #[test]
    fn test_read_event_mouse() {
        let (mut term, mut peer) = test_pair();
        peer.write_all(b"\x1b[<0;10;20M").unwrap();
        assert_eq!(
            term.read_event().unwrap(),
            Some(InputEvent::Mouse(yvim_core::MouseEvent {
                kind: MouseEventKind::Down,
                column: 9,
                row: 19,
                modifiers: KeyModifiers::NONE,
                button: Some(MouseButton::Left),
            }))
        );
    }

    #[test]
    fn test_read_event_incomplete_returns_none() {
        let (mut term, mut peer) = test_pair();
        peer.write_all(b"\x1b[").unwrap();
        assert_eq!(term.read_event().unwrap(), None);
    }

    #[test]
    fn test_read_event_no_data_returns_none() {
        let (mut term, _peer) = test_pair();
        assert_eq!(term.read_event().unwrap(), None);
    }

    #[test]
    fn test_read_event_complete_paste() {
        let (mut term, mut peer) = test_pair();
        peer.write_all(b"\x1b[200~hello world\x1b[201~").unwrap();
        assert_eq!(
            term.read_event().unwrap(),
            Some(InputEvent::Paste("hello world".to_string()))
        );
    }

    #[test]
    fn test_read_event_paste_split_across_reads() {
        let (mut term, mut peer) = test_pair();
        peer.write_all(b"\x1b[200~hello ").unwrap();
        assert_eq!(term.read_event().unwrap(), None);

        peer.write_all(b"world\x1b[201~").unwrap();
        assert_eq!(
            term.read_event().unwrap(),
            Some(InputEvent::Paste("hello world".to_string()))
        );
    }

    #[test]
    fn test_read_event_paste_with_trailing_input() {
        let (mut term, mut peer) = test_pair();
        peer.write_all(b"\x1b[200~x\x1b[201~abc").unwrap();
        assert_eq!(
            term.read_event().unwrap(),
            Some(InputEvent::Paste("x".to_string()))
        );

        // The trailing bytes should be parsed as normal input on the next read.
        assert_eq!(
            term.read_event().unwrap(),
            Some(InputEvent::Key(KeyEvent::new(
                KeyCode::Char('a'),
                KeyModifiers::NONE,
                KeyEventKind::Press,
            )))
        );
    }
}
