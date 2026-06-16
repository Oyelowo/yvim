//! Terminal screen grid and cell state.

/// Default foreground color.
pub const DEFAULT_FG: Rgb = Rgb::new(0xc0, 0xc0, 0xc0);
/// Default background color.
pub const DEFAULT_BG: Rgb = Rgb::new(0x00, 0x00, 0x00);

/// RGB color.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Rgb {
    pub r: u8,
    pub g: u8,
    pub b: u8,
}

impl Rgb {
    /// Create a new RGB color.
    #[must_use]
    pub const fn new(r: u8, g: u8, b: u8) -> Self {
        Self { r, g, b }
    }

    /// ANSI 8-color palette (30-37).
    #[must_use]
    pub const fn ansi(index: u8) -> Self {
        match index & 7 {
            0 => Self::new(0x00, 0x00, 0x00), // black
            1 => Self::new(0x80, 0x00, 0x00), // red
            2 => Self::new(0x00, 0x80, 0x00), // green
            3 => Self::new(0x80, 0x80, 0x00), // yellow
            4 => Self::new(0x00, 0x00, 0x80), // blue
            5 => Self::new(0x80, 0x00, 0x80), // magenta
            6 => Self::new(0x00, 0x80, 0x80), // cyan
            7 => Self::new(0xc0, 0xc0, 0xc0), // white
            _ => unreachable!(),
        }
    }

    /// 256-color cube.
    #[must_use]
    pub const fn indexed(index: u8) -> Self {
        match index {
            0..=7 => Self::ansi(index),
            8..=15 => Self::ansi_bright(index - 8),
            16..=231 => {
                let i = index - 16;
                let r = (i / 36) % 6;
                let g = (i / 6) % 6;
                let b = i % 6;
                Self::new(
                    if r == 0 { 0 } else { r * 40 + 55 },
                    if g == 0 { 0 } else { g * 40 + 55 },
                    if b == 0 { 0 } else { b * 40 + 55 },
                )
            }
            232..=255 => {
                let gray = index - 232;
                let v = gray * 10 + 8;
                Self::new(v, v, v)
            }
        }
    }

    /// ANSI bright color palette (90-97 / 100-107).
    #[must_use]
    const fn ansi_bright(index: u8) -> Self {
        match index & 7 {
            0 => Self::new(0x80, 0x80, 0x80), // bright black
            1 => Self::new(0xff, 0x00, 0x00), // bright red
            2 => Self::new(0x00, 0xff, 0x00), // bright green
            3 => Self::new(0xff, 0xff, 0x00), // bright yellow
            4 => Self::new(0x00, 0x00, 0xff), // bright blue
            5 => Self::new(0xff, 0x00, 0xff), // bright magenta
            6 => Self::new(0x00, 0xff, 0xff), // bright cyan
            7 => Self::new(0xff, 0xff, 0xff), // bright white
            _ => unreachable!(),
        }
    }
}

/// Visual attributes for a cell.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct CellStyle {
    pub bold: bool,
    pub italic: bool,
    pub underline: bool,
    pub reverse: bool,
    pub strikethrough: bool,
    pub fg: Rgb,
    pub bg: Rgb,
}

impl CellStyle {
    /// Reset all attributes to defaults.
    pub fn reset(&mut self) {
        *self = Self::default();
    }
}

/// A single screen cell.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Cell {
    pub ch: char,
    pub style: CellStyle,
}

impl Default for Cell {
    fn default() -> Self {
        Self {
            ch: ' ',
            style: CellStyle::default(),
        }
    }
}

/// A terminal screen grid.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Screen {
    width: usize,
    height: usize,
    rows: Vec<Vec<Cell>>,
    cursor_row: usize,
    cursor_col: usize,
    current_style: CellStyle,
    saved_cursor: Option<(usize, usize, CellStyle)>,
    scroll_region: Option<(usize, usize)>,
    auto_wrap: bool,
    cursor_visible: bool,
    scrollback: Vec<Vec<Cell>>,
    scrollback_limit: usize,
}

impl Screen {
    /// Create a new screen with the given dimensions.
    #[must_use]
    pub fn new(width: usize, height: usize) -> Self {
        Self {
            width,
            height,
            rows: vec![vec![Cell::default(); width]; height],
            cursor_row: 0,
            cursor_col: 0,
            current_style: CellStyle::default(),
            saved_cursor: None,
            scroll_region: None,
            auto_wrap: true,
            cursor_visible: true,
            scrollback: Vec::new(),
            scrollback_limit: 10_000,
        }
    }

    /// Screen width in columns.
    #[must_use]
    pub fn width(&self) -> usize {
        self.width
    }

    /// Screen height in rows.
    #[must_use]
    pub fn height(&self) -> usize {
        self.height
    }

    /// Cursor row (0-based).
    #[must_use]
    pub fn cursor_row(&self) -> usize {
        self.cursor_row
    }

    /// Cursor column (0-based).
    #[must_use]
    pub fn cursor_col(&self) -> usize {
        self.cursor_col
    }

    /// Resize the screen. Content is preserved where possible.
    pub fn resize(&mut self, width: usize, height: usize) {
        let mut new_rows = vec![vec![Cell::default(); width]; height];
        for (row_idx, new_row) in new_rows.iter_mut().enumerate().take(height) {
            if let Some(old_row) = self.rows.get(row_idx) {
                for (col_idx, cell) in new_row.iter_mut().enumerate().take(width) {
                    *cell = old_row.get(col_idx).copied().unwrap_or_default();
                }
            }
        }
        self.width = width;
        self.height = height;
        self.rows = new_rows;
        self.cursor_row = self.cursor_row.min(height.saturating_sub(1));
        self.cursor_col = self.cursor_col.min(width.saturating_sub(1));
        self.scroll_region = None;
    }

    /// Clear the entire screen and move the cursor to the top-left.
    pub fn clear(&mut self) {
        self.rows = vec![vec![Cell::default(); self.width]; self.height];
        self.cursor_row = 0;
        self.cursor_col = 0;
    }

    /// Discard all scrollback history.
    pub fn clear_scrollback(&mut self) {
        self.scrollback.clear();
    }

    /// Clear the current line from the cursor to the end.
    pub fn clear_line_from_cursor(&mut self) {
        if let Some(row) = self.rows.get_mut(self.cursor_row) {
            for cell in row.iter_mut().take(self.width).skip(self.cursor_col) {
                *cell = Cell::default();
            }
        }
    }

    /// Clear the current line from the start to the cursor.
    pub fn clear_line_to_cursor(&mut self) {
        if let Some(row) = self.rows.get_mut(self.cursor_row) {
            let end = self.cursor_col.min(self.width.saturating_sub(1)) + 1;
            for cell in row.iter_mut().take(end) {
                *cell = Cell::default();
            }
        }
    }

    /// Clear the entire current line.
    pub fn clear_line(&mut self) {
        if let Some(row) = self.rows.get_mut(self.cursor_row) {
            row.fill(Cell::default());
        }
    }

    /// Move the cursor to an absolute 0-based position.
    pub fn move_cursor(&mut self, row: usize, col: usize) {
        self.cursor_row = row.min(self.height.saturating_sub(1));
        self.cursor_col = col.min(self.width.saturating_sub(1));
    }

    /// Move the cursor by a relative offset.
    pub fn move_cursor_relative(&mut self, drow: isize, dcol: isize) {
        let row = self.cursor_row as isize + drow;
        let col = self.cursor_col as isize + dcol;
        self.cursor_row = row.clamp(0, self.height.saturating_sub(1) as isize) as usize;
        self.cursor_col = col.clamp(0, self.width.saturating_sub(1) as isize) as usize;
    }

    /// Move the cursor to the top-left corner.
    pub fn cursor_home(&mut self) {
        self.cursor_row = 0;
        self.cursor_col = 0;
    }

    /// Set the current drawing style.
    pub fn set_style(&mut self, style: CellStyle) {
        self.current_style = style;
    }

    /// Get the current drawing style.
    #[must_use]
    pub fn current_style(&self) -> CellStyle {
        self.current_style
    }

    /// Put a character at the cursor and advance the cursor.
    pub fn put_char(&mut self, ch: char) {
        if self.cursor_row >= self.height || self.width == 0 {
            return;
        }
        if self.cursor_col >= self.width {
            if !self.auto_wrap {
                return;
            }
            self.cursor_col = 0;
            self.line_feed();
        }
        self.rows[self.cursor_row][self.cursor_col] = Cell {
            ch,
            style: self.current_style,
        };
        self.cursor_col += 1;
        if self.cursor_col >= self.width && self.auto_wrap {
            self.cursor_col = 0;
            self.line_feed();
        }
    }

    /// Handle a carriage return (`\r`).
    pub fn carriage_return(&mut self) {
        self.cursor_col = 0;
    }

    /// Handle a line feed (`\n`).
    pub fn line_feed(&mut self) {
        let (_top, bottom) = self.scroll_region();
        if self.cursor_row >= bottom {
            self.scroll_up(1);
        } else {
            self.cursor_row += 1;
        }
    }

    /// Handle a backspace (`\b`).
    pub fn backspace(&mut self) {
        if self.cursor_col > 0 {
            self.cursor_col -= 1;
        }
    }

    /// Handle a horizontal tab (`\t`).
    pub fn tab(&mut self) {
        let next_tab = ((self.cursor_col / 8) + 1) * 8;
        self.cursor_col = next_tab.min(self.width.saturating_sub(1));
    }

    fn scroll_region(&self) -> (usize, usize) {
        self.scroll_region
            .unwrap_or((0, self.height.saturating_sub(1)))
    }

    fn in_scroll_region(&self) -> bool {
        let (top, bottom) = self.scroll_region();
        self.cursor_row >= top && self.cursor_row <= bottom
    }

    /// Scroll the active region up by `n` rows, moving the top row into scrollback.
    pub fn scroll_up(&mut self, n: usize) {
        let (top, bottom) = self.scroll_region();
        let region_height = bottom.saturating_sub(top).saturating_add(1);
        let n = n.min(region_height);
        for _ in 0..n {
            let line = self.rows.remove(top);
            if top == 0 {
                self.scrollback.push(line);
                if self.scrollback.len() > self.scrollback_limit {
                    self.scrollback.remove(0);
                }
            }
            self.rows.insert(bottom, vec![Cell::default(); self.width]);
        }
    }

    /// Scroll the active region down by `n` rows.
    pub fn scroll_down(&mut self, n: usize) {
        let (top, bottom) = self.scroll_region();
        let region_height = bottom.saturating_sub(top).saturating_add(1);
        let n = n.min(region_height);
        for _ in 0..n {
            self.rows.remove(bottom);
            self.rows.insert(top, vec![Cell::default(); self.width]);
        }
    }

    /// Set the vertical scrolling region (inclusive 0-based rows).
    ///
    /// An invalid region (e.g. top > bottom) is ignored.
    pub fn set_scroll_region(&mut self, top: usize, bottom: usize) {
        if top >= self.height || bottom >= self.height || top > bottom {
            self.scroll_region = None;
        } else {
            self.scroll_region = Some((top, bottom));
        }
    }

    /// Clear any active scroll region.
    pub fn clear_scroll_region(&mut self) {
        self.scroll_region = None;
    }

    /// Save the current cursor position and style.
    pub fn save_cursor(&mut self) {
        self.saved_cursor = Some((self.cursor_row, self.cursor_col, self.current_style));
    }

    /// Restore the previously saved cursor position and style.
    pub fn restore_cursor(&mut self) {
        if let Some((row, col, style)) = self.saved_cursor {
            self.cursor_row = row.min(self.height.saturating_sub(1));
            self.cursor_col = col.min(self.width.saturating_sub(1));
            self.current_style = style;
        }
    }

    /// Enable or disable automatic line wrapping.
    pub fn set_auto_wrap(&mut self, enable: bool) {
        self.auto_wrap = enable;
    }

    /// Show or hide the cursor.
    pub fn set_cursor_visible(&mut self, visible: bool) {
        self.cursor_visible = visible;
    }

    /// Return whether the cursor is visible.
    #[must_use]
    pub fn cursor_visible(&self) -> bool {
        self.cursor_visible
    }

    /// Erase parts of the display.
    ///
    /// - `0`: erase from cursor to end of screen.
    /// - `1`: erase from start of screen to cursor.
    /// - `2`: erase entire screen.
    /// - `3`: erase entire screen including scrollback.
    pub fn erase_display(&mut self, kind: u16) {
        match kind {
            0 => {
                self.clear_line_from_cursor();
                if self.cursor_row + 1 < self.height {
                    for row in self.rows.iter_mut().skip(self.cursor_row + 1) {
                        row.fill(Cell::default());
                    }
                }
            }
            1 => {
                if self.cursor_row > 0 {
                    for row in self.rows.iter_mut().take(self.cursor_row) {
                        row.fill(Cell::default());
                    }
                }
                self.clear_line_to_cursor();
            }
            2 | 3 => {
                for row in self.rows.iter_mut() {
                    row.fill(Cell::default());
                }
                if kind == 3 {
                    self.scrollback.clear();
                }
            }
            _ => {}
        }
    }

    /// Insert `n` blank lines at the cursor row, scrolling the region down.
    pub fn insert_lines(&mut self, n: usize) {
        let (_top, bottom) = self.scroll_region();
        if !self.in_scroll_region() {
            return;
        }
        let n = n.min(bottom - self.cursor_row + 1);
        for _ in 0..n {
            self.rows.remove(bottom);
            self.rows
                .insert(self.cursor_row, vec![Cell::default(); self.width]);
        }
    }

    /// Delete `n` lines at the cursor row, scrolling the region up.
    pub fn delete_lines(&mut self, n: usize) {
        let (_top, bottom) = self.scroll_region();
        if !self.in_scroll_region() {
            return;
        }
        let n = n.min(bottom - self.cursor_row + 1);
        for _ in 0..n {
            self.rows.remove(self.cursor_row);
            self.rows.insert(bottom, vec![Cell::default(); self.width]);
        }
    }

    /// Reverse index: move the cursor up, scrolling the region down if needed.
    pub fn reverse_index(&mut self) {
        let (top, _bottom) = self.scroll_region();
        if self.cursor_row == top {
            self.scroll_down(1);
        } else if self.cursor_row > 0 {
            self.cursor_row -= 1;
        }
    }

    /// Return a copy of the cell at the given position, if any.
    #[must_use]
    pub fn cell(&self, row: usize, col: usize) -> Option<Cell> {
        self.rows.get(row).and_then(|r| r.get(col).copied())
    }

    /// Return the current screen rows as strings.
    #[must_use]
    pub fn rows_as_strings(&self) -> Vec<String> {
        self.rows
            .iter()
            .map(|row| row.iter().map(|cell| cell.ch).collect())
            .collect()
    }

    /// Return visible lines, trimming trailing whitespace and empty rows.
    #[must_use]
    pub fn visible_lines(&self) -> Vec<String> {
        let mut lines: Vec<String> = self
            .rows_as_strings()
            .into_iter()
            .map(|line| line.trim_end().to_string())
            .collect();
        while let Some(last) = lines.last() {
            if last.is_empty() {
                lines.pop();
            } else {
                break;
            }
        }
        lines
    }

    /// Return the entire scrollback content as strings.
    #[must_use]
    pub fn scrollback_lines(&self) -> Vec<String> {
        self.scrollback
            .iter()
            .map(|row| row.iter().map(|cell| cell.ch).collect())
            .collect()
    }

    /// Return all content (scrollback + screen) as strings.
    #[must_use]
    pub fn all_lines(&self) -> Vec<String> {
        let mut lines = self.scrollback_lines();
        lines.extend(self.rows_as_strings());
        lines
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn assert_line_eq(s: &Screen, row: usize, expected: &str) {
        assert_eq!(
            s.rows_as_strings().get(row).map(String::as_str),
            Some(expected),
            "row {} mismatch",
            row
        );
    }

    #[test]
    fn test_new_screen() {
        let s = Screen::new(3, 2);
        assert_eq!(s.width(), 3);
        assert_eq!(s.height(), 2);
        assert_eq!(s.cell(0, 0), Some(Cell::default()));
    }

    #[test]
    fn test_put_char() {
        let mut s = Screen::new(4, 2);
        s.put_char('h');
        s.put_char('i');
        assert_eq!(s.cursor_col(), 2);
        assert_eq!(s.rows_as_strings(), vec!["hi  ", "    "]);
    }

    #[test]
    fn test_line_feed_and_scroll() {
        let mut s = Screen::new(10, 2);
        s.put_char('a');
        s.carriage_return();
        s.line_feed();
        s.put_char('b');
        s.carriage_return();
        s.line_feed();
        s.put_char('c');
        assert_eq!(s.rows_as_strings(), vec!["b         ", "c         "]);
        assert_eq!(s.scrollback_lines(), vec!["a         "]);
    }

    #[test]
    fn test_carriage_return() {
        let mut s = Screen::new(4, 1);
        s.put_char('a');
        s.put_char('b');
        s.carriage_return();
        s.put_char('x');
        assert_eq!(s.rows_as_strings(), vec!["xb  "]);
    }

    #[test]
    fn test_backspace() {
        let mut s = Screen::new(4, 1);
        s.put_char('a');
        s.put_char('b');
        s.backspace();
        s.put_char('x');
        assert_eq!(s.rows_as_strings(), vec!["ax  "]);
    }

    #[test]
    fn test_tab() {
        let mut s = Screen::new(10, 1);
        s.put_char('a');
        s.tab();
        s.put_char('b');
        assert_eq!(s.rows_as_strings(), vec!["a       b "]);
    }

    #[test]
    fn test_clear() {
        let mut s = Screen::new(4, 2);
        s.put_char('a');
        s.put_char('b');
        s.move_cursor(1, 1);
        s.clear();
        assert_eq!(s.cursor_row(), 0);
        assert_eq!(s.cursor_col(), 0);
        assert_eq!(s.rows_as_strings(), vec!["    ", "    "]);
    }

    #[test]
    fn test_clear_line() {
        let mut s = Screen::new(10, 1);
        s.put_char('a');
        s.put_char('b');
        s.put_char('c');
        s.put_char('d');
        s.move_cursor(0, 1);
        s.clear_line_from_cursor();
        assert_eq!(s.rows_as_strings(), vec!["a         "]);
    }

    #[test]
    fn test_resize_preserves_content() {
        let mut s = Screen::new(2, 2);
        s.put_char('a');
        s.put_char('b');
        s.resize(4, 3);
        assert_eq!(s.rows_as_strings(), vec!["ab  ", "    ", "    "]);
    }

    #[test]
    fn test_move_cursor() {
        let mut s = Screen::new(10, 10);
        s.move_cursor(3, 4);
        assert_eq!(s.cursor_row(), 3);
        assert_eq!(s.cursor_col(), 4);
        s.move_cursor_relative(-1, 2);
        assert_eq!(s.cursor_row(), 2);
        assert_eq!(s.cursor_col(), 6);
    }

    #[test]
    fn test_style_applied_to_cells() {
        let mut s = Screen::new(4, 1);
        let style = CellStyle {
            bold: true,
            fg: Rgb::new(255, 0, 0),
            ..CellStyle::default()
        };
        s.set_style(style);
        s.put_char('x');
        assert!(s.cell(0, 0).unwrap().style.bold);
        assert_eq!(s.cell(0, 0).unwrap().style.fg, Rgb::new(255, 0, 0));
    }

    #[test]
    fn test_backspace_at_origin() {
        let mut s = Screen::new(4, 1);
        s.backspace();
        assert_eq!(s.cursor_col(), 0);
    }

    #[test]
    fn test_tab_clamped_to_width() {
        let mut s = Screen::new(8, 1);
        s.move_cursor(0, 7);
        s.tab();
        assert_eq!(s.cursor_col(), 7);
    }

    #[test]
    fn test_clear_line_full() {
        let mut s = Screen::new(5, 1);
        s.put_char('a');
        s.put_char('b');
        s.put_char('c');
        s.move_cursor(0, 4);
        s.clear_line();
        assert_eq!(s.rows_as_strings(), vec!["     "]);
    }

    #[test]
    fn test_clear_line_to_cursor() {
        let mut s = Screen::new(5, 1);
        s.put_char('a');
        s.put_char('b');
        s.put_char('c');
        s.move_cursor(0, 1);
        s.clear_line_to_cursor();
        assert_eq!(s.rows_as_strings(), vec!["  c  "]);
    }

    #[test]
    fn test_put_char_wraps_to_next_line() {
        let mut s = Screen::new(3, 2);
        s.put_char('a');
        s.put_char('b');
        s.put_char('c');
        s.put_char('d');
        assert_eq!(s.cursor_row(), 1);
        assert_eq!(s.cursor_col(), 1);
        assert_eq!(s.rows_as_strings(), vec!["abc", "d  "]);
    }

    #[test]
    fn test_put_char_scrolls_at_bottom() {
        let mut s = Screen::new(3, 2);
        s.put_char('1');
        s.carriage_return();
        s.line_feed();
        s.put_char('2');
        s.carriage_return();
        s.line_feed();
        s.put_char('3');
        s.carriage_return();
        s.line_feed();
        s.put_char('4');
        assert_eq!(s.rows_as_strings(), vec!["3  ", "4  "]);
        assert_eq!(s.scrollback_lines(), vec!["1  ", "2  "]);
    }

    #[test]
    fn test_move_cursor_clamping() {
        let mut s = Screen::new(5, 3);
        s.move_cursor(100, 100);
        assert_eq!(s.cursor_row(), 2);
        assert_eq!(s.cursor_col(), 4);
        s.move_cursor_relative(-100, -100);
        assert_eq!(s.cursor_row(), 0);
        assert_eq!(s.cursor_col(), 0);
    }

    #[test]
    fn test_resize_smaller() {
        let mut s = Screen::new(4, 3);
        s.put_char('a');
        s.put_char('b');
        s.put_char('c');
        s.put_char('d');
        s.resize(2, 2);
        assert_eq!(s.rows_as_strings(), vec!["ab", "  "]);
        assert_eq!(s.cursor_col(), 0);
        assert_eq!(s.cursor_row(), 1);
    }

    #[test]
    fn test_resize_larger() {
        let mut s = Screen::new(2, 2);
        s.put_char('a');
        s.put_char('b');
        s.resize(4, 3);
        assert_eq!(s.rows_as_strings(), vec!["ab  ", "    ", "    "]);
    }

    #[test]
    fn test_resize_zero_dimension() {
        let mut s = Screen::new(2, 2);
        s.resize(0, 5);
        assert_eq!(s.width(), 0);
        assert_eq!(s.height(), 5);
        s.resize(5, 0);
        assert_eq!(s.width(), 5);
        assert_eq!(s.height(), 0);
    }

    #[test]
    fn test_scrollback_limit() {
        let mut s = Screen::new(2, 1);
        for i in 0usize..20_000 {
            s.put_char(char::from(b'a' + ((i % 26) as u8)));
            s.carriage_return();
            s.line_feed();
        }
        assert_eq!(s.scrollback_lines().len(), 10_000);
    }

    #[test]
    fn test_visible_lines_trims_trailing_blank_rows() {
        let mut s = Screen::new(5, 4);
        s.put_char('a');
        assert_eq!(s.visible_lines(), vec!["a"]);
    }

    #[test]
    fn test_all_lines_includes_scrollback() {
        let mut s = Screen::new(2, 1);
        s.put_char('a');
        s.carriage_return();
        s.line_feed();
        s.put_char('b');
        let lines = s.all_lines();
        assert_eq!(lines.len(), 2);
        assert!(lines.iter().any(|l| l.contains('a')));
        assert!(lines.iter().any(|l| l.contains('b')));
    }

    #[test]
    fn test_scroll_region_restricts_scrolling() {
        let mut s = Screen::new(4, 6);
        // Fill rows 0..5 with markers.
        for r in 0..5 {
            s.move_cursor(r, 0);
            s.put_char(char::from_u32('a' as u32 + r as u32).unwrap());
        }
        s.set_scroll_region(1, 3);
        // Move cursor inside region and scroll up.
        s.move_cursor(3, 0);
        s.line_feed();
        // Top row outside region unchanged.
        assert_line_eq(&s, 0, "a   ");
        // Region content shifts up; top line of region (b) is scrolled out.
        assert_line_eq(&s, 1, "c   ");
        assert_line_eq(&s, 2, "d   ");
        assert_line_eq(&s, 3, "    ");
        // Row below region unchanged.
        assert_line_eq(&s, 4, "e   ");
    }

    #[test]
    fn test_insert_and_delete_lines() {
        let mut s = Screen::new(4, 5);
        for r in 0..4 {
            s.move_cursor(r, 0);
            s.put_char(char::from_u32('a' as u32 + r as u32).unwrap());
        }
        s.set_scroll_region(0, 3);
        s.move_cursor(1, 0);
        s.insert_lines(2);
        // Two blank lines inserted at cursor; bottom two lines are pushed out.
        assert_line_eq(&s, 0, "a   ");
        assert_line_eq(&s, 1, "    ");
        assert_line_eq(&s, 2, "    ");
        assert_line_eq(&s, 3, "b   ");
        assert_line_eq(&s, 4, "    ");

        s.move_cursor(1, 0);
        s.delete_lines(1);
        // Cursor line removed, region lines below shift up, bottom filled blank.
        assert_line_eq(&s, 0, "a   ");
        assert_line_eq(&s, 1, "    ");
        assert_line_eq(&s, 2, "b   ");
        assert_line_eq(&s, 3, "    ");
        assert_line_eq(&s, 4, "    ");
    }

    #[test]
    fn test_reverse_index_scrolls_region_down() {
        let mut s = Screen::new(4, 5);
        for r in 0..5 {
            s.move_cursor(r, 0);
            s.put_char(char::from_u32('a' as u32 + r as u32).unwrap());
        }
        s.set_scroll_region(1, 3);
        s.move_cursor(1, 0);
        s.reverse_index();
        assert_line_eq(&s, 0, "a   ");
        assert_line_eq(&s, 1, "    ");
        assert_line_eq(&s, 2, "b   ");
        assert_line_eq(&s, 3, "c   ");
        assert_line_eq(&s, 4, "e   ");
    }

    #[test]
    fn test_save_restore_cursor() {
        let mut s = Screen::new(10, 5);
        s.move_cursor(2, 3);
        s.save_cursor();
        s.move_cursor(4, 7);
        s.restore_cursor();
        assert_eq!(s.cursor_row(), 2);
        assert_eq!(s.cursor_col(), 3);
    }

    #[test]
    fn test_indexed_color_bright_palette() {
        // Bright colors (indices 8..=15) must differ from the dark variants.
        assert_eq!(Rgb::indexed(1), Rgb::new(0x80, 0x00, 0x00));
        assert_eq!(Rgb::indexed(9), Rgb::new(0xff, 0x00, 0x00));
        assert_eq!(Rgb::indexed(10), Rgb::new(0x00, 0xff, 0x00));
        assert_eq!(Rgb::indexed(15), Rgb::new(0xff, 0xff, 0xff));
    }

    #[test]
    fn test_indexed_grayscale() {
        assert_eq!(Rgb::indexed(232), Rgb::new(8, 8, 8));
        assert_eq!(Rgb::indexed(255), Rgb::new(238, 238, 238));
    }

    #[test]
    fn test_indexed_cube_bounds() {
        // First and last entries of the color cube.
        assert_eq!(Rgb::indexed(16), Rgb::new(0, 0, 0));
        assert_eq!(Rgb::indexed(231), Rgb::new(0xff, 0xff, 0xff));
    }

    #[test]
    fn prop_cell_access_is_in_bounds() {
        fn prop(width: u8, height: u8) -> bool {
            let width = width.max(1) as usize;
            let height = height.max(1) as usize;
            let s = Screen::new(width, height);
            (0..height).all(|r| (0..width).all(|c| s.cell(r, c).is_some()))
                && s.cell(height, 0).is_none()
                && s.cell(0, width).is_none()
        }
        quickcheck::quickcheck(prop as fn(u8, u8) -> bool);
    }

    #[test]
    fn prop_cursor_stays_in_bounds_after_put() {
        fn prop(ch: char) -> bool {
            let mut s = Screen::new(5, 3);
            s.put_char(ch);
            s.cursor_row() < s.height() && s.cursor_col() < s.width()
        }
        quickcheck::quickcheck(prop as fn(char) -> bool);
    }

    #[test]
    fn prop_visible_lines_never_exceed_height() {
        fn prop(seed: Vec<char>) -> bool {
            let mut s = Screen::new(10, 5);
            for ch in seed.iter().take(100) {
                s.put_char(*ch);
            }
            s.visible_lines().len() <= s.height()
        }
        quickcheck::quickcheck(prop as fn(Vec<char>) -> bool);
    }

    #[test]
    fn prop_resize_preserves_cursor_bounds() {
        fn prop(w1: u8, h1: u8, w2: u8, h2: u8) -> bool {
            let mut s = Screen::new(w1.max(1) as usize, h1.max(1) as usize);
            s.put_char('x');
            s.resize(w2.max(1) as usize, h2.max(1) as usize);
            s.cursor_row() < s.height() && s.cursor_col() < s.width()
        }
        quickcheck::quickcheck(prop as fn(u8, u8, u8, u8) -> bool);
    }
}
