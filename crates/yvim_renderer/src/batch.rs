//! Render batch builder for efficient output generation.

use crate::cursor::CursorShape;
use yvim_core::{CellAttributes, Color};

/// Render batch builder for efficient output generation.
pub struct RenderBatch {
    buf: String,
}

impl RenderBatch {
    pub fn new() -> Self {
        Self {
            buf: String::with_capacity(4096),
        }
    }

    pub fn move_cursor(&mut self, col: usize, row: usize) {
        self.buf.push_str(&format!("\x1b[{};{}H", row + 1, col + 1));
    }

    pub fn set_fg(&mut self, color: Color) {
        match color {
            Color::Default => self.buf.push_str("\x1b[39m"),
            Color::Rgb(r, g, b) => self.buf.push_str(&format!("\x1b[38;2;{};{};{}m", r, g, b)),
            Color::Indexed(i) => self.buf.push_str(&format!("\x1b[38;5;{}m", i)),
        }
    }

    pub fn set_bg(&mut self, color: Color) {
        match color {
            Color::Default => self.buf.push_str("\x1b[49m"),
            Color::Rgb(r, g, b) => self.buf.push_str(&format!("\x1b[48;2;{};{};{}m", r, g, b)),
            Color::Indexed(i) => self.buf.push_str(&format!("\x1b[48;5;{}m", i)),
        }
    }

    pub fn set_attrs(&mut self, attrs: CellAttributes) {
        if attrs.is_empty() {
            self.buf.push_str("\x1b[0m");
            return;
        }
        self.buf.push_str("\x1b[0m");
        if attrs.contains(CellAttributes::BOLD) {
            self.buf.push_str("\x1b[1m");
        }
        if attrs.contains(CellAttributes::DIM) {
            self.buf.push_str("\x1b[2m");
        }
        if attrs.contains(CellAttributes::ITALIC) {
            self.buf.push_str("\x1b[3m");
        }
        if attrs.contains(CellAttributes::UNDERLINE) {
            self.buf.push_str("\x1b[4m");
        }
        if attrs.contains(CellAttributes::BLINK) {
            self.buf.push_str("\x1b[5m");
        }
        if attrs.contains(CellAttributes::REVERSE) {
            self.buf.push_str("\x1b[7m");
        }
        if attrs.contains(CellAttributes::STRIKETHROUGH) {
            self.buf.push_str("\x1b[9m");
        }
        if attrs.contains(CellAttributes::SUPERSCRIPT) {
            self.buf.push_str("\x1b[73m");
        }
        if attrs.contains(CellAttributes::SUBSCRIPT) {
            self.buf.push_str("\x1b[74m");
        }
    }

    pub fn write_char(&mut self, ch: char) {
        self.buf.push(ch);
    }

    pub fn write_str(&mut self, s: &str) {
        self.buf.push_str(s);
    }

    pub fn hide_cursor(&mut self) {
        self.buf.push_str("\x1b[?25l");
    }

    pub fn show_cursor(&mut self) {
        self.buf.push_str("\x1b[?25h");
    }

    pub fn set_cursor_shape(&mut self, shape: CursorShape) {
        let seq = match shape {
            CursorShape::Block => "\x1b[2 q",
            CursorShape::BlockOutline => "\x1b[0 q",
            CursorShape::Line => "\x1b[6 q",
            CursorShape::Underline => "\x1b[4 q",
        };
        self.buf.push_str(seq);
    }

    pub fn reset(&mut self) {
        self.buf.push_str("\x1b[0m");
    }

    pub fn clear_screen(&mut self) {
        self.buf.push_str("\x1b[2J\x1b[H");
    }

    pub fn as_str(&self) -> &str {
        &self.buf
    }

    pub fn into_string(self) -> String {
        self.buf
    }

    pub fn is_empty(&self) -> bool {
        self.buf.is_empty()
    }

    pub fn len(&self) -> usize {
        self.buf.len()
    }
}

impl Default for RenderBatch {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use yvim_core::{CellAttributes, Color};

    #[test]
    fn new_creates_empty_batch() {
        let b = RenderBatch::new();
        assert!(b.is_empty());
        assert_eq!(b.len(), 0);
    }

    #[test]
    fn default_creates_empty_batch() {
        let b = RenderBatch::default();
        assert!(b.is_empty());
    }

    #[test]
    fn move_cursor_emits_ansi_sequence() {
        let mut b = RenderBatch::new();
        b.move_cursor(5, 10);
        assert!(b.as_str().contains("\x1b[11;6H"));
    }

    #[test]
    fn set_fg_default() {
        let mut b = RenderBatch::new();
        b.set_fg(Color::Default);
        assert!(b.as_str().contains("\x1b[39m"));
    }

    #[test]
    fn set_fg_rgb() {
        let mut b = RenderBatch::new();
        b.set_fg(Color::Rgb(255, 128, 0));
        assert!(b.as_str().contains("\x1b[38;2;255;128;0m"));
    }

    #[test]
    fn set_fg_indexed() {
        let mut b = RenderBatch::new();
        b.set_fg(Color::Indexed(42));
        assert!(b.as_str().contains("\x1b[38;5;42m"));
    }

    #[test]
    fn set_bg_default() {
        let mut b = RenderBatch::new();
        b.set_bg(Color::Default);
        assert!(b.as_str().contains("\x1b[49m"));
    }

    #[test]
    fn set_bg_rgb() {
        let mut b = RenderBatch::new();
        b.set_bg(Color::Rgb(0, 128, 255));
        assert!(b.as_str().contains("\x1b[48;2;0;128;255m"));
    }

    #[test]
    fn set_bg_indexed() {
        let mut b = RenderBatch::new();
        b.set_bg(Color::Indexed(99));
        assert!(b.as_str().contains("\x1b[48;5;99m"));
    }

    #[test]
    fn set_attrs_empty_resets() {
        let mut b = RenderBatch::new();
        b.set_attrs(CellAttributes::empty());
        assert_eq!(b.as_str(), "\x1b[0m");
    }

    #[test]
    fn set_attrs_bold() {
        let mut b = RenderBatch::new();
        b.set_attrs(CellAttributes::BOLD);
        assert!(b.as_str().contains("\x1b[1m"));
    }

    #[test]
    fn set_attrs_italic() {
        let mut b = RenderBatch::new();
        b.set_attrs(CellAttributes::ITALIC);
        assert!(b.as_str().contains("\x1b[3m"));
    }

    #[test]
    fn set_attrs_underline() {
        let mut b = RenderBatch::new();
        b.set_attrs(CellAttributes::UNDERLINE);
        assert!(b.as_str().contains("\x1b[4m"));
    }

    #[test]
    fn set_attrs_blink() {
        let mut b = RenderBatch::new();
        b.set_attrs(CellAttributes::BLINK);
        assert!(b.as_str().contains("\x1b[5m"));
    }

    #[test]
    fn set_attrs_reverse() {
        let mut b = RenderBatch::new();
        b.set_attrs(CellAttributes::REVERSE);
        assert!(b.as_str().contains("\x1b[7m"));
    }

    #[test]
    fn set_attrs_strikethrough() {
        let mut b = RenderBatch::new();
        b.set_attrs(CellAttributes::STRIKETHROUGH);
        assert!(b.as_str().contains("\x1b[9m"));
    }

    #[test]
    fn set_attrs_dim() {
        let mut b = RenderBatch::new();
        b.set_attrs(CellAttributes::DIM);
        assert!(b.as_str().contains("\x1b[2m"));
    }

    #[test]
    fn set_attrs_superscript() {
        let mut b = RenderBatch::new();
        b.set_attrs(CellAttributes::SUPERSCRIPT);
        assert!(b.as_str().contains("\x1b[73m"));
    }

    #[test]
    fn set_attrs_subscript() {
        let mut b = RenderBatch::new();
        b.set_attrs(CellAttributes::SUBSCRIPT);
        assert!(b.as_str().contains("\x1b[74m"));
    }

    #[test]
    fn set_attrs_combined() {
        let mut b = RenderBatch::new();
        let attrs = CellAttributes::BOLD
            | CellAttributes::ITALIC
            | CellAttributes::UNDERLINE
            | CellAttributes::REVERSE;
        b.set_attrs(attrs);
        let s = b.as_str();
        assert!(s.contains("\x1b[0m"));
        assert!(s.contains("\x1b[1m"));
        assert!(s.contains("\x1b[3m"));
        assert!(s.contains("\x1b[4m"));
        assert!(s.contains("\x1b[7m"));
    }

    #[test]
    fn write_char_appends_character() {
        let mut b = RenderBatch::new();
        b.write_char('A');
        assert!(b.as_str().ends_with('A'));
    }

    #[test]
    fn write_str_appends_string() {
        let mut b = RenderBatch::new();
        b.write_str("hello");
        assert!(b.as_str().ends_with("hello"));
    }

    #[test]
    fn hide_cursor_emits_sequence() {
        let mut b = RenderBatch::new();
        b.hide_cursor();
        assert!(b.as_str().contains("\x1b[?25l"));
    }

    #[test]
    fn show_cursor_emits_sequence() {
        let mut b = RenderBatch::new();
        b.show_cursor();
        assert!(b.as_str().contains("\x1b[?25h"));
    }

    #[test]
    fn set_cursor_shape_block() {
        let mut b = RenderBatch::new();
        b.set_cursor_shape(CursorShape::Block);
        assert!(b.as_str().contains("\x1b[2 q"));
    }

    #[test]
    fn set_cursor_shape_block_outline() {
        let mut b = RenderBatch::new();
        b.set_cursor_shape(CursorShape::BlockOutline);
        assert!(b.as_str().contains("\x1b[0 q"));
    }

    #[test]
    fn set_cursor_shape_line() {
        let mut b = RenderBatch::new();
        b.set_cursor_shape(CursorShape::Line);
        assert!(b.as_str().contains("\x1b[6 q"));
    }

    #[test]
    fn set_cursor_shape_underline() {
        let mut b = RenderBatch::new();
        b.set_cursor_shape(CursorShape::Underline);
        assert!(b.as_str().contains("\x1b[4 q"));
    }

    #[test]
    fn reset_emits_sequence() {
        let mut b = RenderBatch::new();
        b.reset();
        assert!(b.as_str().contains("\x1b[0m"));
    }

    #[test]
    fn clear_screen_emits_sequence() {
        let mut b = RenderBatch::new();
        b.clear_screen();
        assert!(b.as_str().contains("\x1b[2J"));
        assert!(b.as_str().contains("\x1b[H"));
    }

    #[test]
    fn into_string_consumes_batch() {
        let mut b = RenderBatch::new();
        b.write_str("test");
        let s = b.into_string();
        assert_eq!(s, "test");
    }

    #[test]
    fn cursor_hide_comes_before_show() {
        let mut b = RenderBatch::new();
        b.hide_cursor();
        b.show_cursor();
        let s = b.as_str();
        let hide = s.find("\x1b[?25l").unwrap();
        let show = s.find("\x1b[?25h").unwrap();
        assert!(hide < show);
    }

    #[test]
    fn set_attrs_empty_emits_single_reset() {
        let mut b = RenderBatch::new();
        b.set_attrs(CellAttributes::empty());
        assert_eq!(b.as_str(), "\x1b[0m");
    }

    #[test]
    fn set_attrs_non_empty_resets_then_applies() {
        let mut b = RenderBatch::new();
        b.set_attrs(CellAttributes::BOLD | CellAttributes::ITALIC);
        let s = b.as_str();
        let reset = s.find("\x1b[0m").unwrap();
        let bold = s.find("\x1b[1m").unwrap();
        let italic = s.find("\x1b[3m").unwrap();
        assert!(reset < bold);
        assert!(bold < italic);
    }

    #[test]
    fn write_char_appends_unicode() {
        let mut b = RenderBatch::new();
        b.write_char('中');
        b.write_char('🎉');
        assert!(b.as_str().contains('中'));
        assert!(b.as_str().contains('🎉'));
    }

    #[test]
    fn write_str_appends_unicode() {
        let mut b = RenderBatch::new();
        b.write_str("こんにちは");
        assert!(b.as_str().ends_with("こんにちは"));
    }

    #[test]
    fn move_cursor_zero_zero() {
        let mut b = RenderBatch::new();
        b.move_cursor(0, 0);
        assert!(b.as_str().contains("\x1b[1;1H"));
    }

    #[test]
    fn set_fg_rgb_boundaries() {
        let mut b = RenderBatch::new();
        b.set_fg(Color::Rgb(0, 0, 0));
        b.set_fg(Color::Rgb(255, 255, 255));
        assert!(b.as_str().contains("\x1b[38;2;0;0;0m"));
        assert!(b.as_str().contains("\x1b[38;2;255;255;255m"));
    }

    #[test]
    fn set_bg_indexed_zero() {
        let mut b = RenderBatch::new();
        b.set_bg(Color::Indexed(0));
        assert!(b.as_str().contains("\x1b[48;5;0m"));
    }

    #[test]
    fn multiple_operations_concatenate() {
        let mut b = RenderBatch::new();
        b.move_cursor(2, 3);
        b.set_fg(Color::RED);
        b.set_bg(Color::BLUE);
        b.set_attrs(CellAttributes::BOLD);
        b.write_char('X');
        b.reset();
        let s = b.as_str();
        assert!(s.contains("\x1b[4;3H"));
        assert!(s.contains("\x1b[38;2;255;0;0m"));
        assert!(s.contains("\x1b[48;2;0;0;255m"));
        assert!(s.contains("\x1b[1m"));
        assert!(s.contains('X'));
        assert!(s.ends_with("\x1b[0m"));
    }

    #[test]
    fn len_increases_with_operations() {
        let mut b = RenderBatch::new();
        assert_eq!(b.len(), 0);
        b.write_str("abc");
        assert_eq!(b.len(), 3);
        b.write_char('d');
        assert_eq!(b.len(), 4);
    }

    #[test]
    fn is_empty_after_new() {
        let b = RenderBatch::new();
        assert!(b.is_empty());
    }

    quickcheck::quickcheck! {
        fn batch_stays_valid_utf8(commands: Vec<u8>) -> bool {
            let mut b = RenderBatch::new();
            for cmd in commands {
                match cmd % 12 {
                    0 => b.move_cursor((cmd as usize) % 10, (cmd as usize) % 10),
                    1 => b.set_fg(Color::Default),
                    2 => b.set_fg(Color::Rgb(cmd, cmd, cmd)),
                    3 => b.set_fg(Color::Indexed(cmd)),
                    4 => b.set_bg(Color::Default),
                    5 => b.set_bg(Color::Rgb(cmd, cmd, cmd)),
                    6 => b.set_bg(Color::Indexed(cmd)),
                    7 => b.set_attrs(CellAttributes::from_bits_truncate(cmd as u32)),
                    8 => b.write_char(cmd as char),
                    9 => b.write_str("x"),
                    10 => b.hide_cursor(),
                    11 => b.show_cursor(),
                    _ => unreachable!(),
                }
            }
            b.as_str().is_char_boundary(b.len()) && std::str::from_utf8(b.as_str().as_bytes()).is_ok()
        }

        fn len_monotonic_with_writes(s: String) -> bool {
            let mut b = RenderBatch::new();
            let mut expected = 0usize;
            for ch in s.chars() {
                b.write_char(ch);
                expected += ch.len_utf8();
                if b.len() != expected {
                    return false;
                }
            }
            true
        }

        fn into_string_preserves_content(s: String) -> bool {
            let mut b = RenderBatch::new();
            b.write_str(&s);
            b.into_string() == s
        }
    }
}
