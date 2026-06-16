//! Minimal VT parser for terminal emulation.

use crate::screen::{CellStyle, Rgb};

/// A parsed terminal action.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum VtAction {
    /// Print a printable character.
    Print(char),
    /// Carriage return (`\r`).
    CarriageReturn,
    /// Line feed (`\n`).
    LineFeed,
    /// Backspace (`\b`).
    Backspace,
    /// Horizontal tab (`\t`).
    Tab,
    /// Bell (ignored by the screen state).
    Bell,
    /// Clear the entire screen.
    ClearScreen,
    /// Clear the current line.
    ClearLine,
    /// Clear the current line from the cursor to the end.
    ClearLineFromCursor,
    /// Clear the current line from the start to the cursor.
    ClearLineToCursor,
    /// Erase parts of the display (0/1/2/3).
    EraseDisplay(u16),
    /// Move the cursor to the home position (0,0).
    CursorHome,
    /// Move the cursor to an absolute 1-based position (row, col).
    CursorPosition { row: usize, col: usize },
    /// Move the cursor in a direction by a number of cells.
    CursorMove { direction: Direction, count: usize },
    /// Save the cursor position (and current style).
    SaveCursor,
    /// Restore the cursor position (and current style).
    RestoreCursor,
    /// Insert `n` blank lines at the cursor row.
    InsertLines(usize),
    /// Delete `n` lines at the cursor row.
    DeleteLines(usize),
    /// Reverse index (move up, scrolling if needed).
    ReverseIndex,
    /// Set the vertical scrolling region (1-based, inclusive).
    SetScrollRegion { top: usize, bottom: usize },
    /// Update the current cell style. Parameters are the raw SGR numbers.
    SetStyle(Vec<u16>),
    /// Enable or disable the alternate screen.
    AlternateScreen(bool),
    /// Enable or disable bracketed paste mode.
    BracketedPaste(bool),
    /// Show or hide the cursor.
    ShowCursor(bool),
    /// Enable or disable automatic line wrapping.
    SetAutoWrap(bool),
    /// Set the window title.
    SetTitle(String),
    /// An unrecognized or unsupported sequence.
    Unknown(Vec<u8>),
    /// No complete action could be produced yet.
    None,
}

/// Cursor movement directions.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Direction {
    Up,
    Down,
    Forward,
    Backward,
}

/// States of the VT parser state machine.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
enum ParserState {
    #[default]
    Ground,
    Escape,
    Csi,
    CsiPrivate,
    Osc,
    OscString,
    OscStringEsc,
}

/// Minimal VT100/ECMA-48 parser.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct VtParser {
    state: ParserState,
    buffer: Vec<u8>,
}

impl VtParser {
    /// Create a new parser.
    #[must_use]
    pub fn new() -> Self {
        Self {
            state: ParserState::Ground,
            buffer: Vec::new(),
        }
    }

    /// Reset the parser to the ground state.
    pub fn reset(&mut self) {
        self.state = ParserState::Ground;
        self.buffer.clear();
    }

    /// Feed a single byte into the parser and return any action it produced.
    pub fn feed(&mut self, byte: u8) -> VtAction {
        match self.state {
            ParserState::Ground => self.handle_ground(byte),
            ParserState::Escape => self.handle_escape(byte),
            ParserState::Csi => self.handle_csi(byte),
            ParserState::CsiPrivate => self.handle_csi_private(byte),
            ParserState::Osc => self.handle_osc(byte),
            ParserState::OscString => self.handle_osc_string(byte),
            ParserState::OscStringEsc => self.handle_osc_string_esc(byte),
        }
    }

    /// Feed a slice of bytes and collect all produced actions.
    #[must_use]
    pub fn feed_bytes(&mut self, data: &[u8]) -> Vec<VtAction> {
        data.iter().map(|&b| self.feed(b)).collect()
    }

    fn handle_ground(&mut self, byte: u8) -> VtAction {
        match byte {
            0x00..=0x06 | 0x0e..=0x1a | 0x1c..=0x1f => VtAction::None,
            0x07 => VtAction::Bell,
            0x08 => VtAction::Backspace,
            0x09 => VtAction::Tab,
            0x0a..=0x0c => VtAction::LineFeed,
            0x0d => VtAction::CarriageReturn,
            0x1b => {
                self.state = ParserState::Escape;
                VtAction::None
            }
            0x20..=0x7e => VtAction::Print(byte as char),
            _ => VtAction::Print(byte as char),
        }
    }

    fn handle_escape(&mut self, byte: u8) -> VtAction {
        match byte {
            b'[' => {
                self.state = ParserState::Csi;
                self.buffer.clear();
                VtAction::None
            }
            b']' => {
                self.state = ParserState::Osc;
                self.buffer.clear();
                VtAction::None
            }
            b'7' => {
                self.state = ParserState::Ground;
                VtAction::SaveCursor
            }
            b'8' => {
                self.state = ParserState::Ground;
                VtAction::RestoreCursor
            }
            b'M' => {
                self.state = ParserState::Ground;
                VtAction::ReverseIndex
            }
            _ => {
                self.state = ParserState::Ground;
                VtAction::Unknown(vec![0x1b, byte])
            }
        }
    }

    fn handle_csi(&mut self, byte: u8) -> VtAction {
        if byte == b'?' {
            self.state = ParserState::CsiPrivate;
            self.buffer.clear();
            return VtAction::None;
        }

        // Collect parameter and intermediate bytes.
        if byte.is_ascii_digit() || byte == b';' || (0x20..=0x2f).contains(&byte) {
            self.buffer.push(byte);
            return VtAction::None;
        }

        // Final byte.
        let params = parse_params(&self.buffer);
        self.state = ParserState::Ground;
        self.buffer.clear();

        match byte {
            b'H' | b'f' => {
                if params.len() == 1 && params[0] == 0 {
                    VtAction::CursorHome
                } else {
                    let row = params.first().copied().unwrap_or(1).max(1) as usize;
                    let col = params.get(1).copied().unwrap_or(1).max(1) as usize;
                    VtAction::CursorPosition { row, col }
                }
            }
            b'A' => VtAction::CursorMove {
                direction: Direction::Up,
                count: params.first().copied().unwrap_or(1).max(1) as usize,
            },
            b'B' => VtAction::CursorMove {
                direction: Direction::Down,
                count: params.first().copied().unwrap_or(1).max(1) as usize,
            },
            b'C' => VtAction::CursorMove {
                direction: Direction::Forward,
                count: params.first().copied().unwrap_or(1).max(1) as usize,
            },
            b'D' => VtAction::CursorMove {
                direction: Direction::Backward,
                count: params.first().copied().unwrap_or(1).max(1) as usize,
            },
            b'J' => VtAction::EraseDisplay(params.first().copied().unwrap_or(0)),
            b'K' => match params.first().copied().unwrap_or(0) {
                0 => VtAction::ClearLineFromCursor,
                1 => VtAction::ClearLineToCursor,
                2 => VtAction::ClearLine,
                _ => VtAction::ClearLineFromCursor,
            },
            b'L' => VtAction::InsertLines(params.first().copied().unwrap_or(1).max(1) as usize),
            b'M' => VtAction::DeleteLines(params.first().copied().unwrap_or(1).max(1) as usize),
            b'r' => {
                let top = params.first().copied().unwrap_or(1).max(1) as usize;
                let bottom = params.get(1).copied().unwrap_or(0).max(1) as usize;
                VtAction::SetScrollRegion { top, bottom }
            }
            b'm' => VtAction::SetStyle(params),
            _ => VtAction::Unknown(vec![0x1b, b'[']),
        }
    }

    fn handle_csi_private(&mut self, byte: u8) -> VtAction {
        if byte.is_ascii_digit() || byte == b';' {
            self.buffer.push(byte);
            return VtAction::None;
        }

        let mode = parse_private_mode(&self.buffer);
        self.state = ParserState::Ground;
        self.buffer.clear();

        match byte {
            b'h' => match mode {
                7 => VtAction::SetAutoWrap(true),
                25 => VtAction::ShowCursor(true),
                1049 => VtAction::AlternateScreen(true),
                2004 => VtAction::BracketedPaste(true),
                _ => VtAction::None,
            },
            b'l' => match mode {
                7 => VtAction::SetAutoWrap(false),
                25 => VtAction::ShowCursor(false),
                1049 => VtAction::AlternateScreen(false),
                2004 => VtAction::BracketedPaste(false),
                _ => VtAction::None,
            },
            _ => VtAction::Unknown(vec![0x1b, b'[', b'?']),
        }
    }

    fn handle_osc(&mut self, byte: u8) -> VtAction {
        if byte.is_ascii_digit() {
            self.buffer.push(byte);
            VtAction::None
        } else if byte == b';' {
            self.buffer.clear();
            self.state = ParserState::OscString;
            VtAction::None
        } else {
            self.state = ParserState::Ground;
            VtAction::Unknown(vec![0x1b, b']'])
        }
    }

    fn handle_osc_string(&mut self, byte: u8) -> VtAction {
        if byte == 0x07 {
            let title = String::from_utf8_lossy(&self.buffer).to_string();
            self.state = ParserState::Ground;
            self.buffer.clear();
            VtAction::SetTitle(title)
        } else if byte == 0x1b {
            // Expect ST (ESC \\) next.
            self.state = ParserState::OscStringEsc;
            VtAction::None
        } else {
            self.buffer.push(byte);
            VtAction::None
        }
    }

    fn handle_osc_string_esc(&mut self, byte: u8) -> VtAction {
        if byte == b'\\' {
            let title = String::from_utf8_lossy(&self.buffer).to_string();
            self.state = ParserState::Ground;
            self.buffer.clear();
            VtAction::SetTitle(title)
        } else {
            // Not a valid string terminator; keep the ESC as data and continue.
            self.buffer.push(0x1b);
            self.buffer.push(byte);
            self.state = ParserState::OscString;
            VtAction::None
        }
    }
}

fn parse_params(buf: &[u8]) -> Vec<u16> {
    if buf.is_empty() {
        return vec![0];
    }
    let mut params = Vec::new();
    let mut current = 0u16;
    for &b in buf {
        if b == b';' {
            params.push(current);
            current = 0;
        } else if b.is_ascii_digit() {
            current = current.saturating_mul(10).saturating_add((b - b'0') as u16);
        }
        // Ignore intermediate bytes (0x20-0x2f) for simplicity.
    }
    params.push(current);
    params
}

fn parse_private_mode(buf: &[u8]) -> u16 {
    buf.iter().fold(0u16, |acc, &b| {
        if b.is_ascii_digit() {
            acc.saturating_mul(10).saturating_add((b - b'0') as u16)
        } else {
            acc
        }
    })
}

/// Apply SGR parameters to an existing cell style.
pub fn apply_sgr(params: &[u16], style: &mut CellStyle) {
    let mut i = 0;
    while i < params.len() {
        match params[i] {
            0 => style.reset(),
            1 => style.bold = true,
            3 => style.italic = true,
            4 => style.underline = true,
            7 => style.reverse = true,
            9 => style.strikethrough = true,
            22 => style.bold = false,
            23 => style.italic = false,
            24 => style.underline = false,
            27 => style.reverse = false,
            29 => style.strikethrough = false,
            30..=37 => style.fg = Rgb::ansi((params[i] - 30) as u8),
            38 if i + 2 < params.len() && params[i + 1] == 5 => {
                style.fg = Rgb::indexed(params[i + 2] as u8);
                i += 2;
            }
            38 if i + 4 < params.len() && params[i + 1] == 2 => {
                style.fg = Rgb::new(
                    params[i + 2] as u8,
                    params[i + 3] as u8,
                    params[i + 4] as u8,
                );
                i += 4;
            }
            39 => style.fg = Rgb::default(),
            40..=47 => style.bg = Rgb::ansi((params[i] - 40) as u8),
            48 if i + 2 < params.len() && params[i + 1] == 5 => {
                style.bg = Rgb::indexed(params[i + 2] as u8);
                i += 2;
            }
            48 if i + 4 < params.len() && params[i + 1] == 2 => {
                style.bg = Rgb::new(
                    params[i + 2] as u8,
                    params[i + 3] as u8,
                    params[i + 4] as u8,
                );
                i += 4;
            }
            49 => style.bg = Rgb::default(),
            _ => {}
        }
        i += 1;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_printable_chars() {
        let mut p = VtParser::new();
        assert_eq!(p.feed(b'h'), VtAction::Print('h'));
        assert_eq!(p.feed(b'i'), VtAction::Print('i'));
    }

    #[test]
    fn test_control_chars() {
        let mut p = VtParser::new();
        assert_eq!(p.feed(b'\r'), VtAction::CarriageReturn);
        assert_eq!(p.feed(b'\n'), VtAction::LineFeed);
        assert_eq!(p.feed(0x08), VtAction::Backspace);
        assert_eq!(p.feed(b'\t'), VtAction::Tab);
    }

    #[test]
    fn test_cursor_home() {
        let mut p = VtParser::new();
        let actions = p.feed_bytes(b"\x1b[H");
        assert_eq!(
            actions,
            vec![VtAction::None, VtAction::None, VtAction::CursorHome]
        );
    }

    #[test]
    fn test_cursor_position() {
        let mut p = VtParser::new();
        let actions = p.feed_bytes(b"\x1b[10;20H");
        assert_eq!(
            actions.last(),
            Some(&VtAction::CursorPosition { row: 10, col: 20 })
        );
    }

    #[test]
    fn test_cursor_move() {
        let mut p = VtParser::new();
        let actions = p.feed_bytes(b"\x1b[3A\x1b[5B\x1b[2C\x1b[1D");
        let expected = vec![
            VtAction::None,
            VtAction::None,
            VtAction::None,
            VtAction::CursorMove {
                direction: Direction::Up,
                count: 3,
            },
            VtAction::None,
            VtAction::None,
            VtAction::None,
            VtAction::CursorMove {
                direction: Direction::Down,
                count: 5,
            },
            VtAction::None,
            VtAction::None,
            VtAction::None,
            VtAction::CursorMove {
                direction: Direction::Forward,
                count: 2,
            },
            VtAction::None,
            VtAction::None,
            VtAction::None,
            VtAction::CursorMove {
                direction: Direction::Backward,
                count: 1,
            },
        ];
        assert_eq!(actions, expected);
    }

    #[test]
    fn test_cursor_move_default_count() {
        let mut p = VtParser::new();
        let actions = p.feed_bytes(b"\x1b[A");
        assert_eq!(
            actions.last(),
            Some(&VtAction::CursorMove {
                direction: Direction::Up,
                count: 1,
            })
        );
    }

    #[test]
    fn test_clear_screen() {
        let mut p = VtParser::new();
        let actions = p.feed_bytes(b"\x1b[2J");
        assert_eq!(actions.last(), Some(&VtAction::EraseDisplay(2)));
    }

    #[test]
    fn test_clear_line() {
        let mut p = VtParser::new();
        let actions = p.feed_bytes(b"\x1b[K");
        assert_eq!(actions.last(), Some(&VtAction::ClearLineFromCursor));

        let mut p = VtParser::new();
        let actions = p.feed_bytes(b"\x1b[2K");
        assert_eq!(actions.last(), Some(&VtAction::ClearLine));
    }

    #[test]
    fn test_sgr_reset() {
        let mut p = VtParser::new();
        let actions = p.feed_bytes(b"\x1b[0m");
        assert_eq!(actions.last(), Some(&VtAction::SetStyle(vec![0])));
    }

    #[test]
    fn test_sgr_bold() {
        let mut p = VtParser::new();
        let actions = p.feed_bytes(b"\x1b[1m");
        assert_eq!(actions.last(), Some(&VtAction::SetStyle(vec![1])));
    }

    #[test]
    fn test_sgr_ansi_fg() {
        let mut p = VtParser::new();
        let actions = p.feed_bytes(b"\x1b[31m");
        assert_eq!(actions.last(), Some(&VtAction::SetStyle(vec![31])));
    }

    #[test]
    fn test_sgr_256_fg() {
        let mut p = VtParser::new();
        let actions = p.feed_bytes(b"\x1b[38;5;196m");
        assert_eq!(actions.last(), Some(&VtAction::SetStyle(vec![38, 5, 196])));
    }

    #[test]
    fn test_sgr_truecolor_fg() {
        let mut p = VtParser::new();
        let actions = p.feed_bytes(b"\x1b[38;2;255;128;64m");
        assert_eq!(
            actions.last(),
            Some(&VtAction::SetStyle(vec![38, 2, 255, 128, 64]))
        );
    }

    #[test]
    fn test_sgr_bg_ansi() {
        let mut p = VtParser::new();
        let actions = p.feed_bytes(b"\x1b[42m");
        assert_eq!(actions.last(), Some(&VtAction::SetStyle(vec![42])));
    }

    #[test]
    fn test_alternate_screen() {
        let mut p = VtParser::new();
        let actions = p.feed_bytes(b"\x1b[?1049h");
        assert_eq!(actions.last(), Some(&VtAction::AlternateScreen(true)));

        let actions = p.feed_bytes(b"\x1b[?1049l");
        assert_eq!(actions.last(), Some(&VtAction::AlternateScreen(false)));
    }

    #[test]
    fn test_bracketed_paste() {
        let mut p = VtParser::new();
        let actions = p.feed_bytes(b"\x1b[?2004h");
        assert_eq!(actions.last(), Some(&VtAction::BracketedPaste(true)));

        let actions = p.feed_bytes(b"\x1b[?2004l");
        assert_eq!(actions.last(), Some(&VtAction::BracketedPaste(false)));
    }

    #[test]
    fn test_set_title() {
        let mut p = VtParser::new();
        let actions = p.feed_bytes(b"\x1b]2;hello world\x07");
        assert_eq!(
            actions.last(),
            Some(&VtAction::SetTitle("hello world".to_string()))
        );
    }

    #[test]
    fn test_mixed_text_and_sequences() {
        let mut p = VtParser::new();
        let actions = p.feed_bytes(b"hi\x1b[2J\n");
        assert_eq!(actions[0], VtAction::Print('h'));
        assert_eq!(actions[1], VtAction::Print('i'));
        assert_eq!(actions[5], VtAction::EraseDisplay(2));
        assert_eq!(actions[6], VtAction::LineFeed);
    }

    #[test]
    fn test_apply_sgr_bold_then_color() {
        let mut style = CellStyle::default();
        apply_sgr(&[1], &mut style);
        assert!(style.bold);
        apply_sgr(&[31], &mut style);
        assert!(style.bold);
        assert_eq!(style.fg, Rgb::ansi(1));
    }

    #[test]
    fn test_apply_sgr_truecolor_bg() {
        let mut style = CellStyle::default();
        apply_sgr(&[48, 2, 1, 2, 3], &mut style);
        assert_eq!(style.bg, Rgb::new(1, 2, 3));
    }

    #[test]
    fn test_apply_sgr_reset() {
        let mut style = CellStyle::default();
        apply_sgr(&[1, 31], &mut style);
        apply_sgr(&[0], &mut style);
        assert!(!style.bold);
        assert_eq!(style.fg, Rgb::default());
    }

    #[test]
    fn test_apply_sgr_256_bg() {
        let mut style = CellStyle::default();
        apply_sgr(&[48, 5, 196], &mut style);
        assert_eq!(style.bg, Rgb::indexed(196));
    }

    #[test]
    fn test_apply_sgr_disable_attributes() {
        let mut style = CellStyle {
            bold: true,
            italic: true,
            underline: true,
            reverse: true,
            strikethrough: true,
            ..CellStyle::default()
        };
        apply_sgr(&[22, 23, 24, 27, 29], &mut style);
        assert!(!style.bold);
        assert!(!style.italic);
        assert!(!style.underline);
        assert!(!style.reverse);
        assert!(!style.strikethrough);
    }

    #[test]
    fn test_set_title_st_terminator() {
        let mut p = VtParser::new();
        let actions = p.feed_bytes(b"\x1b]2;hello world\x1b\\");
        assert_eq!(
            actions.last(),
            Some(&VtAction::SetTitle("hello world".to_string()))
        );
    }

    #[test]
    fn test_set_title_lone_esc_not_terminated() {
        let mut p = VtParser::new();
        let actions = p.feed_bytes(b"\x1b]2;hello world\x1bX");
        assert!(actions.iter().all(|a| !matches!(a, VtAction::SetTitle(_))));
    }

    #[test]
    fn test_erase_display_variants() {
        let mut p = VtParser::new();
        assert_eq!(
            p.feed_bytes(b"\x1b[0J").last(),
            Some(&VtAction::EraseDisplay(0))
        );
        assert_eq!(
            p.feed_bytes(b"\x1b[1J").last(),
            Some(&VtAction::EraseDisplay(1))
        );
        assert_eq!(
            p.feed_bytes(b"\x1b[3J").last(),
            Some(&VtAction::EraseDisplay(3))
        );
    }

    #[test]
    fn test_insert_and_delete_lines() {
        let mut p = VtParser::new();
        assert_eq!(
            p.feed_bytes(b"\x1b[3L").last(),
            Some(&VtAction::InsertLines(3))
        );
        assert_eq!(
            p.feed_bytes(b"\x1b[M").last(),
            Some(&VtAction::DeleteLines(1))
        );
    }

    #[test]
    fn test_save_restore_cursor() {
        let mut p = VtParser::new();
        let actions = p.feed_bytes(b"\x1b7\x1b8");
        assert_eq!(actions[1], VtAction::SaveCursor);
        assert_eq!(actions[3], VtAction::RestoreCursor);
    }

    #[test]
    fn test_reverse_index() {
        let mut p = VtParser::new();
        assert_eq!(p.feed_bytes(b"\x1bM").last(), Some(&VtAction::ReverseIndex));
    }

    #[test]
    fn test_scroll_region() {
        let mut p = VtParser::new();
        assert_eq!(
            p.feed_bytes(b"\x1b[5;20r").last(),
            Some(&VtAction::SetScrollRegion { top: 5, bottom: 20 })
        );
    }

    #[test]
    fn test_show_cursor_and_autowrap() {
        let mut p = VtParser::new();
        assert_eq!(
            p.feed_bytes(b"\x1b[?25h").last(),
            Some(&VtAction::ShowCursor(true))
        );
        assert_eq!(
            p.feed_bytes(b"\x1b[?25l").last(),
            Some(&VtAction::ShowCursor(false))
        );
        assert_eq!(
            p.feed_bytes(b"\x1b[?7h").last(),
            Some(&VtAction::SetAutoWrap(true))
        );
        assert_eq!(
            p.feed_bytes(b"\x1b[?7l").last(),
            Some(&VtAction::SetAutoWrap(false))
        );
    }

    #[test]
    fn test_unknown_sequence_is_recoverable() {
        let mut p = VtParser::new();
        let actions = p.feed_bytes(b"\x1b[99Xabc");
        assert!(actions.iter().any(|a| matches!(a, VtAction::Unknown(_))));
        assert_eq!(*actions.last().unwrap(), VtAction::Print('c'));
    }

    #[test]
    fn test_reset_parser_clears_partial_sequence() {
        let mut p = VtParser::new();
        let _ = p.feed_bytes(b"\x1b[1;");
        p.reset();
        assert_eq!(p.feed(b'a'), VtAction::Print('a'));
    }

    #[test]
    fn test_cursor_position_edge_cases() {
        let mut p = VtParser::new();
        assert_eq!(
            p.feed_bytes(b"\x1b[;5H").last(),
            Some(&VtAction::CursorPosition { row: 1, col: 5 })
        );

        let mut p = VtParser::new();
        assert_eq!(
            p.feed_bytes(b"\x1b[5;H").last(),
            Some(&VtAction::CursorPosition { row: 5, col: 1 })
        );
    }

    #[test]
    fn test_clear_line_variants() {
        let mut p = VtParser::new();
        assert_eq!(
            p.feed_bytes(b"\x1b[0K").last(),
            Some(&VtAction::ClearLineFromCursor)
        );
        let mut p = VtParser::new();
        assert_eq!(
            p.feed_bytes(b"\x1b[1K").last(),
            Some(&VtAction::ClearLineToCursor)
        );
        let mut p = VtParser::new();
        assert_eq!(p.feed_bytes(b"\x1b[2K").last(), Some(&VtAction::ClearLine));
    }

    #[test]
    fn test_empty_params_default_to_zero() {
        assert_eq!(parse_params(b""), vec![0]);
        assert_eq!(parse_params(b";"), vec![0, 0]);
        assert_eq!(parse_params(b"0;"), vec![0, 0]);
    }

    #[test]
    fn test_parse_private_mode_ignores_separators() {
        assert_eq!(parse_private_mode(b"1049"), 1049);
        assert_eq!(parse_private_mode(b"?1049"), 1049);
    }

    #[test]
    fn prop_feed_bytes_len_equals_input_len() {
        fn prop(bytes: Vec<u8>) -> bool {
            let mut p = VtParser::new();
            let actions = p.feed_bytes(&bytes);
            actions.len() == bytes.len()
        }
        quickcheck::quickcheck(prop as fn(Vec<u8>) -> bool);
    }

    #[test]
    fn prop_parser_never_panics() {
        fn prop(bytes: Vec<u8>) -> bool {
            let mut p = VtParser::new();
            let _ = p.feed_bytes(&bytes);
            true
        }
        quickcheck::quickcheck(prop as fn(Vec<u8>) -> bool);
    }

    #[test]
    fn prop_reset_returns_parser_to_ground() {
        fn prop(bytes: Vec<u8>) -> bool {
            let mut p = VtParser::new();
            let _ = p.feed_bytes(&bytes);
            p.reset();
            p.feed(b'a') == VtAction::Print('a')
        }
        quickcheck::quickcheck(prop as fn(Vec<u8>) -> bool);
    }
}
