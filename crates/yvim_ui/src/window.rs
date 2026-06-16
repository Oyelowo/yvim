//! Window definitions.

/// Unique window ID.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct WindowId(pub u64);

/// Cursor position within a buffer.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub struct CursorPosition {
    pub line: usize,
    pub col: usize,
    pub col_display: usize,
}

/// View state: what part of buffer is visible.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub struct ViewState {
    pub top_line: usize,
    pub left_col: usize,
    pub cursor: CursorPosition,
    pub want_col: Option<usize>,
}

/// Per-window options.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct WindowOptions {
    pub wrap: bool,
    pub linebreak: bool,
    pub number: bool,
    pub relativenumber: bool,
    pub cursorline: bool,
    pub cursorcolumn: bool,
    pub list: bool,
    pub spell: bool,
    pub foldenable: bool,
}

impl Default for WindowOptions {
    fn default() -> Self {
        Self {
            wrap: false,
            linebreak: false,
            number: true,
            relativenumber: false,
            cursorline: true,
            cursorcolumn: false,
            list: false,
            spell: false,
            foldenable: true,
        }
    }
}

/// Float window configuration.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct FloatConfig {
    pub row: usize,
    pub col: usize,
    pub width: usize,
    pub height: usize,
    pub anchor: Anchor,
    pub border: BorderStyle,
    pub zindex: u32,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Anchor {
    NorthWest,
    NorthEast,
    SouthWest,
    SouthEast,
    North,
    South,
    West,
    East,
    Center,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BorderStyle {
    None,
    Single,
    Double,
    Rounded,
    Solid,
    Shadow,
}

/// A window displaying a buffer.
#[derive(Clone)]
pub struct Window {
    pub id: WindowId,
    pub buffer_id: u64,
    pub x: usize,
    pub y: usize,
    pub width: usize,
    pub height: usize,
    pub view: ViewState,
    pub options: WindowOptions,
    pub float_config: Option<FloatConfig>,
    pub statusline_height: usize,
    pub winbar_height: usize,
    pub terminal_id: Option<u64>,
}

impl Window {
    pub fn new(
        id: WindowId,
        buffer_id: u64,
        x: usize,
        y: usize,
        width: usize,
        height: usize,
    ) -> Self {
        Self {
            id,
            buffer_id,
            x,
            y,
            width,
            height,
            view: ViewState::default(),
            options: WindowOptions::default(),
            float_config: None,
            statusline_height: 1,
            winbar_height: 0,
            terminal_id: None,
        }
    }

    pub fn content_height(&self) -> usize {
        self.height
            .saturating_sub(self.statusline_height + self.winbar_height)
    }

    pub fn content_y(&self) -> usize {
        self.y + self.winbar_height
    }

    pub fn move_cursor_to(&mut self, line: usize, col: usize) {
        self.view.cursor.line = line;
        self.view.cursor.col = col;
        self.ensure_cursor_visible();
    }

    pub fn ensure_cursor_visible(&mut self) {
        let ch = self.content_height();
        if self.view.cursor.line < self.view.top_line {
            self.view.top_line = self.view.cursor.line;
        } else if self.view.cursor.line >= self.view.top_line.saturating_add(ch) {
            self.view.top_line = self.view.cursor.line.saturating_sub(ch.saturating_sub(1));
        }
    }

    pub fn scroll_up(&mut self, lines: usize) {
        self.view.top_line = self.view.top_line.saturating_sub(lines);
    }

    pub fn scroll_down(&mut self, lines: usize, buffer_lines: usize) {
        let max_top = buffer_lines.saturating_sub(self.content_height());
        self.view.top_line = (self.view.top_line + lines).min(max_top);
    }
}
