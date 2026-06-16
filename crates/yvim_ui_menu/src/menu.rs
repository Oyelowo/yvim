use yvim_core::{CellAttributes, Color, KeyCode, KeyEvent};
use yvim_renderer::Grid;

use crate::menu_item::{ItemAction, MenuItem};

/// An interactive menu with selectable items.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Menu {
    /// Menu title shown at the top.
    pub title: String,
    items: Vec<MenuItem>,
    selected: usize,
    scroll_offset: usize,
}

impl Menu {
    /// Create a new empty menu.
    pub fn new(title: impl Into<String>) -> Self {
        Self {
            title: title.into(),
            items: Vec::new(),
            selected: 0,
            scroll_offset: 0,
        }
    }

    /// Add an item to the menu.
    pub fn add_item(&mut self, item: MenuItem) {
        self.items.push(item);
    }

    /// Move selection to the next item, wrapping around.
    pub fn next(&mut self) {
        if self.items.is_empty() {
            return;
        }
        self.selected = (self.selected + 1) % self.items.len();
        self.adjust_scroll();
    }

    /// Move selection to the previous item, wrapping around.
    pub fn prev(&mut self) {
        if self.items.is_empty() {
            return;
        }
        self.selected = if self.selected == 0 {
            self.items.len() - 1
        } else {
            self.selected - 1
        };
        self.adjust_scroll();
    }

    /// Get the action of the currently selected item.
    pub fn select(&self) -> Option<&ItemAction> {
        self.items.get(self.selected).map(|i| &i.action)
    }

    /// Current scroll offset (first visible item line).
    #[must_use]
    pub fn scroll_offset(&self) -> usize {
        self.scroll_offset
    }

    fn adjust_scroll(&mut self) {
        let visible = self.visible_item_count(usize::MAX);
        if visible == 0 {
            return;
        }
        if self.selected < self.scroll_offset {
            self.scroll_offset = self.selected;
        } else if self.selected >= self.scroll_offset + visible {
            self.scroll_offset = self.selected.saturating_sub(visible - 1);
        }
    }

    fn visible_item_count(&self, height: usize) -> usize {
        if height <= 2 {
            return 0;
        }
        height.saturating_sub(2)
    }

    /// Render the menu into strings of at most `width` columns.
    ///
    /// The output includes the title and a separator (2 rows) plus as many
    /// items as `height` allows.  If there are more items than fit, the view
    /// is scrolled so the selected item stays visible.
    pub fn render(&self, width: usize, height: usize) -> Vec<String> {
        if width == 0 || height == 0 {
            return Vec::new();
        }

        let mut lines = Vec::with_capacity(height);
        lines.push(truncate(&self.title, width));

        if height < 2 {
            return lines;
        }

        let sep_len = width.min(40);
        lines.push("-".repeat(sep_len));

        let visible = self.visible_item_count(height);
        if visible == 0 || self.items.is_empty() {
            return lines;
        }

        let offset = self.clamped_scroll_offset(visible);

        for idx in offset..self.items.len().min(offset + visible) {
            let item = &self.items[idx];
            let marker = if idx == self.selected { "> " } else { "  " };
            let text = format!("{}{}  {}", marker, item.shortcut, item.label);
            lines.push(truncate(&text, width));
        }

        lines
    }

    fn clamped_scroll_offset(&self, visible: usize) -> usize {
        if visible == 0 {
            return self.scroll_offset;
        }
        if self.selected < self.scroll_offset {
            self.selected
        } else if self.selected >= self.scroll_offset + visible {
            self.selected.saturating_sub(visible - 1)
        } else {
            self.scroll_offset
        }
    }

    /// Number of items in the menu.
    pub fn len(&self) -> usize {
        self.items.len()
    }

    /// Whether the menu has no items.
    pub fn is_empty(&self) -> bool {
        self.items.is_empty()
    }

    /// Handle a key event and return the resulting action, if any.
    ///
    /// - Arrow down / `j` / `Tab` moves to the next item.
    /// - Arrow up / `k` / `S-Tab` moves to the previous item.
    /// - `Enter` returns the currently selected action.
    /// - A shortcut character matching an item returns that item's action.
    /// - `Esc` / `q` cancels the menu.
    pub fn handle_key(&mut self, key: KeyEvent) -> MenuResult {
        match key.code {
            KeyCode::Char('\n') | KeyCode::Char('\r') | KeyCode::Enter => self
                .select()
                .map_or(MenuResult::None, |a| MenuResult::Action(a.clone())),
            KeyCode::Down | KeyCode::Char('j') | KeyCode::Tab => {
                self.next();
                MenuResult::None
            }
            KeyCode::Up | KeyCode::Char('k') | KeyCode::BackTab => {
                self.prev();
                MenuResult::None
            }
            KeyCode::Escape | KeyCode::Char('q') => MenuResult::Cancel,
            KeyCode::Char(c) if key.modifiers.is_empty() => self
                .items
                .iter()
                .find(|item| item.shortcut.starts_with(c))
                .map_or(MenuResult::None, |item| {
                    MenuResult::Action(item.action.clone())
                }),
            _ => MenuResult::None,
        }
    }

    /// Render the menu directly into a [`Grid`] region.
    ///
    /// The menu is drawn inside a rectangle of `width` columns and `height`
    /// rows starting at `row`/`col`.  The selected row uses `selected_bg`.
    /// Returns the number of rows drawn.
    #[allow(clippy::too_many_arguments)]
    pub fn render_to_grid(
        &self,
        grid: &mut Grid,
        row: usize,
        col: usize,
        width: usize,
        height: usize,
        fg: Color,
        bg: Color,
        selected_bg: Color,
    ) -> usize {
        if width == 0 || height == 0 || row >= grid.height() || col >= grid.width() {
            return 0;
        }

        let lines = self.render(width, height);
        let visible = self.visible_item_count(height);
        let offset = if visible == 0 {
            0
        } else {
            self.clamped_scroll_offset(visible)
        };
        let attrs = CellAttributes::empty();
        let title_attrs = CellAttributes::BOLD;
        let max_x = (col + width).min(grid.width());

        let mut drawn = 0;
        for (i, line) in lines.iter().enumerate() {
            let line_row = row + i;
            if line_row >= grid.height() {
                break;
            }
            drawn += 1;
            let is_title = i == 0;
            let is_selected = i >= 2 && (offset + i - 2) == self.selected;
            let line_bg = if is_selected { selected_bg } else { bg };
            let line_attrs = if is_title { title_attrs } else { attrs };

            // Fill background for the full width first.
            for c in col..max_x {
                grid.set(
                    line_row,
                    c,
                    yvim_core::Cell {
                        ch: ' ',
                        fg,
                        bg: line_bg,
                        attrs: line_attrs,
                    },
                );
            }
            grid.put_str(line_row, col, line, fg, line_bg, line_attrs);
        }

        drawn
    }
}

/// Outcome of handing a key to a [`Menu`].
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum MenuResult {
    /// No action for this key.
    None,
    /// The user chose an action.
    Action(ItemAction),
    /// The user cancelled the menu.
    Cancel,
}

fn truncate(text: &str, width: usize) -> String {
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
    use yvim_core::{KeyCode, KeyEvent, KeyEventKind, KeyModifiers};

    use super::*;

    fn key(c: char) -> KeyEvent {
        KeyEvent::new(KeyCode::Char(c), KeyModifiers::empty(), KeyEventKind::Press)
    }

    fn key_with_mods(c: char, mods: KeyModifiers) -> KeyEvent {
        KeyEvent::new(KeyCode::Char(c), mods, KeyEventKind::Press)
    }

    fn down() -> KeyEvent {
        KeyEvent::new(KeyCode::Down, KeyModifiers::empty(), KeyEventKind::Press)
    }

    fn up() -> KeyEvent {
        KeyEvent::new(KeyCode::Up, KeyModifiers::empty(), KeyEventKind::Press)
    }

    fn enter() -> KeyEvent {
        KeyEvent::new(KeyCode::Enter, KeyModifiers::empty(), KeyEventKind::Press)
    }

    fn esc() -> KeyEvent {
        KeyEvent::new(KeyCode::Escape, KeyModifiers::empty(), KeyEventKind::Press)
    }

    fn tab() -> KeyEvent {
        KeyEvent::new(KeyCode::Tab, KeyModifiers::empty(), KeyEventKind::Press)
    }

    fn backtab() -> KeyEvent {
        KeyEvent::new(KeyCode::BackTab, KeyModifiers::empty(), KeyEventKind::Press)
    }

    fn release(c: char) -> KeyEvent {
        KeyEvent::new(
            KeyCode::Char(c),
            KeyModifiers::empty(),
            KeyEventKind::Release,
        )
    }

    fn item(label: &str, shortcut: &str, action: &str) -> MenuItem {
        MenuItem {
            label: label.to_string(),
            shortcut: shortcut.to_string(),
            action: ItemAction::Action(action.to_string()),
        }
    }

    #[test]
    fn test_menu_navigation() {
        let mut menu = Menu::new("File");
        menu.add_item(item("Open", "o", "open"));
        menu.add_item(item("Save", "s", "save"));

        assert_eq!(menu.select(), Some(&ItemAction::Action("open".to_string())));
        menu.next();
        assert_eq!(menu.select(), Some(&ItemAction::Action("save".to_string())));
        menu.next();
        assert_eq!(menu.select(), Some(&ItemAction::Action("open".to_string())));
        menu.prev();
        assert_eq!(menu.select(), Some(&ItemAction::Action("save".to_string())));
    }

    #[test]
    fn test_submenu() {
        let mut menu = Menu::new("Root");
        let submenu = Menu::new("Sub");
        menu.add_item(MenuItem {
            label: "More".to_string(),
            shortcut: "m".to_string(),
            action: ItemAction::Submenu(Box::new(submenu)),
        });
        assert!(matches!(menu.select(), Some(ItemAction::Submenu(_))));
    }

    #[test]
    fn test_render() {
        let mut menu = Menu::new("Test");
        menu.add_item(item("A", "a", "a"));
        let lines = menu.render(20, 10);
        assert!(!lines.is_empty());
        assert!(lines[0].contains("Test"));
    }

    #[test]
    fn test_render_scrolls_to_keep_selected_visible() {
        let mut menu = Menu::new("Test");
        for i in 0..10 {
            menu.add_item(MenuItem {
                label: format!("item{}", i),
                shortcut: i.to_string(),
                action: ItemAction::Action(i.to_string()),
            });
        }
        let lines = menu.render(20, 5);
        assert_eq!(lines.len(), 5);

        menu.selected = 8;
        menu.adjust_scroll();
        let lines = menu.render(20, 5);
        assert!(lines.iter().any(|l| l.contains("item8")));
    }

    #[test]
    fn test_handle_key_shortcut() {
        let mut menu = Menu::new("Test");
        menu.add_item(item("Open", "o", "open"));
        assert_eq!(
            menu.handle_key(key('o')),
            MenuResult::Action(ItemAction::Action("open".to_string()))
        );
    }

    #[test]
    fn test_handle_key_navigation() {
        let mut menu = Menu::new("Test");
        menu.add_item(item("A", "a", "a"));
        menu.add_item(item("B", "b", "b"));
        assert_eq!(menu.handle_key(down()), MenuResult::None);
        assert_eq!(
            menu.handle_key(enter()),
            MenuResult::Action(ItemAction::Action("b".to_string()))
        );
        assert_eq!(menu.handle_key(up()), MenuResult::None);
        assert_eq!(
            menu.handle_key(enter()),
            MenuResult::Action(ItemAction::Action("a".to_string()))
        );
    }

    #[test]
    fn test_handle_key_cancel() {
        let mut menu = Menu::new("Test");
        menu.add_item(item("A", "a", "a"));
        assert_eq!(menu.handle_key(esc()), MenuResult::Cancel);
        assert_eq!(menu.handle_key(key('q')), MenuResult::Cancel);
    }

    #[test]
    fn test_render_to_grid() {
        let mut menu = Menu::new("Test");
        menu.add_item(item("A", "a", "a"));
        let mut grid = Grid::new(20, 4);
        let drawn = menu.render_to_grid(
            &mut grid,
            0,
            0,
            20,
            4,
            Color::Default,
            Color::Default,
            Color::Indexed(8),
        );
        assert_eq!(drawn, 3);
        let row_text: String = (0..20)
            .filter_map(|c| grid.get(0, c).map(|cell| cell.ch))
            .collect();
        assert!(row_text.contains("Test"));
    }

    #[test]
    fn test_render_to_grid_selected_highlight() {
        let mut menu = Menu::new("Test");
        menu.add_item(item("A", "a", "a"));
        menu.add_item(item("B", "b", "b"));
        menu.next();

        let mut grid = Grid::new(20, 5);
        menu.render_to_grid(
            &mut grid,
            0,
            0,
            20,
            5,
            Color::Default,
            Color::Default,
            Color::Rgb(64, 64, 64),
        );

        let selected_row = 1 + 1 + 1; // title + separator + item0 + item1 = row 3
        assert_eq!(
            grid.get(selected_row, 0).unwrap().bg,
            Color::Rgb(64, 64, 64)
        );
    }

    // ------------------------------------------------------------------
    // Empty-menu invariants.
    // ------------------------------------------------------------------

    #[test]
    fn test_empty_menu_state() {
        let menu = Menu::new("Empty");
        assert_eq!(menu.len(), 0);
        assert!(menu.is_empty());
        assert_eq!(menu.scroll_offset(), 0);
        assert_eq!(menu.select(), None);
    }

    #[test]
    fn test_empty_menu_navigation_is_noop() {
        let mut menu = Menu::new("Empty");
        menu.next();
        menu.prev();
        assert_eq!(menu.select(), None);
        assert_eq!(menu.scroll_offset(), 0);
    }

    #[test]
    fn test_empty_menu_render() {
        let menu = Menu::new("Empty");
        assert!(menu.render(10, 0).is_empty());
        assert!(menu.render(0, 10).is_empty());
        assert_eq!(
            menu.render(10, 2),
            vec!["Empty".to_string(), "-".repeat(10)]
        );
        assert_eq!(menu.render(10, 1), vec!["Empty".to_string()]);
    }

    #[test]
    fn test_empty_menu_handle_key() {
        let mut menu = Menu::new("Empty");
        assert_eq!(menu.handle_key(enter()), MenuResult::None);
        assert_eq!(menu.handle_key(esc()), MenuResult::Cancel);
        assert_eq!(menu.handle_key(key('q')), MenuResult::Cancel);
        assert_eq!(menu.handle_key(key('a')), MenuResult::None);
        assert_eq!(menu.handle_key(down()), MenuResult::None);
        assert_eq!(menu.handle_key(up()), MenuResult::None);
    }

    // ------------------------------------------------------------------
    // Single-item and wrap-around behavior.
    // ------------------------------------------------------------------

    #[test]
    fn test_single_item_wraps_in_place() {
        let mut menu = Menu::new("Single");
        menu.add_item(item("Only", "o", "only"));
        menu.next();
        assert_eq!(menu.select(), Some(&ItemAction::Action("only".to_string())));
        menu.prev();
        assert_eq!(menu.select(), Some(&ItemAction::Action("only".to_string())));
    }

    // ------------------------------------------------------------------
    // Rendering edge cases.
    // ------------------------------------------------------------------

    #[test]
    fn test_render_zero_dimensions() {
        let mut menu = Menu::new("Test");
        menu.add_item(item("A", "a", "a"));
        assert!(menu.render(0, 10).is_empty());
        assert!(menu.render(10, 0).is_empty());
        assert!(menu.render(0, 0).is_empty());
    }

    #[test]
    fn test_render_small_heights() {
        let mut menu = Menu::new("Test");
        menu.add_item(item("A", "a", "a"));
        menu.add_item(item("B", "b", "b"));

        assert_eq!(menu.render(10, 1), vec!["Test".to_string()]);
        assert_eq!(menu.render(10, 2), vec!["Test".to_string(), "-".repeat(10)]);
        let lines = menu.render(10, 3);
        assert_eq!(lines.len(), 3);
        assert!(lines[2].contains("A"));
    }

    #[test]
    fn test_render_width_truncation() {
        let mut menu = Menu::new("Test");
        menu.add_item(item("A", "a", "a"));
        let lines = menu.render(4, 10);
        assert!(lines.iter().all(|l| display_width(l) <= 4));
        assert_eq!(lines[0], "Test");
        assert_eq!(lines[2], "> a ");
    }

    #[test]
    fn test_render_unicode_width() {
        let mut menu = Menu::new("日本語");
        menu.add_item(item("アイテム", "i", "item"));
        // Each kana is width 2, so 4 kana = 8 columns.
        let lines = menu.render(8, 10);
        assert!(lines.iter().all(|l| display_width(l) <= 8));
        assert_eq!(lines[0], "日本語");
        assert_eq!(lines[2], "> i  ア");
    }

    #[test]
    fn test_render_separator_capped_at_40() {
        let menu = Menu::new("Test");
        let lines = menu.render(60, 2);
        assert_eq!(lines[1].len(), 40);
    }

    // ------------------------------------------------------------------
    // Scroll and selection invariants.
    // ------------------------------------------------------------------

    #[test]
    fn test_scroll_offset_clamping() {
        let mut menu = Menu::new("Test");
        for i in 0..20 {
            menu.add_item(item(&format!("item{i}"), &i.to_string(), &i.to_string()));
        }

        menu.selected = 15;
        menu.scroll_offset = 0;
        assert_eq!(menu.clamped_scroll_offset(5), 11);

        menu.selected = 2;
        menu.scroll_offset = 10;
        assert_eq!(menu.clamped_scroll_offset(5), 2);

        menu.selected = 7;
        menu.scroll_offset = 5;
        assert_eq!(menu.clamped_scroll_offset(5), 5);
    }

    #[test]
    fn test_selected_item_always_visible_after_navigation() {
        let mut menu = Menu::new("Test");
        for i in 0..20 {
            menu.add_item(item(&format!("item{i}"), &i.to_string(), &i.to_string()));
        }

        for _ in 0..50 {
            menu.next();
            let lines = menu.render(20, 7);
            assert!(
                lines
                    .iter()
                    .any(|l| l.contains(&format!("item{}", menu.selected))),
                "selected {} not visible",
                menu.selected
            );
        }

        for _ in 0..50 {
            menu.prev();
            let lines = menu.render(20, 7);
            assert!(
                lines
                    .iter()
                    .any(|l| l.contains(&format!("item{}", menu.selected))),
                "selected {} not visible",
                menu.selected
            );
        }
    }

    // ------------------------------------------------------------------
    // Key handling edge cases.
    // ------------------------------------------------------------------

    #[test]
    fn test_handle_key_tab_and_backtab() {
        let mut menu = Menu::new("Test");
        menu.add_item(item("A", "a", "a"));
        menu.add_item(item("B", "b", "b"));
        assert_eq!(menu.handle_key(tab()), MenuResult::None);
        assert_eq!(menu.select(), Some(&ItemAction::Action("b".to_string())));
        assert_eq!(menu.handle_key(backtab()), MenuResult::None);
        assert_eq!(menu.select(), Some(&ItemAction::Action("a".to_string())));
    }

    #[test]
    fn test_handle_key_jk() {
        let mut menu = Menu::new("Test");
        menu.add_item(item("A", "a", "a"));
        menu.add_item(item("B", "b", "b"));
        assert_eq!(menu.handle_key(key('j')), MenuResult::None);
        assert_eq!(menu.select(), Some(&ItemAction::Action("b".to_string())));
        assert_eq!(menu.handle_key(key('k')), MenuResult::None);
        assert_eq!(menu.select(), Some(&ItemAction::Action("a".to_string())));
    }

    #[test]
    fn test_handle_key_enter_empty_menu() {
        let mut menu = Menu::new("Empty");
        assert_eq!(menu.handle_key(enter()), MenuResult::None);
    }

    #[test]
    fn test_handle_key_modifiers_no_shortcut_match() {
        let mut menu = Menu::new("Test");
        menu.add_item(item("Open", "o", "open"));
        assert_eq!(
            menu.handle_key(key_with_mods('o', KeyModifiers::CONTROL)),
            MenuResult::None
        );
        assert_eq!(
            menu.handle_key(key_with_mods('o', KeyModifiers::ALT)),
            MenuResult::None
        );
    }

    #[test]
    fn test_handle_key_uppercase_no_match() {
        let mut menu = Menu::new("Test");
        menu.add_item(item("Open", "o", "open"));
        // Shift-O has the SHIFT modifier set, so it must not trigger the 'o' shortcut.
        assert_eq!(
            menu.handle_key(key_with_mods('O', KeyModifiers::SHIFT)),
            MenuResult::None
        );
    }

    #[test]
    fn test_handle_key_multichar_shortcut() {
        let mut menu = Menu::new("Test");
        menu.add_item(MenuItem {
            label: "Find file".to_string(),
            shortcut: "ff".to_string(),
            action: ItemAction::Action("find_file".to_string()),
        });
        assert_eq!(
            menu.handle_key(key('f')),
            MenuResult::Action(ItemAction::Action("find_file".to_string()))
        );
    }

    #[test]
    fn test_handle_key_non_matching_char() {
        let mut menu = Menu::new("Test");
        menu.add_item(item("Open", "o", "open"));
        assert_eq!(menu.handle_key(key('z')), MenuResult::None);
    }

    #[test]
    fn test_handle_key_release_event() {
        let mut menu = Menu::new("Test");
        menu.add_item(item("Open", "o", "open"));
        // The current implementation does not inspect KeyEventKind.
        assert_eq!(
            menu.handle_key(release('o')),
            MenuResult::Action(ItemAction::Action("open".to_string()))
        );
    }

    // ------------------------------------------------------------------
    // Grid rendering edge cases.
    // ------------------------------------------------------------------

    #[test]
    fn test_render_to_grid_zero_dimensions() {
        let mut menu = Menu::new("Test");
        menu.add_item(item("A", "a", "a"));
        let mut grid = Grid::new(20, 4);
        assert_eq!(
            menu.render_to_grid(
                &mut grid,
                0,
                0,
                0,
                4,
                Color::Default,
                Color::Default,
                Color::Indexed(8),
            ),
            0
        );
        assert_eq!(
            menu.render_to_grid(
                &mut grid,
                0,
                0,
                20,
                0,
                Color::Default,
                Color::Default,
                Color::Indexed(8),
            ),
            0
        );
    }

    #[test]
    fn test_render_to_grid_out_of_bounds() {
        let mut menu = Menu::new("Test");
        menu.add_item(item("A", "a", "a"));
        let mut grid = Grid::new(10, 4);
        assert_eq!(
            menu.render_to_grid(
                &mut grid,
                4,
                0,
                10,
                4,
                Color::Default,
                Color::Default,
                Color::Indexed(8),
            ),
            0
        );
        assert_eq!(
            menu.render_to_grid(
                &mut grid,
                0,
                10,
                10,
                4,
                Color::Default,
                Color::Default,
                Color::Indexed(8),
            ),
            0
        );
    }

    #[test]
    fn test_render_to_grid_clipping() {
        let mut menu = Menu::new("Test");
        menu.add_item(item("A", "a", "a"));
        menu.add_item(item("B", "b", "b"));
        let mut grid = Grid::new(5, 3);
        let drawn = menu.render_to_grid(
            &mut grid,
            0,
            0,
            20,
            10,
            Color::Default,
            Color::Default,
            Color::Indexed(8),
        );
        // Grid is only 3 rows high and 5 cols wide; menu is clipped to that.
        assert_eq!(drawn, 3);
        let row_text: String = (0..5)
            .filter_map(|c| grid.get(0, c).map(|cell| cell.ch))
            .collect();
        assert_eq!(row_text, "Test ".to_string());
    }

    #[test]
    fn test_render_to_grid_background_fill() {
        let mut menu = Menu::new("Test");
        menu.add_item(item("A", "a", "a"));
        let mut grid = Grid::new(20, 4);
        menu.render_to_grid(
            &mut grid,
            0,
            0,
            20,
            4,
            Color::Default,
            Color::Indexed(0),
            Color::Indexed(8),
        );
        for col in 0..20 {
            assert_eq!(grid.get(0, col).unwrap().bg, Color::Indexed(0));
        }
    }

    #[test]
    fn test_render_to_grid_title_bold() {
        let mut menu = Menu::new("Test");
        menu.add_item(item("A", "a", "a"));
        let mut grid = Grid::new(20, 4);
        menu.render_to_grid(
            &mut grid,
            0,
            0,
            20,
            4,
            Color::Default,
            Color::Default,
            Color::Indexed(8),
        );
        assert!(grid.get(0, 0).unwrap().attrs.contains(CellAttributes::BOLD));
        assert!(!grid.get(2, 0).unwrap().attrs.contains(CellAttributes::BOLD));
    }

    #[test]
    fn test_render_to_grid_offset_highlight() {
        let mut menu = Menu::new("Test");
        for i in 0..10 {
            menu.add_item(item(&format!("item{i}"), &i.to_string(), &i.to_string()));
        }
        menu.selected = 7;
        let mut grid = Grid::new(20, 5);
        menu.render_to_grid(
            &mut grid,
            0,
            0,
            20,
            5,
            Color::Default,
            Color::Default,
            Color::Rgb(64, 64, 64),
        );
        // visible = 3, offset = 7 - (3 - 1) = 5.
        // item rows start at i = 2. selected item is at i = 2 + (7 - 5) = 4.
        let selected_row = 4;
        assert_eq!(
            grid.get(selected_row, 0).unwrap().bg,
            Color::Rgb(64, 64, 64)
        );
        // Title and separator keep the normal bg.
        assert_eq!(grid.get(0, 0).unwrap().bg, Color::Default);
        assert_eq!(grid.get(1, 0).unwrap().bg, Color::Default);
    }

    // ------------------------------------------------------------------
    // Public type invariants.
    // ------------------------------------------------------------------

    #[test]
    fn test_menu_len_and_is_empty() {
        let mut menu = Menu::new("Test");
        assert_eq!(menu.len(), 0);
        assert!(menu.is_empty());
        menu.add_item(item("A", "a", "a"));
        assert_eq!(menu.len(), 1);
        assert!(!menu.is_empty());
    }

    #[test]
    fn test_menu_clone_and_equality() {
        let mut menu = Menu::new("Test");
        menu.add_item(item("A", "a", "a"));
        menu.add_item(item("B", "b", "b"));
        let cloned = menu.clone();
        assert_eq!(menu, cloned);
        menu.next();
        assert_ne!(menu, cloned);
    }

    #[test]
    fn test_menu_result_variants() {
        let action = ItemAction::Action("x".to_string());
        assert_eq!(MenuResult::None, MenuResult::None);
        assert_eq!(
            MenuResult::Action(action.clone()),
            MenuResult::Action(action.clone())
        );
        assert_eq!(MenuResult::Cancel, MenuResult::Cancel);
        assert_ne!(MenuResult::None, MenuResult::Cancel);
        assert_ne!(MenuResult::None, MenuResult::Action(action));
    }

    #[test]
    fn test_error_display() {
        let err = crate::Error::InvalidSelection;
        assert_eq!(err.to_string(), "invalid selection");
    }

    // ------------------------------------------------------------------
    // Property tests.
    // ------------------------------------------------------------------

    fn display_width(s: &str) -> usize {
        unicode_width::UnicodeWidthStr::width(s)
    }

    fn build_menu(item_count: usize) -> Menu {
        let mut menu = Menu::new("PropTest");
        for i in 0..item_count {
            menu.add_item(item(
                &format!("item{i}"),
                &format!("{}", (b'a' + (i % 26) as u8) as char),
                &i.to_string(),
            ));
        }
        menu
    }

    #[test]
    fn prop_truncated_width() {
        fn prop(text: String, width: u16) -> bool {
            let width = width as usize;
            let out = truncate(&text, width);
            display_width(&out) <= width
        }
        quickcheck::quickcheck(prop as fn(String, u16) -> bool);
    }

    #[test]
    fn prop_render_lines_fit() {
        fn prop(item_count: u8, width: u16, height: u16) -> bool {
            let menu = build_menu(item_count as usize);
            let width = width as usize;
            let height = height as usize;
            let lines = menu.render(width, height);
            lines.iter().all(|l| display_width(l) <= width) && lines.len() <= height.max(1)
        }
        quickcheck::quickcheck(prop as fn(u8, u16, u16) -> bool);
    }

    #[test]
    fn prop_navigation_cycles() {
        fn prop(item_count: u8, steps: u16) -> bool {
            let count = item_count as usize;
            if count == 0 {
                return true;
            }
            let mut menu = build_menu(count);
            for _ in 0..steps {
                menu.next();
            }
            menu.selected == (steps as usize % count)
        }
        quickcheck::quickcheck(prop as fn(u8, u16) -> bool);
    }

    #[test]
    fn prop_prev_next_inverse() {
        fn prop(item_count: u8, start: u8) -> bool {
            let count = item_count as usize;
            if count == 0 {
                return true;
            }
            let mut menu = build_menu(count);
            menu.selected = (start as usize) % count;
            let original = menu.selected;
            menu.next();
            menu.prev();
            menu.selected == original
        }
        quickcheck::quickcheck(prop as fn(u8, u8) -> bool);
    }

    #[test]
    fn prop_selected_always_visible() {
        fn prop(item_count: u8, selected: u8, height: u16) -> bool {
            let count = item_count as usize;
            let height = height as usize;
            // Height must be at least 2 to show the title, separator, and at least one item.
            if count == 0 || height < 2 {
                return true;
            }
            let mut menu = build_menu(count);
            menu.selected = (selected as usize) % count;
            menu.adjust_scroll();
            let lines = menu.render(40, height);
            lines
                .iter()
                .any(|l| l.contains(&format!("item{}", menu.selected)))
        }
        quickcheck::quickcheck(prop as fn(u8, u8, u16) -> bool);
    }
}
