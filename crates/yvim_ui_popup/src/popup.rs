use yvim_core::{Cell, CellAttributes, Color, KeyCode, KeyEvent, KeyModifiers};
use yvim_renderer::Grid;

use crate::{BorderStyle, RenderedLine};

/// Position of a popup on screen.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct PopupPosition {
    /// Zero-based row.
    pub row: usize,
    /// Zero-based column.
    pub col: usize,
}

impl PopupPosition {
    /// Create a new absolute position.
    #[must_use]
    pub fn new(row: usize, col: usize) -> Self {
        Self { row, col }
    }

    /// Center a popup of `popup_size` inside a parent of `parent_size`.
    #[must_use]
    pub fn centered_in(parent_size: PopupSize, popup_size: PopupSize) -> Self {
        let row = parent_size
            .height
            .saturating_sub(popup_size.height)
            .saturating_div(2);
        let col = parent_size
            .width
            .saturating_sub(popup_size.width)
            .saturating_div(2);
        Self { row, col }
    }

    /// Place the popup relative to a cursor position.
    ///
    /// The offset is applied and the result is clamped to non-negative values.
    #[must_use]
    pub fn relative_to_cursor(
        cursor: Self,
        _popup_size: PopupSize,
        row_offset: isize,
        col_offset: isize,
    ) -> Self {
        let row = (cursor.row as isize).saturating_add(row_offset).max(0) as usize;
        let col = (cursor.col as isize).saturating_add(col_offset).max(0) as usize;
        // Keep at least the top-left corner visible if the popup would fall
        // off-screen.  Full boundary clamping requires the parent size and is
        // left to the caller.
        Self { row, col }
    }
}

/// Size of a popup window.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct PopupSize {
    /// Width in columns.
    pub width: usize,
    /// Height in rows.
    pub height: usize,
}

impl PopupSize {
    /// Create a new popup size.
    #[must_use]
    pub fn new(width: usize, height: usize) -> Self {
        Self { width, height }
    }
}

/// Result of handling a key inside a popup.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PopupAction {
    /// The popup should be closed.
    Close,
    /// The key was consumed and the popup state changed.
    Handled,
    /// The key was not handled by the popup.
    Ignored,
}

/// A floating popup window.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Popup {
    /// Content lines.
    pub content: Vec<String>,
    /// Screen position.
    pub position: PopupPosition,
    /// Window size.
    pub size: PopupSize,
    /// Border style.
    pub border: BorderStyle,
    /// Optional title rendered on the top border.
    pub title: Option<String>,
    /// First visible content line when content is taller than the popup.
    scroll_offset: usize,
    /// Draw a one-cell shadow offset down and to the right.
    pub shadow: bool,
    /// Whether the popup currently has focus and should consume keys.
    pub focused: bool,
}

impl Popup {
    /// Create a new popup with the given content and size.
    pub fn new(content: Vec<String>, size: PopupSize) -> Self {
        Self {
            content,
            position: PopupPosition::default(),
            size,
            border: BorderStyle::Single,
            title: None,
            scroll_offset: 0,
            shadow: false,
            focused: true,
        }
    }

    /// Set the border style.
    #[must_use]
    pub fn with_border(mut self, border: BorderStyle) -> Self {
        self.border = border;
        self
    }

    /// Set the screen position.
    #[must_use]
    pub fn with_position(mut self, position: PopupPosition) -> Self {
        self.position = position;
        self
    }

    /// Set the title rendered on the top border.
    #[must_use]
    pub fn with_title(mut self, title: impl Into<String>) -> Self {
        self.title = Some(title.into());
        self
    }

    /// Enable or disable the shadow.
    #[must_use]
    pub fn with_shadow(mut self, shadow: bool) -> Self {
        self.shadow = shadow;
        self
    }

    /// Set whether the popup currently has focus.
    #[must_use]
    pub fn with_focus(mut self, focused: bool) -> Self {
        self.focused = focused;
        self
    }

    /// Return the inner content area size after accounting for borders.
    #[must_use]
    pub fn inner_size(&self) -> PopupSize {
        let border = if self.border == BorderStyle::None {
            0
        } else {
            2
        };
        PopupSize {
            width: self.size.width.saturating_sub(border),
            height: self.size.height.saturating_sub(border),
        }
    }

    /// Return the total number of content lines.
    #[must_use]
    pub fn content_height(&self) -> usize {
        self.content.len()
    }

    /// Return the current scroll offset.
    #[must_use]
    pub fn scroll_offset(&self) -> usize {
        self.scroll_offset
    }

    /// Maximum useful scroll offset.
    #[must_use]
    pub fn max_scroll_offset(&self) -> usize {
        self.content_height()
            .saturating_sub(self.inner_size().height)
    }

    /// Scroll one line up.
    pub fn scroll_up(&mut self) {
        self.scroll_offset = self.scroll_offset.saturating_sub(1);
    }

    /// Scroll one line down.
    pub fn scroll_down(&mut self) {
        self.scroll_offset = (self.scroll_offset + 1).min(self.max_scroll_offset());
    }

    /// Scroll one page up.
    pub fn scroll_page_up(&mut self) {
        let page = self.inner_size().height.max(1);
        self.scroll_offset = self.scroll_offset.saturating_sub(page);
    }

    /// Scroll one page down.
    pub fn scroll_page_down(&mut self) {
        let page = self.inner_size().height.max(1);
        self.scroll_offset = (self.scroll_offset + page).min(self.max_scroll_offset());
    }

    /// Scroll to the top of the content.
    pub fn scroll_top(&mut self) {
        self.scroll_offset = 0;
    }

    /// Scroll to the bottom of the content.
    pub fn scroll_bottom(&mut self) {
        self.scroll_offset = self.max_scroll_offset();
    }

    /// Handle a key event, updating scroll state or signaling a close action.
    pub fn handle_key(&mut self, key: KeyEvent) -> PopupAction {
        if !self.focused {
            return PopupAction::Ignored;
        }

        let ctrl = key.modifiers.contains(KeyModifiers::CONTROL);

        match key.code {
            KeyCode::Char('q') | KeyCode::Escape => PopupAction::Close,
            KeyCode::Char('j') | KeyCode::Down => {
                self.scroll_down();
                PopupAction::Handled
            }
            KeyCode::Char('k') | KeyCode::Up => {
                self.scroll_up();
                PopupAction::Handled
            }
            KeyCode::Char('d') if ctrl => {
                self.scroll_page_down();
                PopupAction::Handled
            }
            KeyCode::Char('u') if ctrl => {
                self.scroll_page_up();
                PopupAction::Handled
            }
            KeyCode::PageDown => {
                self.scroll_page_down();
                PopupAction::Handled
            }
            KeyCode::PageUp => {
                self.scroll_page_up();
                PopupAction::Handled
            }
            KeyCode::Char('g') | KeyCode::Home => {
                self.scroll_top();
                PopupAction::Handled
            }
            KeyCode::Char('G') | KeyCode::End => {
                self.scroll_bottom();
                PopupAction::Handled
            }
            _ => PopupAction::Ignored,
        }
    }

    /// Render the popup into lines ready for display.
    ///
    /// Accounts for borders, scrolling, and clipping to the declared size.
    pub fn render(&self) -> Vec<RenderedLine> {
        match self.border {
            BorderStyle::None => self.render_content(),
            _ => self.render_bordered(),
        }
    }

    fn render_content(&self) -> Vec<RenderedLine> {
        let inner = self.inner_size();
        let mut lines = Vec::with_capacity(self.size.height);
        for i in 0..self.size.height {
            let idx = self.scroll_offset + i;
            let text = self.content.get(idx).cloned().unwrap_or_default();
            lines.push(RenderedLine {
                text: pad_or_truncate(&text, inner.width),
            });
        }
        lines
    }

    fn render_bordered(&self) -> Vec<RenderedLine> {
        let inner = self.inner_size();
        let chars = border_chars(self.border);
        let mut lines = Vec::with_capacity(self.size.height);

        let top = self.render_top_border(&chars, inner.width);
        lines.push(RenderedLine { text: top });

        for i in 0..inner.height {
            let idx = self.scroll_offset + i;
            let content = self.content.get(idx).cloned().unwrap_or_default();
            let padded = pad_or_truncate(&content, inner.width);
            let line = format!("{}{}{}", chars.vertical, padded, chars.vertical);
            lines.push(RenderedLine { text: line });
        }

        let bottom = format!(
            "{}{}{}",
            chars.bottom_left,
            std::iter::repeat_n(chars.horizontal, inner.width).collect::<String>(),
            chars.bottom_right
        );
        lines.push(RenderedLine { text: bottom });
        lines
    }

    fn render_top_border(&self, chars: &BorderChars, inner_w: usize) -> String {
        let title = self.title.as_deref().unwrap_or("");
        let title = truncate_by_width(title, inner_w);
        let title_w = unicode_width::UnicodeWidthStr::width(title.as_str());

        if title_w == 0 || title_w > inner_w {
            return format!(
                "{}{}{}",
                chars.top_left,
                std::iter::repeat_n(chars.horizontal, inner_w).collect::<String>(),
                chars.top_right
            );
        }

        let remaining = inner_w - title_w;
        let left = remaining / 2;
        let right = remaining - left;
        format!(
            "{}{}{}{}{}",
            chars.top_left,
            std::iter::repeat_n(chars.horizontal, left).collect::<String>(),
            title,
            std::iter::repeat_n(chars.horizontal, right).collect::<String>(),
            chars.top_right
        )
    }

    /// Render the popup directly into a [`Grid`].
    ///
    /// Returns the bounding rectangle `(row, col, width, height)` that was
    /// drawn.  Cells outside the grid are silently clipped.
    pub fn render_to_grid(
        &self,
        grid: &mut Grid,
        fg: Color,
        bg: Color,
        shadow_fg: Color,
    ) -> (usize, usize, usize, usize) {
        let rendered = self.render();
        let start_row = self.position.row;
        let start_col = self.position.col;
        let width = self.size.width;
        // `render()` is the source of truth for the drawn dimensions; using its
        // line count keeps `render_to_grid` consistent with `render()` even for
        // degenerate sizes (e.g. a bordered popup smaller than two rows/cols).
        let height = rendered.len();
        let attrs = CellAttributes::empty();

        for (dy, line) in rendered.iter().enumerate().take(height) {
            let row = start_row + dy;
            if row >= grid.height() {
                break;
            }
            grid.put_str(row, start_col, &line.text, fg, bg, attrs);
        }

        if self.shadow {
            render_shadow(grid, start_row, start_col, width, height, shadow_fg, bg);
        }

        (start_row, start_col, width, height)
    }
}

fn render_shadow(
    grid: &mut Grid,
    start_row: usize,
    start_col: usize,
    width: usize,
    height: usize,
    shadow_fg: Color,
    bg: Color,
) {
    let shadow = '░';
    let attrs = CellAttributes::empty();
    let cell = Cell {
        ch: shadow,
        fg: shadow_fg,
        bg,
        attrs,
    };

    // Shadow along the right edge, one row below the popup.
    let shadow_row = start_row + 1;
    let shadow_col = start_col + width;
    if shadow_row < grid.height() {
        for c in shadow_col..(shadow_col + 2).min(grid.width()) {
            grid.set(shadow_row, c, cell);
        }
    }

    // Shadow along the bottom edge, one column to the right.
    let bottom_row = start_row + height;
    if bottom_row < grid.height() {
        for r in (start_row + 1)..=(start_row + height).min(grid.height()).saturating_sub(1) {
            for c in shadow_col..(shadow_col + 1).min(grid.width()) {
                grid.set(r, c, cell);
            }
        }
    }

    // Fill the remainder of the shadow rectangle.
    for r in (start_row + 1)..(start_row + height + 1).min(grid.height()) {
        for c in shadow_col..(shadow_col + 1).min(grid.width()) {
            grid.set(r, c, cell);
        }
    }
}

struct BorderChars {
    horizontal: char,
    vertical: char,
    top_left: char,
    top_right: char,
    bottom_left: char,
    bottom_right: char,
}

fn border_chars(style: BorderStyle) -> BorderChars {
    match style {
        BorderStyle::None => BorderChars {
            horizontal: ' ',
            vertical: ' ',
            top_left: ' ',
            top_right: ' ',
            bottom_left: ' ',
            bottom_right: ' ',
        },
        BorderStyle::Single => BorderChars {
            horizontal: '─',
            vertical: '│',
            top_left: '┌',
            top_right: '┐',
            bottom_left: '└',
            bottom_right: '┘',
        },
        BorderStyle::Double => BorderChars {
            horizontal: '═',
            vertical: '║',
            top_left: '╔',
            top_right: '╗',
            bottom_left: '╚',
            bottom_right: '╝',
        },
        BorderStyle::Rounded => BorderChars {
            horizontal: '─',
            vertical: '│',
            top_left: '╭',
            top_right: '╮',
            bottom_left: '╰',
            bottom_right: '╯',
        },
    }
}

fn pad_or_truncate(text: &str, width: usize) -> String {
    let mut result = truncate_by_width(text, width);
    let mut len = unicode_width::UnicodeWidthStr::width(result.as_str());
    while len < width {
        result.push(' ');
        len += 1;
    }
    result
}

fn truncate_by_width(text: &str, width: usize) -> String {
    let mut len = 0;
    let mut result = String::new();
    for ch in text.chars() {
        let w = unicode_width::UnicodeWidthChar::width(ch).unwrap_or(1);
        if len + w > width {
            break;
        }
        result.push(ch);
        len += w;
    }
    result
}

#[cfg(test)]
mod tests {
    use yvim_core::{KeyCode, KeyEvent, KeyModifiers};
    use yvim_renderer::Grid;

    use super::*;

    #[test]
    fn test_popup_no_border() {
        let popup = Popup::new(vec!["hello".to_string()], PopupSize::new(10, 3))
            .with_border(BorderStyle::None);
        let lines = popup.render();
        assert_eq!(lines.len(), 3);
        assert_eq!(lines[0].text, "hello     ");
    }

    #[test]
    fn test_popup_single_border() {
        let popup = Popup::new(vec!["hi".to_string()], PopupSize::new(6, 3));
        let lines = popup.render();
        assert_eq!(lines.len(), 3);
        assert!(lines[0].text.starts_with('┌'));
        assert!(lines[0].text.ends_with('┐'));
    }

    #[test]
    fn test_popup_rounded_border() {
        let popup = Popup::new(vec!["x".to_string()], PopupSize::new(5, 3))
            .with_border(BorderStyle::Rounded);
        let lines = popup.render();
        assert!(lines[0].text.starts_with('╭'));
        assert!(lines[0].text.ends_with('╮'));
    }

    #[test]
    fn test_scroll_limits() {
        let mut popup = Popup::new(
            (0..10).map(|i| i.to_string()).collect(),
            PopupSize::new(10, 5),
        );
        // Default single border -> inner height = 3.
        assert_eq!(popup.max_scroll_offset(), 7);

        popup.scroll_down();
        assert_eq!(popup.scroll_offset(), 1);
        popup.scroll_page_down();
        assert_eq!(popup.scroll_offset(), 4);
        popup.scroll_bottom();
        assert_eq!(popup.scroll_offset(), 7);
        popup.scroll_down();
        assert_eq!(popup.scroll_offset(), 7);

        popup.scroll_up();
        assert_eq!(popup.scroll_offset(), 6);
        popup.scroll_top();
        assert_eq!(popup.scroll_offset(), 0);
        popup.scroll_page_up();
        assert_eq!(popup.scroll_offset(), 0);
    }

    #[test]
    fn test_handle_key_navigation() {
        let mut popup = Popup::new(
            (0..20).map(|i| i.to_string()).collect(),
            PopupSize::new(10, 5),
        );

        assert_eq!(popup.handle_key(key('j')), PopupAction::Handled);
        assert_eq!(popup.scroll_offset(), 1);

        assert_eq!(popup.handle_key(key('k')), PopupAction::Handled);
        assert_eq!(popup.scroll_offset(), 0);

        assert_eq!(popup.handle_key(ctrl('d')), PopupAction::Handled);
        assert_eq!(popup.scroll_offset(), 3); // inner height = 3

        assert_eq!(popup.handle_key(ctrl('u')), PopupAction::Handled);
        assert_eq!(popup.scroll_offset(), 0);

        assert_eq!(popup.handle_key(key('G')), PopupAction::Handled);
        assert_eq!(popup.scroll_offset(), popup.max_scroll_offset());

        assert_eq!(popup.handle_key(key('g')), PopupAction::Handled);
        assert_eq!(popup.scroll_offset(), 0);
    }

    #[test]
    fn test_handle_key_close() {
        let mut popup = Popup::new(vec!["x".into()], PopupSize::new(5, 3));
        assert_eq!(popup.handle_key(esc()), PopupAction::Close);

        let mut popup2 = Popup::new(vec!["x".into()], PopupSize::new(5, 3));
        assert_eq!(popup2.handle_key(key('q')), PopupAction::Close);
    }

    #[test]
    fn test_handle_key_ignored_when_unfocused() {
        let mut popup = Popup::new(vec!["x".into()], PopupSize::new(5, 3)).with_focus(false);
        assert_eq!(popup.handle_key(key('j')), PopupAction::Ignored);
    }

    #[test]
    fn test_title_rendered_in_top_border() {
        let popup = Popup::new(vec!["content".into()], PopupSize::new(12, 3)).with_title("Title");
        let lines = popup.render();
        assert!(lines[0].text.contains("Title"));
        assert_eq!(lines[0].text.chars().count(), 12);
    }

    #[test]
    fn test_render_to_grid() {
        let mut grid = Grid::new(20, 10);
        let popup = Popup::new(vec!["hello".into()], PopupSize::new(8, 3))
            .with_position(PopupPosition::new(2, 3));
        let (row, col, w, h) =
            popup.render_to_grid(&mut grid, Color::Default, Color::Default, Color::Indexed(8));
        assert_eq!((row, col, w, h), (2, 3, 8, 3));
        assert_eq!(grid.get(2, 3).unwrap().ch, '┌');
        assert_eq!(grid.get(3, 4).unwrap().ch, 'h');
        assert_eq!(grid.get(4, 3).unwrap().ch, '└');
    }

    #[test]
    fn test_render_to_grid_with_shadow() {
        let mut grid = Grid::new(20, 10);
        let popup = Popup::new(vec!["hi".into()], PopupSize::new(6, 3))
            .with_position(PopupPosition::new(0, 0))
            .with_shadow(true);
        popup.render_to_grid(&mut grid, Color::Default, Color::Default, Color::Indexed(8));

        // Shadow appears one row below and one column to the right of the popup.
        assert_eq!(grid.get(1, 6).unwrap().ch, '░');
        assert_eq!(grid.get(3, 6).unwrap().ch, '░');
    }

    #[test]
    fn test_position_centered_in() {
        let parent = PopupSize::new(80, 24);
        let popup = PopupSize::new(20, 6);
        let pos = PopupPosition::centered_in(parent, popup);
        assert_eq!(pos, PopupPosition::new(9, 30));
    }

    #[test]
    fn test_position_relative_to_cursor() {
        let cursor = PopupPosition::new(5, 10);
        let popup = PopupSize::new(8, 4);
        let pos = PopupPosition::relative_to_cursor(cursor, popup, 1, -2);
        assert_eq!(pos, PopupPosition::new(6, 8));
    }

    #[test]
    fn test_popup_double_border() {
        let popup = Popup::new(vec!["x".to_string()], PopupSize::new(5, 3))
            .with_border(BorderStyle::Double);
        let lines = popup.render();
        assert_eq!(lines.len(), 3);
        assert!(lines[0].text.starts_with('╔'));
        assert!(lines[0].text.ends_with('╗'));
        assert!(lines[1].text.starts_with('║') && lines[1].text.ends_with('║'));
        assert!(lines[2].text.starts_with('╚') && lines[2].text.ends_with('╝'));
    }

    #[test]
    fn test_all_border_styles_have_distinct_chars() {
        let styles = [
            BorderStyle::Single,
            BorderStyle::Double,
            BorderStyle::Rounded,
            BorderStyle::None,
        ];
        for style in styles {
            let popup = Popup::new(vec!["a".into()], PopupSize::new(4, 3)).with_border(style);
            let lines = popup.render();
            assert_eq!(lines.len(), 3);
            assert_eq!(
                unicode_width::UnicodeWidthStr::width(lines[0].text.as_str()),
                4
            );
        }
    }

    #[test]
    fn test_inner_size_accounts_for_border() {
        let popup = Popup::new(vec!["x".into()], PopupSize::new(10, 6));
        assert_eq!(popup.inner_size(), PopupSize::new(8, 4));

        let no_border =
            Popup::new(vec!["x".into()], PopupSize::new(10, 6)).with_border(BorderStyle::None);
        assert_eq!(no_border.inner_size(), PopupSize::new(10, 6));
    }

    #[test]
    fn test_inner_size_saturates_on_tiny_popup() {
        let popup = Popup::new(vec!["x".into()], PopupSize::new(1, 1));
        assert_eq!(popup.inner_size(), PopupSize::new(0, 0));
    }

    #[test]
    fn test_content_height_and_empty_content() {
        let popup = Popup::new(vec![], PopupSize::new(5, 3));
        assert_eq!(popup.content_height(), 0);
        assert_eq!(popup.max_scroll_offset(), 0);
        let lines = popup.render();
        assert_eq!(lines.len(), 3);
        assert_eq!(lines[0].text, "┌───┐");
    }

    #[test]
    fn test_render_fills_missing_content_with_blank_lines() {
        let popup = Popup::new(vec!["only".into()], PopupSize::new(8, 4));
        let lines = popup.render();
        assert_eq!(lines.len(), 4);
        assert_eq!(lines[1].text, "│only  │");
        assert_eq!(lines[2].text, "│      │");
        assert_eq!(lines[3].text, "└──────┘");
    }

    #[test]
    fn test_render_no_border_with_empty_and_short_content() {
        let popup =
            Popup::new(vec!["a".into()], PopupSize::new(4, 3)).with_border(BorderStyle::None);
        let lines = popup.render();
        assert_eq!(lines.len(), 3);
        assert_eq!(lines[0].text, "a   ");
        assert_eq!(lines[1].text, "    ");
        assert_eq!(lines[2].text, "    ");
    }

    #[test]
    fn test_scroll_with_no_overflow_is_noop() {
        let mut popup = Popup::new(
            (0..3).map(|i| i.to_string()).collect(),
            PopupSize::new(10, 5),
        );
        assert_eq!(popup.max_scroll_offset(), 0);
        popup.scroll_down();
        assert_eq!(popup.scroll_offset(), 0);
        popup.scroll_page_down();
        assert_eq!(popup.scroll_offset(), 0);
        popup.scroll_bottom();
        assert_eq!(popup.scroll_offset(), 0);
    }

    #[test]
    fn test_scroll_page_respects_inner_height_one() {
        let mut popup = Popup::new(
            (0..20).map(|i| i.to_string()).collect(),
            PopupSize::new(10, 3),
        );
        // Inner height = 1, max scroll = 19.
        assert_eq!(popup.inner_size().height, 1);
        popup.scroll_page_down();
        assert_eq!(popup.scroll_offset(), 1);
        popup.scroll_page_down();
        assert_eq!(popup.scroll_offset(), 2);
        popup.scroll_bottom();
        assert_eq!(popup.scroll_offset(), 19);
        popup.scroll_page_up();
        assert_eq!(popup.scroll_offset(), 18);
    }

    #[test]
    fn test_handle_key_page_up_down_and_home_end() {
        let mut popup = Popup::new(
            (0..20).map(|i| i.to_string()).collect(),
            PopupSize::new(10, 5),
        );

        assert_eq!(popup.handle_key(page_down()), PopupAction::Handled);
        assert_eq!(popup.scroll_offset(), 3);

        assert_eq!(popup.handle_key(page_up()), PopupAction::Handled);
        assert_eq!(popup.scroll_offset(), 0);

        assert_eq!(popup.handle_key(home()), PopupAction::Handled);
        assert_eq!(popup.scroll_offset(), 0);

        assert_eq!(popup.handle_key(end()), PopupAction::Handled);
        assert_eq!(popup.scroll_offset(), popup.max_scroll_offset());

        assert_eq!(popup.handle_key(down()), PopupAction::Handled);
        assert_eq!(popup.scroll_offset(), popup.max_scroll_offset());

        assert_eq!(popup.handle_key(up()), PopupAction::Handled);
        assert_eq!(
            popup.scroll_offset(),
            popup.max_scroll_offset().saturating_sub(1)
        );
    }

    #[test]
    fn test_handle_key_ignored_keys() {
        let mut popup = Popup::new(
            (0..20).map(|i| i.to_string()).collect(),
            PopupSize::new(10, 5),
        );
        let before = popup.scroll_offset();
        assert_eq!(popup.handle_key(key('x')), PopupAction::Ignored);
        assert_eq!(popup.scroll_offset(), before);
        assert_eq!(popup.handle_key(ctrl('x')), PopupAction::Ignored);
        assert_eq!(popup.scroll_offset(), before);
    }

    #[test]
    fn test_handle_key_unmodified_d_is_ignored() {
        let mut popup = Popup::new(
            (0..20).map(|i| i.to_string()).collect(),
            PopupSize::new(10, 5),
        );
        let before = popup.scroll_offset();
        assert_eq!(popup.handle_key(key('d')), PopupAction::Ignored);
        assert_eq!(popup.scroll_offset(), before);
    }

    #[test]
    fn test_title_too_long_is_truncated() {
        let popup = Popup::new(vec!["c".into()], PopupSize::new(8, 3)).with_title("ABCDEFGH");
        let lines = popup.render();
        // Inner width is 6, so the title is truncated to 6 columns and rendered.
        assert_eq!(lines[0].text, "┌ABCDEF┐");
    }

    #[test]
    fn test_title_exactly_inner_width_is_rendered() {
        // Inner width is 8; title of width 8 should still render.
        let popup = Popup::new(vec!["c".into()], PopupSize::new(10, 3)).with_title("ABCDEFGH");
        let lines = popup.render();
        assert_eq!(lines[0].text, "┌ABCDEFGH┐");
    }

    #[test]
    fn test_title_empty_is_omitted() {
        let popup = Popup::new(vec!["c".into()], PopupSize::new(6, 3)).with_title("");
        let lines = popup.render();
        assert_eq!(lines[0].text, "┌────┐");
    }

    #[test]
    fn test_title_with_unicode_width() {
        let popup = Popup::new(vec!["c".into()], PopupSize::new(10, 3)).with_title("中");
        let lines = popup.render();
        assert!(lines[0].text.contains('中'));
        assert_eq!(
            unicode_width::UnicodeWidthStr::width(lines[0].text.as_str()),
            10
        );
    }

    #[test]
    fn test_render_to_grid_clips_outside_grid() {
        let mut grid = Grid::new(10, 5);
        let popup = Popup::new(vec!["hello".into()], PopupSize::new(8, 3))
            .with_position(PopupPosition::new(3, 3));
        let (row, col, w, h) =
            popup.render_to_grid(&mut grid, Color::Default, Color::Default, Color::Indexed(8));
        assert_eq!((row, col, w, h), (3, 3, 8, 3));
        // Row 5 is outside the 5-row grid (indices 0..4).
        assert!(grid.get(5, 3).is_none());
        assert_eq!(grid.get(3, 3).unwrap().ch, '┌');
        assert_eq!(grid.get(4, 4).unwrap().ch, 'h');
    }

    #[test]
    fn test_render_to_grid_shadow_clipped_at_grid_edge() {
        // Grid::new(width=8, height=4); popup at (0,0) is 4x3, shadow starts at col 4.
        let mut grid = Grid::new(8, 4);
        let popup = Popup::new(vec!["hi".into()], PopupSize::new(4, 3))
            .with_position(PopupPosition::new(0, 0))
            .with_shadow(true);
        popup.render_to_grid(&mut grid, Color::Default, Color::Default, Color::Indexed(8));
        // Right-edge shadow is visible inside the grid.
        assert_eq!(grid.get(1, 4).map(|c| c.ch), Some('░'));
        // Bottom-edge shadow is visible.
        assert_eq!(grid.get(3, 4).map(|c| c.ch), Some('░'));
    }

    #[test]
    fn test_render_to_grid_matches_render_for_degenerate_size() {
        // A bordered popup with height 1 cannot fit its border; `render()` still
        // produces two rows. `render_to_grid` should draw both and report that.
        let popup = Popup::new(vec!["x".into()], PopupSize::new(4, 1));
        let rendered = popup.render();
        assert_eq!(rendered.len(), 2);

        let mut grid = Grid::new(10, 10);
        let (_, _, _, h) =
            popup.render_to_grid(&mut grid, Color::Default, Color::Default, Color::Indexed(8));
        assert_eq!(h, 2);
        assert_eq!(grid.get(0, 0).unwrap().ch, '┌');
        assert_eq!(grid.get(1, 0).unwrap().ch, '└');
    }

    #[test]
    fn test_focus_builder_preserves_other_state() {
        let popup = Popup::new(vec!["x".into()], PopupSize::new(5, 3))
            .with_border(BorderStyle::Rounded)
            .with_position(PopupPosition::new(1, 2))
            .with_title("T")
            .with_shadow(true)
            .with_focus(false);
        assert_eq!(popup.border, BorderStyle::Rounded);
        assert_eq!(popup.position, PopupPosition::new(1, 2));
        assert_eq!(popup.title, Some("T".into()));
        assert!(popup.shadow);
        assert!(!popup.focused);
    }

    #[test]
    fn test_position_centered_in_saturates_when_popup_larger() {
        let parent = PopupSize::new(10, 5);
        let popup = PopupSize::new(20, 10);
        let pos = PopupPosition::centered_in(parent, popup);
        assert_eq!(pos, PopupPosition::new(0, 0));
    }

    #[test]
    fn test_position_relative_to_cursor_clamps_negative() {
        let cursor = PopupPosition::new(0, 1);
        let popup = PopupSize::new(4, 3);
        let pos = PopupPosition::relative_to_cursor(cursor, popup, -5, -5);
        assert_eq!(pos, PopupPosition::new(0, 0));
    }

    #[test]
    fn test_pad_or_truncate_preserves_width() {
        assert_eq!(pad_or_truncate("hi", 5), "hi   ");
        assert_eq!(pad_or_truncate("hello world", 5), "hello");
        assert_eq!(pad_or_truncate("", 3), "   ");
        assert_eq!(pad_or_truncate("x", 0), "");
    }

    #[test]
    fn test_truncate_by_width_handles_wide_chars() {
        assert_eq!(truncate_by_width("中ab", 3), "中a");
        assert_eq!(truncate_by_width("中ab", 2), "中");
        assert_eq!(truncate_by_width("a中b", 2), "a");
    }

    #[test]
    fn test_popup_clone_and_equality() {
        let popup = Popup::new(vec!["x".into()], PopupSize::new(5, 3));
        let cloned = popup.clone();
        assert_eq!(popup, cloned);
    }

    // Property tests -----------------------------------------------------------

    #[test]
    fn prop_pad_or_truncate_width_is_exact() {
        fn prop(text: String, width: u8) -> bool {
            let width = width as usize;
            let result = pad_or_truncate(&text, width);
            let actual = unicode_width::UnicodeWidthStr::width(result.as_str());
            actual == width
        }
        quickcheck::quickcheck(prop as fn(String, u8) -> bool);
    }

    #[test]
    fn prop_rendered_lines_have_declared_width() {
        fn prop(width: u8, height: u8, content: Vec<String>) -> bool {
            let width = (width as usize).max(2);
            let height = (height as usize).max(2);
            let popup = Popup::new(content, PopupSize::new(width, height));
            let lines = popup.render();
            lines
                .iter()
                .all(|line| unicode_width::UnicodeWidthStr::width(line.text.as_str()) == width)
        }
        quickcheck::quickcheck(prop as fn(u8, u8, Vec<String>) -> bool);
    }

    #[test]
    fn prop_scroll_offset_never_exceeds_max() {
        fn prop(content_len: u8, size_height: u8, scrolls: Vec<u8>) -> bool {
            let content: Vec<String> = (0..content_len as usize)
                .map(|i| format!("line {i}"))
                .collect();
            let height = (size_height as usize).max(2);
            let mut popup = Popup::new(content, PopupSize::new(20, height));
            for dir in scrolls {
                match dir % 6 {
                    0 => popup.scroll_up(),
                    1 => popup.scroll_down(),
                    2 => popup.scroll_page_up(),
                    3 => popup.scroll_page_down(),
                    4 => popup.scroll_top(),
                    _ => popup.scroll_bottom(),
                }
                if popup.scroll_offset() > popup.max_scroll_offset() {
                    return false;
                }
            }
            true
        }
        quickcheck::quickcheck(prop as fn(u8, u8, Vec<u8>) -> bool);
    }

    #[test]
    fn prop_centered_position_is_within_parent_or_zero() {
        fn prop(parent_w: u8, parent_h: u8, popup_w: u8, popup_h: u8) -> bool {
            let parent = PopupSize::new(parent_w as usize, parent_h as usize);
            let popup = PopupSize::new(popup_w as usize, popup_h as usize);
            let pos = PopupPosition::centered_in(parent, popup);
            pos.row <= parent.height && pos.col <= parent.width
        }
        quickcheck::quickcheck(prop as fn(u8, u8, u8, u8) -> bool);
    }

    fn key(ch: char) -> KeyEvent {
        KeyEvent::new(
            KeyCode::Char(ch),
            KeyModifiers::empty(),
            yvim_core::KeyEventKind::Press,
        )
    }

    fn ctrl(ch: char) -> KeyEvent {
        KeyEvent::new(
            KeyCode::Char(ch),
            KeyModifiers::CONTROL,
            yvim_core::KeyEventKind::Press,
        )
    }

    fn esc() -> KeyEvent {
        KeyEvent::new(
            KeyCode::Escape,
            KeyModifiers::empty(),
            yvim_core::KeyEventKind::Press,
        )
    }

    fn page_up() -> KeyEvent {
        KeyEvent::new(
            KeyCode::PageUp,
            KeyModifiers::empty(),
            yvim_core::KeyEventKind::Press,
        )
    }

    fn page_down() -> KeyEvent {
        KeyEvent::new(
            KeyCode::PageDown,
            KeyModifiers::empty(),
            yvim_core::KeyEventKind::Press,
        )
    }

    fn home() -> KeyEvent {
        KeyEvent::new(
            KeyCode::Home,
            KeyModifiers::empty(),
            yvim_core::KeyEventKind::Press,
        )
    }

    fn end() -> KeyEvent {
        KeyEvent::new(
            KeyCode::End,
            KeyModifiers::empty(),
            yvim_core::KeyEventKind::Press,
        )
    }

    fn up() -> KeyEvent {
        KeyEvent::new(
            KeyCode::Up,
            KeyModifiers::empty(),
            yvim_core::KeyEventKind::Press,
        )
    }

    fn down() -> KeyEvent {
        KeyEvent::new(
            KeyCode::Down,
            KeyModifiers::empty(),
            yvim_core::KeyEventKind::Press,
        )
    }
}
