//! yvim_renderer — Double-buffered terminal grid renderer with damage tracking.
//!
//! Only redraws changed cells. Tracks per-row damage for efficient output.

pub use yvim_core::{Cell, CellAttributes, Color};

mod batch;
mod cursor;
mod damage;
mod grid;

pub use batch::RenderBatch;
pub use cursor::{CursorShape, CursorState};
pub use damage::{DamageTracker, RowDamage};
pub use grid::Grid;

/// Generate escape sequence output from a grid diff.
pub fn render_grid_diff(grid: &Grid, batch: &mut RenderBatch) {
    batch.hide_cursor();
    let mut last_fg = Color::Default;
    let mut last_bg = Color::Default;
    let mut last_attrs = CellAttributes::empty();

    for (row, diffs) in grid.iter_diffs() {
        let mut col_cursor = None;
        for (col, cell) in diffs {
            if col_cursor != Some(col) {
                batch.move_cursor(col, row);
                col_cursor = Some(col);
            }
            if cell.fg != last_fg {
                batch.set_fg(cell.fg);
                last_fg = cell.fg;
            }
            if cell.bg != last_bg {
                batch.set_bg(cell.bg);
                last_bg = cell.bg;
            }
            if cell.attrs != last_attrs {
                batch.set_attrs(cell.attrs);
                last_attrs = cell.attrs;
            }
            batch.write_char(cell.ch);
            col_cursor = col_cursor
                .map(|c| c + unicode_width::UnicodeWidthChar::width(cell.ch).unwrap_or(1));
        }
    }

    batch.move_cursor(grid.cursor.col, grid.cursor.row);
    if grid.cursor.visible {
        batch.show_cursor();
    }
    batch.set_cursor_shape(grid.cursor.shape);
}

#[cfg(test)]
mod tests {
    use super::*;

    fn make_grid_with_diff() -> Grid {
        let mut g = Grid::new(10, 5);
        g.clear();
        g.put_str(1, 2, "Hi", Color::RED, Color::BLACK, CellAttributes::BOLD);
        g
    }

    #[test]
    fn test_grid_basic() {
        let mut g = Grid::new(10, 5);
        assert_eq!(g.width(), 10);
        assert_eq!(g.height(), 5);
        let cell = Cell {
            ch: 'X',
            fg: Color::RED,
            bg: Color::BLACK,
            attrs: CellAttributes::BOLD,
        };
        g.set(2, 3, cell);
        assert_eq!(g.get(2, 3), Some(&cell));
    }

    #[test]
    fn test_damage_tracking() {
        let mut dt = DamageTracker::new(5);
        dt.clear();
        dt.mark_cell(2, 3);
        assert!(matches!(dt.damage(2), Some(RowDamage::Partial(r)) if r.start == 3 && r.end == 4));
        dt.mark_row(1);
        assert!(matches!(dt.damage(1), Some(RowDamage::Full)));
    }

    #[test]
    fn test_render_batch() {
        let mut b = RenderBatch::new();
        b.move_cursor(5, 10);
        b.set_fg(Color::Rgb(255, 0, 0));
        b.write_char('A');
        assert!(b.as_str().contains("\x1b[11;6H"));
        assert!(b.as_str().contains("\x1b[38;2;255;0;0m"));
    }

    #[test]
    fn render_grid_diff_hides_cursor_then_restores() {
        let g = make_grid_with_diff();
        let mut b = RenderBatch::new();
        render_grid_diff(&g, &mut b);
        let s = b.as_str();
        assert!(s.contains("\x1b[?25l"));
        assert!(s.contains("\x1b[?25h"));
    }

    #[test]
    fn render_grid_diff_moves_cursor_to_changed_cells() {
        let g = make_grid_with_diff();
        let mut b = RenderBatch::new();
        render_grid_diff(&g, &mut b);
        // Cursor moved to row 2, col 3 (1-based: 2;3H).
        assert!(b.as_str().contains("\x1b[2;3H"));
    }

    #[test]
    fn render_grid_diff_sets_foreground_color() {
        let g = make_grid_with_diff();
        let mut b = RenderBatch::new();
        render_grid_diff(&g, &mut b);
        assert!(b.as_str().contains("\x1b[38;2;255;0;0m"));
    }

    #[test]
    fn render_grid_diff_sets_background_color() {
        let g = make_grid_with_diff();
        let mut b = RenderBatch::new();
        render_grid_diff(&g, &mut b);
        assert!(b.as_str().contains("\x1b[48;2;0;0;0m"));
    }

    #[test]
    fn render_grid_diff_sets_attributes() {
        let g = make_grid_with_diff();
        let mut b = RenderBatch::new();
        render_grid_diff(&g, &mut b);
        assert!(b.as_str().contains("\x1b[1m"));
    }

    #[test]
    fn render_grid_diff_writes_changed_characters() {
        let g = make_grid_with_diff();
        let mut b = RenderBatch::new();
        render_grid_diff(&g, &mut b);
        assert!(b.as_str().contains('H'));
        assert!(b.as_str().contains('i'));
    }

    #[test]
    fn render_grid_diff_positions_cursor_at_grid_cursor() {
        let mut g = make_grid_with_diff();
        g.cursor.row = 4;
        g.cursor.col = 7;
        let mut b = RenderBatch::new();
        render_grid_diff(&g, &mut b);
        // 1-based cursor position.
        assert!(b.as_str().contains("\x1b[5;8H"));
    }

    #[test]
    fn render_grid_diff_hides_cursor_when_invisible() {
        let mut g = make_grid_with_diff();
        g.cursor.visible = false;
        let mut b = RenderBatch::new();
        render_grid_diff(&g, &mut b);
        assert!(b.as_str().contains("\x1b[?25l"));
        assert!(!b.as_str().contains("\x1b[?25h"));
    }

    #[test]
    fn render_grid_diff_sets_cursor_shape() {
        let mut g = make_grid_with_diff();
        g.cursor.shape = CursorShape::Line;
        let mut b = RenderBatch::new();
        render_grid_diff(&g, &mut b);
        assert!(b.as_str().contains("\x1b[6 q"));
    }

    #[test]
    fn render_grid_diff_empty_when_no_changes() {
        let mut g = Grid::new(10, 5);
        g.clear();
        let mut b = RenderBatch::new();
        render_grid_diff(&g, &mut b);
        let s = b.as_str();
        // Only cursor positioning and shape commands.
        assert!(s.contains("\x1b[1;1H"));
        assert!(s.contains("\x1b[2 q"));
    }

    #[test]
    fn render_grid_diff_multiple_rows() {
        let mut g = Grid::new(10, 5);
        g.clear();
        g.put_str(
            0,
            0,
            "A",
            Color::RED,
            Color::Default,
            CellAttributes::empty(),
        );
        g.put_str(
            2,
            0,
            "B",
            Color::BLUE,
            Color::Default,
            CellAttributes::empty(),
        );
        let mut b = RenderBatch::new();
        render_grid_diff(&g, &mut b);
        let s = b.as_str();
        assert!(s.contains('A'));
        assert!(s.contains('B'));
        assert!(s.contains("\x1b[1;1H"));
        assert!(s.contains("\x1b[3;1H"));
    }

    #[test]
    fn render_grid_diff_avoids_redundant_cursor_moves() {
        let mut g = Grid::new(10, 5);
        g.clear();
        g.put_str(
            0,
            0,
            "ABC",
            Color::RED,
            Color::Default,
            CellAttributes::empty(),
        );
        let mut b = RenderBatch::new();
        render_grid_diff(&g, &mut b);
        let s = b.as_str();
        // No cursor moves within the contiguous run; only the initial and final
        // cursor positioning commands should reference row 1.
        assert!(!s.contains("\x1b[1;2H"));
        assert!(!s.contains("\x1b[1;3H"));
        assert!(!s.contains("\x1b[1;4H"));
    }

    #[test]
    fn public_re_exports_are_available() {
        let _: Cell = Cell::default();
        let _: Color = Color::Default;
        let _: CellAttributes = CellAttributes::empty();
        let _: CursorShape = CursorShape::Block;
        let _: CursorState = CursorState::default();
        let _: RowDamage = RowDamage::Full;
        let _ = DamageTracker::new(1);
        let _ = RenderBatch::new();
        let _ = Grid::new(1, 1);
    }

    #[test]
    fn render_grid_diff_with_wide_char_advances_cursor() {
        let mut g = Grid::new(10, 5);
        g.clear();
        g.put_str(
            0,
            0,
            "中A",
            Color::RED,
            Color::Default,
            CellAttributes::empty(),
        );
        let mut b = RenderBatch::new();
        render_grid_diff(&g, &mut b);
        let s = b.as_str();
        // The wide char occupies two columns, so the renderer's internal cursor
        // advances by 2 and no redundant move is emitted before the next char.
        assert!(s.contains('中'));
        assert!(s.contains('A'));
        assert!(!s.contains("\x1b[1;3H"));
    }

    #[test]
    fn render_grid_diff_color_transition_emits_both_sequences() {
        let mut g = Grid::new(10, 5);
        g.clear();
        g.put_str(
            0,
            0,
            "A",
            Color::RED,
            Color::Default,
            CellAttributes::empty(),
        );
        g.put_str(
            0,
            1,
            "B",
            Color::BLUE,
            Color::Default,
            CellAttributes::empty(),
        );
        let mut b = RenderBatch::new();
        render_grid_diff(&g, &mut b);
        let s = b.as_str();
        assert!(s.contains("\x1b[38;2;255;0;0m"));
        assert!(s.contains("\x1b[38;2;0;0;255m"));
    }

    #[test]
    fn render_grid_diff_attribute_transition_emits_reset() {
        let mut g = Grid::new(10, 5);
        g.clear();
        g.put_str(
            0,
            0,
            "A",
            Color::Default,
            Color::Default,
            CellAttributes::BOLD,
        );
        g.put_str(
            0,
            1,
            "B",
            Color::Default,
            Color::Default,
            CellAttributes::ITALIC,
        );
        let mut b = RenderBatch::new();
        render_grid_diff(&g, &mut b);
        let s = b.as_str();
        assert!(s.contains("\x1b[0m"));
        assert!(s.contains("\x1b[1m"));
        assert!(s.contains("\x1b[3m"));
    }

    #[test]
    fn render_grid_diff_with_multiple_changed_rows_in_order() {
        let mut g = Grid::new(10, 5);
        g.clear();
        g.put_str(
            0,
            0,
            "A",
            Color::RED,
            Color::Default,
            CellAttributes::empty(),
        );
        g.put_str(
            2,
            0,
            "B",
            Color::RED,
            Color::Default,
            CellAttributes::empty(),
        );
        g.put_str(
            4,
            0,
            "C",
            Color::RED,
            Color::Default,
            CellAttributes::empty(),
        );
        let mut b = RenderBatch::new();
        render_grid_diff(&g, &mut b);
        let s = b.as_str();
        assert!(s.contains("\x1b[1;1H"));
        assert!(s.contains("\x1b[3;1H"));
        assert!(s.contains("\x1b[5;1H"));
    }

    #[test]
    fn render_grid_diff_invisible_cursor_has_no_show() {
        let mut g = Grid::new(10, 5);
        g.clear();
        g.put_str(
            0,
            0,
            "A",
            Color::RED,
            Color::Default,
            CellAttributes::empty(),
        );
        g.cursor.visible = false;
        let mut b = RenderBatch::new();
        render_grid_diff(&g, &mut b);
        let s = b.as_str();
        assert!(s.contains("\x1b[?25l"));
        assert!(!s.contains("\x1b[?25h"));
    }

    #[test]
    fn render_grid_diff_with_no_changes_only_positions_cursor() {
        let mut g = Grid::new(10, 5);
        g.clear();
        g.cursor.row = 2;
        g.cursor.col = 3;
        let mut b = RenderBatch::new();
        render_grid_diff(&g, &mut b);
        let s = b.as_str();
        assert!(s.contains("\x1b[?25l"));
        assert!(s.contains("\x1b[3;4H"));
        assert!(s.contains("\x1b[?25h"));
        assert!(s.contains("\x1b[2 q"));
    }

    quickcheck::quickcheck! {
        fn render_grid_diff_produces_valid_utf8(width: u8, height: u8, content: String) -> bool {
            let width = (width % 15).max(1) as usize;
            let height = (height % 15).max(1) as usize;
            let mut g = Grid::new(width, height);
            g.put_str(0, 0, &content, Color::RED, Color::BLACK, CellAttributes::BOLD);
            let mut b = RenderBatch::new();
            render_grid_diff(&g, &mut b);
            std::str::from_utf8(b.as_str().as_bytes()).is_ok()
        }
    }
}
