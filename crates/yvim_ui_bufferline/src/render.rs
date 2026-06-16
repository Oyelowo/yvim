//! Bufferline rendering and width calculations.

use yvim_core::{CellAttributes, Color};
use yvim_renderer::Grid;

use crate::{BufferTab, Bufferline};

impl Bufferline {
    /// Return tabs that fit within the given width.
    pub fn visible_tabs(&self, max_width: usize) -> Vec<&BufferTab> {
        let mut width = 0;
        let mut result = Vec::new();
        for tab in self.tabs.iter().skip(self.visible_start) {
            let name_width = unicode_width::UnicodeWidthStr::width(tab.name.as_str());
            let tab_width = name_width + 4 + if tab.modified { 1 } else { 0 };
            if width + tab_width > max_width {
                break;
            }
            width += tab_width;
            result.push(tab);
        }
        result
    }

    pub(crate) fn file_icon(&self, name: &str) -> Option<char> {
        if !self.show_buffer_icons {
            return None;
        }
        let ext = name.split('.').next_back().unwrap_or("");
        match ext {
            "rs" => Some('🦀'),
            "py" => Some('🐍'),
            "js" | "ts" | "jsx" | "tsx" => Some('📜'),
            "html" => Some('🌐'),
            "css" => Some('🎨'),
            "json" => Some('📋'),
            "md" | "txt" => Some('📝'),
            "toml" | "yaml" | "yml" => Some('⚙'),
            "sh" | "bash" | "zsh" => Some('🔧'),
            "c" | "cpp" | "h" | "hpp" => Some('🔷'),
            "go" => Some('🐹'),
            "java" => Some('☕'),
            _ => Some('📄'),
        }
    }

    /// Render the bufferline into a single row of `grid` starting at `row`/`col`.
    ///
    /// The `width` argument is the maximum number of columns to fill.  Tabs are
    /// drawn left-to-right with one cell of padding on each side.  The active
    /// tab uses `active_fg`/`active_bg`; inactive tabs use `inactive_fg`/
    /// `inactive_bg`.
    ///
    /// Returns the number of rows drawn (always `1` when anything is drawn).
    #[allow(clippy::too_many_arguments)]
    pub fn render_to_grid(
        &self,
        grid: &mut Grid,
        row: usize,
        col: usize,
        width: usize,
        active_fg: Color,
        active_bg: Color,
        inactive_fg: Color,
        inactive_bg: Color,
    ) -> usize {
        if row >= grid.height() || width == 0 || col >= grid.width() {
            return 0;
        }

        let max_x = (col + width).min(grid.width());
        let tabs = self.visible_tabs(width);
        let mut x = col;
        let attrs = CellAttributes::empty();

        for tab in &tabs {
            if x >= max_x {
                break;
            }

            // Pick characters are assigned by the tab's position in the full list,
            // so the rendered label must use that same index.
            let pick_char = self
                .tabs
                .iter()
                .position(|t| t.buffer_id == tab.buffer_id)
                .and_then(|idx| self.pick_chars.get(idx).copied());
            let label = tab_label(
                tab,
                self.pick_mode,
                pick_char,
                self.show_buffer_icons,
                self.show_close_icon,
            );
            let label_w = unicode_width::UnicodeWidthStr::width(label.as_str());
            let desired_tab_w = label_w + 2; // one cell padding each side
            let available = max_x - x;
            let tab_w = desired_tab_w.min(available);

            if tab_w == 0 {
                continue;
            }

            let (fg, bg) = if tab.active {
                (active_fg, active_bg)
            } else {
                (inactive_fg, inactive_bg)
            };

            // Leading padding (at least one space when possible).
            let leading = 1.min(tab_w);
            grid.put_str(row, x, &" ".repeat(leading), fg, bg, attrs);
            x += leading;

            // Label, clipped to whatever remains of this tab's width.
            let label_room = tab_w.saturating_sub(leading);
            if label_room > 0 {
                let clipped = clip_to_width(&label, label_room);
                grid.put_str(row, x, &clipped, fg, bg, attrs);
                x += unicode_width::UnicodeWidthStr::width(clipped.as_str());
            }

            // Trailing padding.
            let trailing = tab_w.saturating_sub(leading + label_room);
            if trailing > 0 && x < max_x {
                grid.put_str(row, x, &" ".repeat(trailing), fg, bg, attrs);
                x += trailing;
            }
        }

        1
    }
}

fn tab_label(
    tab: &BufferTab,
    pick_mode: bool,
    pick_char: Option<char>,
    show_icon: bool,
    show_close: bool,
) -> String {
    let mut s = String::new();
    if pick_mode && let Some(ch) = pick_char {
        s.push(ch);
        s.push(' ');
    }
    if show_icon && let Some(icon) = tab.icon {
        s.push(icon);
    }
    s.push_str(&tab.name);
    if tab.modified {
        s.push('●');
    }
    if show_close {
        s.push('×');
    }
    s
}

fn clip_to_width(text: &str, width: usize) -> String {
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
    use quickcheck::quickcheck;
    use yvim_core::Color;
    use yvim_renderer::Grid;

    use super::*;

    #[test]
    fn test_render_to_grid_basic() {
        let mut bl = Bufferline::new();
        bl.update_buffers(&[(1, "main.rs".into(), false, false)]);
        bl.set_active(1);

        let mut grid = Grid::new(40, 1);
        bl.render_to_grid(
            &mut grid,
            0,
            0,
            40,
            Color::Rgb(0, 0, 0),
            Color::Rgb(200, 200, 200),
            Color::Default,
            Color::Default,
        );

        let row_text: String = (0..grid.width())
            .map(|c| grid.get(0, c).unwrap().ch)
            .collect();
        assert!(row_text.contains("main.rs"));
    }

    #[test]
    fn test_render_to_grid_active_tab_uses_active_colors() {
        let mut bl = Bufferline::new();
        bl.update_buffers(&[
            (1, "a.rs".into(), false, false),
            (2, "b.rs".into(), false, false),
        ]);
        bl.set_active(2);

        let mut grid = Grid::new(80, 1);
        bl.render_to_grid(
            &mut grid,
            0,
            0,
            80,
            Color::Rgb(255, 255, 255),
            Color::Rgb(0, 0, 255),
            Color::Default,
            Color::Default,
        );

        // Find the cell containing 'b' from "b.rs" and verify its background.
        let b_col = (0..grid.width())
            .map(|c| (c, grid.get(0, c).unwrap().ch))
            .find(|(_, ch)| *ch == 'b')
            .map(|(c, _)| c)
            .expect("b.rs should be rendered");
        assert_eq!(grid.get(0, b_col).unwrap().bg, Color::Rgb(0, 0, 255));
    }

    #[test]
    fn test_render_to_grid_respects_width() {
        let mut bl = Bufferline::new();
        bl.update_buffers(&[
            (1, "long_name.rs".into(), false, false),
            (2, "b.rs".into(), false, false),
        ]);

        let mut grid = Grid::new(20, 1);
        bl.render_to_grid(
            &mut grid,
            0,
            0,
            20,
            Color::Default,
            Color::Default,
            Color::Default,
            Color::Default,
        );

        // Only the first tab should fit within 20 columns.
        let row_text: String = (0..grid.width())
            .map(|c| grid.get(0, c).unwrap().ch)
            .collect();
        assert!(row_text.contains("long_name.rs"));
        assert!(!row_text.contains("b.rs"));
    }

    #[test]
    fn test_tab_label_modified_and_close() {
        let tab = BufferTab {
            buffer_id: 1,
            name: "x.rs".into(),
            icon: None,
            modified: true,
            readonly: false,
            pinned: false,
            diagnostics_errors: 0,
            diagnostics_warnings: 0,
            active: false,
            last_used: std::time::Instant::now(),
        };
        let label = tab_label(&tab, false, None, false, true);
        assert!(label.contains("x.rs"));
        assert!(label.contains('●'));
        assert!(label.contains('×'));
    }

    #[test]
    fn test_clip_to_width() {
        assert_eq!(clip_to_width("hello", 3), "hel");
        assert_eq!(clip_to_width("文件", 2), "文");
        assert_eq!(clip_to_width("", 5), "");
    }

    #[test]
    fn test_clip_to_width_zero() {
        assert_eq!(clip_to_width("hello", 0), "");
        assert_eq!(clip_to_width("", 0), "");
    }

    #[test]
    fn test_visible_tabs_empty() {
        let bl = Bufferline::new();
        assert!(bl.visible_tabs(80).is_empty());
    }

    #[test]
    fn test_visible_tabs_zero_width() {
        let mut bl = Bufferline::new();
        bl.update_buffers(&[(1, "a.rs".into(), false, false)]);
        assert!(bl.visible_tabs(0).is_empty());
    }

    #[test]
    fn test_visible_tabs_after_scroll() {
        let mut bl = Bufferline::new();
        bl.update_buffers(&[
            (1, "a.rs".into(), false, false),
            (2, "b.rs".into(), false, false),
            (3, "c.rs".into(), false, false),
        ]);
        bl.visible_start = 1;
        let visible = bl.visible_tabs(80);
        assert_eq!(visible.len(), 2);
        assert_eq!(visible[0].buffer_id, 2);
        assert_eq!(visible[1].buffer_id, 3);
    }

    #[test]
    fn test_render_to_grid_zero_width() {
        let mut bl = Bufferline::new();
        bl.update_buffers(&[(1, "a.rs".into(), false, false)]);
        let mut grid = Grid::new(80, 1);
        let rows = bl.render_to_grid(
            &mut grid,
            0,
            0,
            0,
            Color::Default,
            Color::Default,
            Color::Default,
            Color::Default,
        );
        assert_eq!(rows, 0);
    }

    #[test]
    fn test_render_to_grid_out_of_bounds() {
        let mut bl = Bufferline::new();
        bl.update_buffers(&[(1, "a.rs".into(), false, false)]);
        let mut grid = Grid::new(80, 1);
        assert_eq!(
            bl.render_to_grid(
                &mut grid,
                5,
                0,
                80,
                Color::Default,
                Color::Default,
                Color::Default,
                Color::Default,
            ),
            0
        );
        assert_eq!(
            bl.render_to_grid(
                &mut grid,
                0,
                80,
                80,
                Color::Default,
                Color::Default,
                Color::Default,
                Color::Default,
            ),
            0
        );
    }

    #[test]
    fn test_render_to_grid_pick_chars_stable_with_scroll() {
        let mut bl = Bufferline::new();
        bl.update_buffers(&[
            (1, "a.rs".into(), false, false),
            (2, "b.rs".into(), false, false),
            (3, "c.rs".into(), false, false),
        ]);
        bl.visible_start = 1;
        bl.enter_pick_mode();

        let mut grid = Grid::new(80, 1);
        bl.render_to_grid(
            &mut grid,
            0,
            0,
            80,
            Color::Default,
            Color::Default,
            Color::Default,
            Color::Default,
        );

        let row_text: String = (0..grid.width())
            .map(|c| grid.get(0, c).unwrap().ch)
            .filter(|ch| !ch.is_whitespace())
            .collect();
        // The visible tabs are b.rs (index 1 -> pick 's') and c.rs (index 2 -> pick 'd').
        assert!(row_text.contains("s🦀b.rs×"), "row_text={row_text:?}");
        assert!(!row_text.contains("a🦀b.rs×"), "row_text={row_text:?}");
    }

    #[test]
    fn test_tab_label_all_combinations() {
        let tab = BufferTab {
            buffer_id: 1,
            name: "x.rs".into(),
            icon: Some('🦀'),
            modified: true,
            readonly: false,
            pinned: false,
            diagnostics_errors: 0,
            diagnostics_warnings: 0,
            active: false,
            last_used: std::time::Instant::now(),
        };

        let label = tab_label(&tab, true, Some('a'), true, true);
        assert!(label.starts_with("a "));
        assert!(label.contains("🦀"));
        assert!(label.contains("x.rs"));
        assert!(label.contains('●'));
        assert!(label.contains('×'));

        let label = tab_label(&tab, false, None, false, false);
        assert_eq!(label, "x.rs●");

        let label = tab_label(&tab, true, None, false, false);
        assert_eq!(label, "x.rs●");
    }

    #[test]
    fn test_file_icon_extensions() {
        let mut bl = Bufferline::new();
        bl.show_buffer_icons = true;
        assert_eq!(bl.file_icon("x.rs"), Some('🦀'));
        assert_eq!(bl.file_icon("x.py"), Some('🐍'));
        assert_eq!(bl.file_icon("x.js"), Some('📜'));
        assert_eq!(bl.file_icon("x.ts"), Some('📜'));
        assert_eq!(bl.file_icon("x.jsx"), Some('📜'));
        assert_eq!(bl.file_icon("x.tsx"), Some('📜'));
        assert_eq!(bl.file_icon("x.html"), Some('🌐'));
        assert_eq!(bl.file_icon("x.css"), Some('🎨'));
        assert_eq!(bl.file_icon("x.json"), Some('📋'));
        assert_eq!(bl.file_icon("x.md"), Some('📝'));
        assert_eq!(bl.file_icon("x.txt"), Some('📝'));
        assert_eq!(bl.file_icon("x.toml"), Some('⚙'));
        assert_eq!(bl.file_icon("x.yaml"), Some('⚙'));
        assert_eq!(bl.file_icon("x.yml"), Some('⚙'));
        assert_eq!(bl.file_icon("x.sh"), Some('🔧'));
        assert_eq!(bl.file_icon("x.bash"), Some('🔧'));
        assert_eq!(bl.file_icon("x.zsh"), Some('🔧'));
        assert_eq!(bl.file_icon("x.c"), Some('🔷'));
        assert_eq!(bl.file_icon("x.cpp"), Some('🔷'));
        assert_eq!(bl.file_icon("x.h"), Some('🔷'));
        assert_eq!(bl.file_icon("x.hpp"), Some('🔷'));
        assert_eq!(bl.file_icon("x.go"), Some('🐹'));
        assert_eq!(bl.file_icon("x.java"), Some('☕'));
        assert_eq!(bl.file_icon("x.unknown"), Some('📄'));
        assert_eq!(bl.file_icon("no_extension"), Some('📄'));
    }

    #[test]
    fn test_render_to_grid_unicode() {
        let mut bl = Bufferline::new();
        bl.update_buffers(&[(1, "文件.rs".into(), false, false)]);
        let mut grid = Grid::new(40, 1);
        bl.render_to_grid(
            &mut grid,
            0,
            0,
            40,
            Color::Default,
            Color::Default,
            Color::Default,
            Color::Default,
        );
        let row_text: String = (0..grid.width())
            .map(|c| grid.get(0, c).unwrap().ch)
            .filter(|ch| !ch.is_whitespace())
            .collect();
        assert!(row_text.contains("🦀文件.rs×"), "row_text={row_text:?}");
    }

    #[test]
    fn test_render_to_grid_modified_indicator() {
        let mut bl = Bufferline::new();
        bl.update_buffers(&[(1, "a.rs".into(), true, false)]);
        let mut grid = Grid::new(40, 1);
        bl.render_to_grid(
            &mut grid,
            0,
            0,
            40,
            Color::Default,
            Color::Default,
            Color::Default,
            Color::Default,
        );
        let row_text: String = (0..grid.width())
            .map(|c| grid.get(0, c).unwrap().ch)
            .collect();
        assert!(row_text.contains('●'));
    }

    #[test]
    fn test_render_to_grid_no_overflow() {
        let mut bl = Bufferline::new();
        bl.update_buffers(&[
            (1, "a.rs".into(), false, false),
            (2, "b.rs".into(), false, false),
            (3, "c.rs".into(), false, false),
        ]);
        let mut grid = Grid::new(10, 1);
        bl.render_to_grid(
            &mut grid,
            0,
            0,
            10,
            Color::Default,
            Color::Default,
            Color::Default,
            Color::Default,
        );
        // No panics and no cells were written beyond the grid width.
        for c in 0..grid.width() {
            assert!(grid.get(0, c).is_some());
        }
    }

    quickcheck! {
        fn prop_clip_to_width_bounded(text: String, width: u8) -> bool {
            let width = width as usize;
            let clipped = clip_to_width(&text, width);
            unicode_width::UnicodeWidthStr::width(clipped.as_str()) <= width
        }
    }

    quickcheck! {
        fn prop_clip_to_width_is_prefix(text: String, width: u8) -> bool {
            let width = width as usize;
            let clipped = clip_to_width(&text, width);
            text.starts_with(&clipped)
        }
    }
}
