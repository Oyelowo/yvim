//! Statusline rendering and state management.

use crate::state::Statusline;
use yvim_colors::Theme;
use yvim_core::CellAttributes;
use yvim_renderer::Grid;

impl Statusline {
    /// Render the statusline into segments that fit within `width` columns.
    pub fn render(&self, width: usize) -> Vec<crate::StatuslineSegment> {
        crate::render::render(self, width)
    }

    /// Render the statusline directly into a [`Grid`] using the given theme.
    ///
    /// Returns the number of columns drawn.
    pub fn render_to_grid(
        &self,
        grid: &mut Grid,
        row: usize,
        col: usize,
        width: usize,
        theme: &Theme,
    ) -> usize {
        let mut x = col;
        for seg in self.render(width) {
            let fg = seg.fg.to_renderer_color(theme);
            let bg = seg.bg.to_renderer_color(theme);
            let mut attrs = CellAttributes::empty();
            if seg.bold {
                attrs |= CellAttributes::BOLD;
            }
            if seg.italic {
                attrs |= CellAttributes::ITALIC;
            }
            grid.put_str(row, x, &seg.text, fg, bg, attrs);
            x += unicode_width::UnicodeWidthStr::width(seg.text.as_str());
        }
        x.saturating_sub(col)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::StatuslineMode;
    use yvim_colors::{Color, HighlightGroup, HighlightStyle, Theme};
    use yvim_core::Color as CoreColor;

    fn test_theme() -> Theme {
        let mut theme = Theme::new("test");
        theme.add_highlight(
            HighlightGroup::StatusLine,
            HighlightStyle::new().with_fg(Color::Rgb(200, 200, 200)),
        );
        theme.add_highlight(
            HighlightGroup::StatusLineNC,
            HighlightStyle::new().with_fg(Color::Rgb(100, 100, 100)),
        );
        theme.add_highlight(
            HighlightGroup::ModeMsg,
            HighlightStyle::new().with_fg(Color::Rgb(0, 255, 0)),
        );
        theme.add_highlight(
            HighlightGroup::Visual,
            HighlightStyle::new().with_fg(Color::Rgb(0, 0, 255)),
        );
        theme.add_highlight(
            HighlightGroup::Error,
            HighlightStyle::new().with_fg(Color::Rgb(255, 0, 0)),
        );
        theme
    }

    #[test]
    fn test_statusline_render() {
        let mut sl = Statusline::new();
        sl.mode = StatuslineMode::Insert;
        sl.file_path = "src/main.rs".to_string();
        sl.line = 42;
        sl.col = 10;
        sl.total_lines = 100;
        sl.percent = 42;
        sl.modified = true;
        sl.git_branch = Some("main".to_string());
        sl.diagnostics_errors = 2;
        sl.diagnostics_warnings = 1;

        let segments = sl.render(120);
        let text: String = segments.iter().map(|s| s.text.as_str()).collect();
        assert!(text.contains("INSERT"));
        assert!(text.contains("src/main.rs"));
        assert!(text.contains("main"));
        assert!(text.contains("42:10"));
        assert!(text.contains("✘ 2"));
        assert!(text.contains("▲ 1"));
    }

    #[test]
    fn test_statusline_minimal() {
        let sl = Statusline::new();
        let segments = sl.render(80);
        let text: String = segments.iter().map(|s| s.text.as_str()).collect();
        assert!(text.contains("NORMAL"));
        assert!(text.contains("1:1"));
    }

    #[test]
    fn test_statusline_all_modes() {
        for mode in [
            StatuslineMode::Normal,
            StatuslineMode::Insert,
            StatuslineMode::Visual,
            StatuslineMode::Replace,
            StatuslineMode::Command,
            StatuslineMode::Terminal,
            StatuslineMode::OperatorPending,
        ] {
            let mut sl = Statusline::new();
            sl.mode = mode;
            let segments = sl.render(80);
            assert!(!segments.is_empty(), "mode {:?} should render", mode);
        }
    }

    #[test]
    fn test_statusline_macro_recording() {
        let mut sl = Statusline::new();
        sl.macro_recording = Some('q');
        let segments = sl.render(80);
        let text: String = segments.iter().map(|s| s.text.as_str()).collect();
        assert!(text.contains("recording @q"));
    }

    #[test]
    fn test_statusline_search_count() {
        let mut sl = Statusline::new();
        sl.search_count = Some((3, 10));
        let segments = sl.render(80);
        let text: String = segments.iter().map(|s| s.text.as_str()).collect();
        assert!(text.contains("[3/10]"));
    }

    #[test]
    fn test_statusline_readonly() {
        let mut sl = Statusline::new();
        sl.readonly = true;
        let segments = sl.render(80);
        let text: String = segments.iter().map(|s| s.text.as_str()).collect();
        assert!(text.contains("🔒"));
    }

    #[test]
    fn test_statusline_unicode_width() {
        let mut sl = Statusline::new();
        sl.file_path = "🔒 locked.rs".to_string();
        let segments = sl.render(60);
        let text: String = segments.iter().map(|s| s.text.as_str()).collect();
        // Multi-byte characters (emojis) must be measured by display width, not byte
        // length, otherwise the padding calculation overestimates available space.
        assert_eq!(unicode_width::UnicodeWidthStr::width(text.as_str()), 60);
    }

    #[test]
    fn test_statusline_render_to_grid() {
        let mut sl = Statusline::new();
        sl.mode = StatuslineMode::Insert;
        sl.file_path = "main.rs".to_string();

        let theme = test_theme();
        let mut grid = Grid::new(80, 1);
        let drawn = sl.render_to_grid(&mut grid, 0, 0, 80, &theme);
        assert_eq!(drawn, 80);

        let row_text: String = (0..80)
            .filter_map(|c| grid.get(0, c).map(|cell| cell.ch))
            .collect();
        assert!(row_text.contains("INSERT"));
        assert!(row_text.contains("main.rs"));
    }

    #[test]
    fn test_statusline_render_to_grid_theme_color() {
        let mut sl = Statusline::new();
        sl.mode = StatuslineMode::Insert;

        let theme = test_theme();
        let mut grid = Grid::new(20, 1);
        sl.render_to_grid(&mut grid, 0, 0, 20, &theme);

        // The mode segment background is resolved from the theme (Insert -> ModeMsg).
        let cell = grid.get(0, 1).unwrap();
        assert_eq!(cell.bg, CoreColor::Rgb(0, 255, 0));
    }

    #[test]
    fn test_statusline_overflow_truncates_right() {
        let mut sl = Statusline::new();
        sl.file_path = "src/main.rs".to_string();
        sl.diagnostics_errors = 5;
        sl.lsp_status = Some("rust-analyzer".to_string());
        sl.git_branch = Some("feature".to_string());

        let segments = sl.render(45);
        let text: String = segments.iter().map(|s| s.text.as_str()).collect();
        assert_eq!(unicode_width::UnicodeWidthStr::width(text.as_str()), 45);
        assert!(text.contains("NORMAL"));
        assert!(text.contains("src/main.rs"));
    }

    #[test]
    fn test_statusline_overflow_truncates_path() {
        let mut sl = Statusline::new();
        sl.file_path = "very/long/path/to/the/source/file.rs".to_string();

        let segments = sl.render(30);
        let text: String = segments.iter().map(|s| s.text.as_str()).collect();
        assert_eq!(unicode_width::UnicodeWidthStr::width(text.as_str()), 30);
        assert!(text.contains("…"));
    }

    #[test]
    fn test_statusline_render_to_grid_offset_column() {
        let mut sl = Statusline::new();
        sl.mode = StatuslineMode::Visual;
        sl.file_path = "x.rs".to_string();

        let theme = test_theme();
        let mut grid = Grid::new(80, 1);
        let drawn = sl.render_to_grid(&mut grid, 0, 5, 40, &theme);
        assert_eq!(drawn, 40);

        let row_text: String = (0..80)
            .filter_map(|c| grid.get(0, c).map(|cell| cell.ch))
            .collect();
        assert!(row_text.contains("VISUAL"));
        assert!(row_text.contains("x.rs"));
    }

    #[test]
    fn test_statusline_render_to_grid_out_of_bounds_row_is_noop() {
        let sl = Statusline::new();
        let theme = test_theme();
        let mut grid = Grid::new(10, 1);
        let drawn = sl.render_to_grid(&mut grid, 5, 0, 10, &theme);
        assert_eq!(drawn, 10);
        for c in 0..10 {
            assert_eq!(grid.get(0, c).unwrap().ch, ' ');
        }
    }

    #[test]
    fn test_statusline_render_to_grid_honors_grid_width() {
        let mut sl = Statusline::new();
        sl.file_path = "long_file_name.rs".to_string();

        let theme = test_theme();
        let mut grid = Grid::new(10, 1);
        let drawn = sl.render_to_grid(&mut grid, 0, 0, 80, &theme);
        // render_to_grid returns the computed layout width, not the clipped grid width.
        assert_eq!(drawn, 80);
        let row_text: String = (0..10)
            .filter_map(|c| grid.get(0, c).map(|cell| cell.ch))
            .collect();
        assert!(row_text.contains("NORMAL"));
    }

    #[test]
    fn test_statusline_render_to_grid_applies_attributes() {
        let mut sl = Statusline::new();
        sl.mode = StatuslineMode::Insert;

        let theme = test_theme();
        let mut grid = Grid::new(20, 1);
        sl.render_to_grid(&mut grid, 0, 0, 20, &theme);

        let cell = grid.get(0, 1).unwrap();
        assert!(cell.attrs.contains(yvim_core::CellAttributes::BOLD));
    }
}
