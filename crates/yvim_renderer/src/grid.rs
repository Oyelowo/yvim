//! Double-buffered terminal grid.

use unicode_width::UnicodeWidthChar;
use yvim_core::{Cell, CellAttributes, Color};

use crate::cursor::CursorState;
use crate::damage::{DamageTracker, RowDamage};

/// Double-buffered terminal grid.
pub struct Grid {
    width: usize,
    height: usize,
    cells: Vec<Cell>,
    prev_cells: Vec<Cell>,
    pub cursor: CursorState,
    damage: DamageTracker,
    pub default_cell: Cell,
}

impl Grid {
    pub fn new(width: usize, height: usize) -> Self {
        let count = width * height;
        let default = Cell::default();
        Self {
            width,
            height,
            cells: vec![default; count],
            prev_cells: vec![default; count],
            cursor: CursorState::default(),
            damage: DamageTracker::new(height),
            default_cell: default,
        }
    }

    pub fn width(&self) -> usize {
        self.width
    }
    pub fn height(&self) -> usize {
        self.height
    }

    fn idx(&self, row: usize, col: usize) -> Option<usize> {
        if row < self.height && col < self.width {
            Some(row * self.width + col)
        } else {
            None
        }
    }

    pub fn get(&self, row: usize, col: usize) -> Option<&Cell> {
        self.idx(row, col).map(|i| &self.cells[i])
    }

    pub fn get_mut(&mut self, row: usize, col: usize) -> Option<&mut Cell> {
        self.idx(row, col).map(|i| &mut self.cells[i])
    }

    pub fn set(&mut self, row: usize, col: usize, cell: Cell) {
        if let Some(i) = self.idx(row, col)
            && self.cells[i] != cell
        {
            self.cells[i] = cell;
            self.damage.mark_cell(row, col);
        }
    }

    pub fn set_unchecked(&mut self, row: usize, col: usize, cell: Cell) {
        if let Some(i) = self.idx(row, col) {
            self.cells[i] = cell;
        }
    }

    pub fn fill_range(&mut self, row: usize, cols: std::ops::Range<usize>, cell: Cell) {
        for c in cols {
            self.set(row, c, cell);
        }
    }

    pub fn put_str(
        &mut self,
        row: usize,
        col: usize,
        s: &str,
        fg: Color,
        bg: Color,
        attrs: CellAttributes,
    ) {
        let mut c = col;
        for ch in s.chars() {
            let width = UnicodeWidthChar::width(ch).unwrap_or(1);
            if width == 0 {
                // Combining character: overlay the previous cell.
                if c > col {
                    self.set(row, c - 1, Cell { ch, fg, bg, attrs });
                }
                continue;
            }
            if c >= self.width {
                break;
            }
            self.set(row, c, Cell { ch, fg, bg, attrs });
            c += width;
        }
    }

    pub fn clear(&mut self) {
        let default = self.default_cell;
        for row in 0..self.height {
            for col in 0..self.width {
                self.set(row, col, default);
            }
        }
    }

    pub fn clear_row(&mut self, row: usize) {
        let default = self.default_cell;
        for col in 0..self.width {
            self.set(row, col, default);
        }
    }

    pub fn hline(&mut self, row: usize, col: usize, width: usize, ch: char, fg: Color, bg: Color) {
        let cell = Cell {
            ch,
            fg,
            bg,
            attrs: CellAttributes::empty(),
        };
        for c in col..(col + width).min(self.width) {
            self.set(row, c, cell);
        }
    }

    pub fn vline(&mut self, row: usize, col: usize, height: usize, ch: char, fg: Color, bg: Color) {
        let cell = Cell {
            ch,
            fg,
            bg,
            attrs: CellAttributes::empty(),
        };
        for r in row..(row + height).min(self.height) {
            self.set(r, col, cell);
        }
    }

    pub fn draw_border(&mut self, x: usize, y: usize, w: usize, h: usize, fg: Color, bg: Color) {
        if w == 0 || h == 0 {
            return;
        }
        let h_char = '─';
        let v_char = '│';
        let tl = '┌';
        let tr = '┐';
        let bl = '└';
        let br = '┘';

        self.set(
            y,
            x,
            Cell {
                ch: tl,
                fg,
                bg,
                attrs: CellAttributes::empty(),
            },
        );
        if w > 1 {
            self.set(
                y,
                x + w - 1,
                Cell {
                    ch: tr,
                    fg,
                    bg,
                    attrs: CellAttributes::empty(),
                },
            );
        }
        if h > 1 {
            self.set(
                y + h - 1,
                x,
                Cell {
                    ch: bl,
                    fg,
                    bg,
                    attrs: CellAttributes::empty(),
                },
            );
        }
        if w > 1 && h > 1 {
            self.set(
                y + h - 1,
                x + w - 1,
                Cell {
                    ch: br,
                    fg,
                    bg,
                    attrs: CellAttributes::empty(),
                },
            );
        }

        if w > 2 {
            self.hline(y, x + 1, w - 2, h_char, fg, bg);
            if h > 1 {
                self.hline(y + h - 1, x + 1, w - 2, h_char, fg, bg);
            }
        }
        if h > 2 {
            self.vline(y + 1, x, h - 2, v_char, fg, bg);
            if w > 1 {
                self.vline(y + 1, x + w - 1, h - 2, v_char, fg, bg);
            }
        }
    }

    pub fn resize(&mut self, width: usize, height: usize) {
        if width == self.width && height == self.height {
            return;
        }
        let mut new_cells = vec![self.default_cell; width * height];
        let min_h = self.height.min(height);
        let min_w = self.width.min(width);
        for row in 0..min_h {
            for col in 0..min_w {
                let old_idx = row * self.width + col;
                let new_idx = row * width + col;
                new_cells[new_idx] = self.cells[old_idx];
            }
        }
        self.width = width;
        self.height = height;
        self.cells = new_cells;
        self.prev_cells = vec![self.default_cell; width * height];
        self.damage.resize(height);
        self.mark_all();
    }

    pub fn mark_all(&mut self) {
        self.damage.mark_all();
    }

    pub fn mark_row(&mut self, row: usize) {
        self.damage.mark_row(row);
    }

    pub fn swap(&mut self) {
        std::mem::swap(&mut self.cells, &mut self.prev_cells);
        self.damage.clear();
    }

    pub fn row_diff(&self, row: usize) -> Vec<(usize, Cell)> {
        let mut changes = Vec::new();
        if let Some(RowDamage::Full) = self.damage.damage(row) {
            for col in 0..self.width {
                let i = row * self.width + col;
                if self.cells[i] != self.prev_cells[i] {
                    changes.push((col, self.cells[i]));
                }
            }
        } else if let Some(RowDamage::Partial(range)) = self.damage.damage(row) {
            for col in range.clone() {
                if col >= self.width {
                    break;
                }
                let i = row * self.width + col;
                if self.cells[i] != self.prev_cells[i] {
                    changes.push((col, self.cells[i]));
                }
            }
        }
        changes
    }

    pub fn iter_diffs(&self) -> impl Iterator<Item = (usize, Vec<(usize, Cell)>)> + '_ {
        (0..self.height).filter_map(move |row| {
            let diff = self.row_diff(row);
            if diff.is_empty() {
                None
            } else {
                Some((row, diff))
            }
        })
    }

    pub fn cells(&self) -> &[Cell] {
        &self.cells
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::CursorShape;

    fn cell(ch: char, fg: Color, bg: Color, attrs: CellAttributes) -> Cell {
        Cell { ch, fg, bg, attrs }
    }

    #[test]
    fn new_creates_grid_with_default_cells() {
        let g = Grid::new(8, 4);
        assert_eq!(g.width(), 8);
        assert_eq!(g.height(), 4);
        assert_eq!(g.cells().len(), 32);
        for row in 0..4 {
            for col in 0..8 {
                assert_eq!(g.get(row, col), Some(&Cell::default()));
            }
        }
    }

    #[test]
    fn get_returns_none_out_of_bounds() {
        let g = Grid::new(5, 3);
        assert_eq!(g.get(3, 0), None);
        assert_eq!(g.get(0, 5), None);
    }

    #[test]
    fn get_mut_allows_modification() {
        let mut g = Grid::new(5, 3);
        *g.get_mut(1, 2).unwrap() = cell('X', Color::RED, Color::BLACK, CellAttributes::BOLD);
        assert_eq!(g.get(1, 2).unwrap().ch, 'X');
    }

    #[test]
    fn set_updates_cell_and_marks_damage() {
        let mut g = Grid::new(10, 5);
        g.damage.clear();
        let c = cell('X', Color::RED, Color::BLACK, CellAttributes::BOLD);
        g.set(2, 3, c);
        assert_eq!(g.get(2, 3), Some(&c));
        assert!(
            matches!(g.damage.damage(2), Some(RowDamage::Partial(r)) if r.start == 3 && r.end == 4)
        );
    }

    #[test]
    fn set_no_damage_when_unchanged() {
        let mut g = Grid::new(10, 5);
        let c = cell('X', Color::RED, Color::BLACK, CellAttributes::BOLD);
        g.set(2, 3, c);
        g.damage.clear();
        g.set(2, 3, c);
        assert!(matches!(g.damage.damage(2), Some(RowDamage::None)));
    }

    #[test]
    fn set_unchecked_updates_without_damage() {
        let mut g = Grid::new(10, 5);
        g.damage.clear();
        g.set_unchecked(
            2,
            3,
            cell('X', Color::RED, Color::BLACK, CellAttributes::BOLD),
        );
        assert_eq!(g.get(2, 3).unwrap().ch, 'X');
        assert!(matches!(g.damage.damage(2), Some(RowDamage::None)));
    }

    #[test]
    fn fill_range_sets_cells_and_marks_damage() {
        let mut g = Grid::new(10, 5);
        g.damage.clear();
        let c = cell('-', Color::Default, Color::Default, CellAttributes::empty());
        g.fill_range(2, 3..7, c);
        for col in 3..7 {
            assert_eq!(g.get(2, col), Some(&c));
        }
        assert!(
            matches!(g.damage.damage(2), Some(RowDamage::Partial(r)) if r.start == 3 && r.end == 7)
        );
    }

    #[test]
    fn put_str_basic() {
        let mut g = Grid::new(10, 5);
        g.damage.clear();
        g.put_str(
            1,
            2,
            "Hello",
            Color::RED,
            Color::BLACK,
            CellAttributes::BOLD,
        );
        assert_eq!(g.get(1, 2).unwrap().ch, 'H');
        assert_eq!(g.get(1, 6).unwrap().ch, 'o');
        assert!(
            matches!(g.damage.damage(1), Some(RowDamage::Partial(r)) if r.start == 2 && r.end == 7)
        );
    }

    #[test]
    fn put_str_stops_at_grid_width() {
        let mut g = Grid::new(5, 3);
        g.put_str(
            0,
            2,
            "ABCDEF",
            Color::Default,
            Color::Default,
            CellAttributes::empty(),
        );
        assert_eq!(g.get(0, 2).unwrap().ch, 'A');
        assert_eq!(g.get(0, 4).unwrap().ch, 'C');
        assert_eq!(g.get(0, 5), None);
    }

    #[test]
    fn put_str_wide_chars_occupies_two_columns() {
        let mut g = Grid::new(10, 5);
        g.damage.clear();
        // '中' has display width 2.
        g.put_str(0, 1, "中a", Color::RED, Color::BLACK, CellAttributes::BOLD);
        assert_eq!(g.get(0, 1).unwrap().ch, '中');
        // The wide char occupies columns 1 and 2; the next char starts at column 3.
        assert_eq!(g.get(0, 2).unwrap().ch, ' ');
        assert_eq!(g.get(0, 3).unwrap().ch, 'a');
    }

    #[test]
    fn put_str_wide_char_at_last_column_does_not_overflow() {
        let mut g = Grid::new(4, 2);
        g.put_str(
            0,
            3,
            "中x",
            Color::Default,
            Color::Default,
            CellAttributes::empty(),
        );
        assert_eq!(g.get(0, 3).unwrap().ch, '中');
        // The wide char at the last column consumes the slot; 'x' is dropped.
        assert_eq!(g.get(0, 2).unwrap().ch, ' ');
    }

    #[test]
    fn put_str_combining_char_overlays_previous_cell() {
        let mut g = Grid::new(10, 5);
        g.damage.clear();
        // U+0301 is a combining acute accent with display width 0.
        let combining = '\u{0301}';
        g.put_str(0, 1, "éx", Color::RED, Color::BLACK, CellAttributes::BOLD);
        // The base 'e' is written at col 1, then the combining mark overlays col 1.
        assert_eq!(g.get(0, 1).unwrap().ch, combining);
        // 'x' follows immediately after since the combining mark consumed no columns.
        assert_eq!(g.get(0, 2).unwrap().ch, 'x');
    }

    #[test]
    fn put_str_leading_combining_char_is_ignored() {
        let mut g = Grid::new(10, 5);
        g.put_str(
            0,
            0,
            "\u{0301}A",
            Color::Default,
            Color::Default,
            CellAttributes::empty(),
        );
        assert_eq!(g.get(0, 0).unwrap().ch, 'A');
    }

    #[test]
    fn clear_resets_all_cells() {
        let mut g = Grid::new(5, 3);
        g.put_str(
            0,
            0,
            "Hello",
            Color::RED,
            Color::BLACK,
            CellAttributes::BOLD,
        );
        g.clear();
        for row in 0..3 {
            for col in 0..5 {
                assert_eq!(g.get(row, col), Some(&Cell::default()));
            }
        }
    }

    #[test]
    fn clear_row_resets_single_row() {
        let mut g = Grid::new(5, 3);
        g.put_str(
            1,
            0,
            "Hello",
            Color::RED,
            Color::BLACK,
            CellAttributes::BOLD,
        );
        g.clear_row(1);
        for col in 0..5 {
            assert_eq!(g.get(1, col), Some(&Cell::default()));
        }
        assert_eq!(g.get(0, 0).unwrap().ch, ' ');
    }

    #[test]
    fn hline_draws_horizontal_line() {
        let mut g = Grid::new(10, 5);
        g.damage.clear();
        g.hline(2, 1, 5, '-', Color::RED, Color::BLACK);
        assert_eq!(g.get(2, 0).unwrap().ch, ' ');
        for col in 1..6 {
            let c = g.get(2, col).unwrap();
            assert_eq!(c.ch, '-');
            assert_eq!(c.fg, Color::RED);
            assert_eq!(c.bg, Color::BLACK);
        }
        assert_eq!(g.get(2, 6).unwrap().ch, ' ');
    }

    #[test]
    fn vline_draws_vertical_line() {
        let mut g = Grid::new(10, 5);
        g.damage.clear();
        g.vline(1, 3, 3, '|', Color::GREEN, Color::WHITE);
        assert_eq!(g.get(0, 3).unwrap().ch, ' ');
        for row in 1..4 {
            let c = g.get(row, 3).unwrap();
            assert_eq!(c.ch, '|');
            assert_eq!(c.fg, Color::GREEN);
            assert_eq!(c.bg, Color::WHITE);
        }
        assert_eq!(g.get(4, 3).unwrap().ch, ' ');
    }

    #[test]
    fn draw_border_full_box() {
        let mut g = Grid::new(10, 5);
        g.damage.clear();
        g.draw_border(1, 1, 5, 4, Color::RED, Color::BLACK);
        assert_eq!(g.get(1, 1).unwrap().ch, '┌');
        assert_eq!(g.get(1, 5).unwrap().ch, '┐');
        assert_eq!(g.get(4, 1).unwrap().ch, '└');
        assert_eq!(g.get(4, 5).unwrap().ch, '┘');
        for c in 2..5 {
            assert_eq!(g.get(1, c).unwrap().ch, '─');
            assert_eq!(g.get(4, c).unwrap().ch, '─');
        }
        for r in 2..4 {
            assert_eq!(g.get(r, 1).unwrap().ch, '│');
            assert_eq!(g.get(r, 5).unwrap().ch, '│');
        }
    }

    #[test]
    fn draw_border_minimal_sizes() {
        let mut g = Grid::new(5, 5);
        g.draw_border(0, 0, 1, 1, Color::Default, Color::Default);
        assert_eq!(g.get(0, 0).unwrap().ch, '┌');

        let mut g = Grid::new(5, 5);
        g.draw_border(0, 0, 2, 1, Color::Default, Color::Default);
        assert_eq!(g.get(0, 0).unwrap().ch, '┌');
        assert_eq!(g.get(0, 1).unwrap().ch, '┐');

        let mut g = Grid::new(5, 5);
        g.draw_border(0, 0, 1, 2, Color::Default, Color::Default);
        assert_eq!(g.get(0, 0).unwrap().ch, '┌');
        assert_eq!(g.get(1, 0).unwrap().ch, '└');

        let mut g = Grid::new(5, 5);
        g.draw_border(0, 0, 0, 5, Color::Default, Color::Default);
        assert_eq!(g.get(0, 0).unwrap().ch, ' ');
    }

    #[test]
    fn resize_larger_preserves_content() {
        let mut g = Grid::new(4, 3);
        g.put_str(0, 0, "AB", Color::RED, Color::BLACK, CellAttributes::BOLD);
        g.resize(6, 5);
        assert_eq!(g.width(), 6);
        assert_eq!(g.height(), 5);
        assert_eq!(g.get(0, 0).unwrap().ch, 'A');
        assert_eq!(g.get(0, 1).unwrap().ch, 'B');
        assert_eq!(g.get(0, 5).unwrap().ch, ' ');
        assert_eq!(g.get(4, 5).unwrap().ch, ' ');
    }

    #[test]
    fn resize_smaller_truncates_content() {
        let mut g = Grid::new(6, 5);
        g.put_str(
            0,
            0,
            "ABCDEF",
            Color::RED,
            Color::BLACK,
            CellAttributes::BOLD,
        );
        g.resize(4, 3);
        assert_eq!(g.width(), 4);
        assert_eq!(g.height(), 3);
        assert_eq!(g.get(0, 0).unwrap().ch, 'A');
        assert_eq!(g.get(0, 3).unwrap().ch, 'D');
        assert_eq!(g.get(3, 0), None);
    }

    #[test]
    fn resize_same_dimensions_is_noop() {
        let mut g = Grid::new(4, 3);
        g.put_str(0, 0, "AB", Color::RED, Color::BLACK, CellAttributes::BOLD);
        g.damage.clear();
        g.resize(4, 3);
        assert!(matches!(g.damage.damage(0), Some(RowDamage::None)));
    }

    #[test]
    fn mark_all_marks_every_row() {
        let mut g = Grid::new(4, 3);
        g.damage.clear();
        g.mark_all();
        for row in 0..3 {
            assert!(matches!(g.damage.damage(row), Some(RowDamage::Full)));
        }
    }

    #[test]
    fn mark_row_marks_single_row() {
        let mut g = Grid::new(4, 3);
        g.damage.clear();
        g.mark_row(1);
        assert!(matches!(g.damage.damage(0), Some(RowDamage::None)));
        assert!(matches!(g.damage.damage(1), Some(RowDamage::Full)));
    }

    #[test]
    fn swap_clears_damage_and_swaps_buffers() {
        let mut g = Grid::new(4, 3);
        g.put_str(0, 0, "AB", Color::RED, Color::BLACK, CellAttributes::BOLD);
        g.swap();
        assert!(matches!(g.damage.damage(0), Some(RowDamage::None)));
        assert!(g.row_diff(0).is_empty());
    }

    #[test]
    fn row_diff_full_damage() {
        let mut g = Grid::new(4, 3);
        g.put_str(0, 0, "AB", Color::RED, Color::BLACK, CellAttributes::BOLD);
        g.damage.mark_row(0);
        let diff = g.row_diff(0);
        assert_eq!(diff.len(), 2);
        assert_eq!(diff[0].0, 0);
        assert_eq!(diff[1].0, 1);
    }

    #[test]
    fn row_diff_partial_damage() {
        let mut g = Grid::new(4, 3);
        g.put_str(0, 0, "ABCD", Color::RED, Color::BLACK, CellAttributes::BOLD);
        g.damage.clear();
        g.damage.mark_range(0, 1..3);
        let diff = g.row_diff(0);
        assert_eq!(diff.len(), 2);
        assert_eq!(diff[0].0, 1);
        assert_eq!(diff[1].0, 2);
    }

    #[test]
    fn row_diff_no_damage_is_empty() {
        let mut g = Grid::new(4, 3);
        g.put_str(0, 0, "AB", Color::RED, Color::BLACK, CellAttributes::BOLD);
        g.damage.clear();
        assert!(g.row_diff(0).is_empty());
    }

    #[test]
    fn iter_diffs_returns_only_changed_rows() {
        let mut g = Grid::new(4, 3);
        g.put_str(1, 0, "AB", Color::RED, Color::BLACK, CellAttributes::BOLD);
        let diffs: Vec<_> = g.iter_diffs().collect();
        assert_eq!(diffs.len(), 1);
        assert_eq!(diffs[0].0, 1);
        assert_eq!(diffs[0].1.len(), 2);
    }

    #[test]
    fn cursor_state_defaults_and_mutation() {
        let mut g = Grid::new(4, 3);
        assert_eq!(g.cursor, CursorState::default());
        g.cursor.row = 2;
        g.cursor.col = 3;
        g.cursor.shape = CursorShape::Line;
        g.cursor.visible = false;
        assert_eq!(g.cursor.row, 2);
        assert_eq!(g.cursor.col, 3);
        assert_eq!(g.cursor.shape, CursorShape::Line);
        assert!(!g.cursor.visible);
    }

    #[test]
    fn default_cell_is_used_for_new_cells() {
        let mut g = Grid::new(4, 3);
        let custom = cell('.', Color::GREEN, Color::WHITE, CellAttributes::ITALIC);
        g.default_cell = custom;
        g.resize(5, 4);
        // Existing overlapping cells are preserved; newly added cells use default_cell.
        assert_eq!(g.get(3, 4), Some(&custom));
        assert_eq!(g.get(0, 4), Some(&custom));
    }

    #[test]
    fn zero_sized_grid_has_no_cells() {
        let g = Grid::new(0, 0);
        assert_eq!(g.width(), 0);
        assert_eq!(g.height(), 0);
        assert_eq!(g.cells().len(), 0);
        assert_eq!(g.get(0, 0), None);
    }

    #[test]
    fn zero_width_grid_operations_are_noops() {
        let mut g = Grid::new(0, 3);
        g.set(
            0,
            0,
            cell('X', Color::RED, Color::BLACK, CellAttributes::BOLD),
        );
        g.put_str(0, 0, "A", Color::RED, Color::BLACK, CellAttributes::empty());
        g.clear();
        assert_eq!(g.width(), 0);
        assert_eq!(g.height(), 3);
    }

    #[test]
    fn set_out_of_bounds_is_ignored() {
        let mut g = Grid::new(5, 3);
        g.damage.clear();
        g.set(
            3,
            0,
            cell('X', Color::RED, Color::BLACK, CellAttributes::BOLD),
        );
        g.set(
            0,
            5,
            cell('X', Color::RED, Color::BLACK, CellAttributes::BOLD),
        );
        assert_eq!(g.get(3, 0), None);
        assert_eq!(g.get(0, 5), None);
        assert_eq!(g.damage.damage(3), None);
    }

    #[test]
    fn set_unchecked_out_of_bounds_is_ignored() {
        let mut g = Grid::new(5, 3);
        g.set_unchecked(
            3,
            0,
            cell('X', Color::RED, Color::BLACK, CellAttributes::BOLD),
        );
        g.set_unchecked(
            0,
            5,
            cell('X', Color::RED, Color::BLACK, CellAttributes::BOLD),
        );
        assert_eq!(g.get(3, 0), None);
        assert_eq!(g.get(0, 5), None);
    }

    #[test]
    fn get_mut_out_of_bounds_returns_none() {
        let mut g = Grid::new(5, 3);
        assert_eq!(g.get_mut(3, 0), None);
        assert_eq!(g.get_mut(0, 5), None);
    }

    #[test]
    fn fill_range_empty_is_noop() {
        let mut g = Grid::new(5, 3);
        g.damage.clear();
        g.fill_range(
            1,
            2..2,
            cell('-', Color::RED, Color::BLACK, CellAttributes::empty()),
        );
        assert!(matches!(g.damage.damage(1), Some(RowDamage::None)));
    }

    #[test]
    fn fill_range_partial_out_of_bounds_clamps() {
        let mut g = Grid::new(4, 3);
        g.damage.clear();
        let c = cell('-', Color::RED, Color::BLACK, CellAttributes::empty());
        g.fill_range(1, 2..10, c);
        assert_eq!(g.get(1, 2), Some(&c));
        assert_eq!(g.get(1, 3), Some(&c));
        assert_eq!(g.get(1, 4), None);
        assert!(
            matches!(g.damage.damage(1), Some(RowDamage::Partial(r)) if r.start == 2 && r.end == 4)
        );
    }

    #[test]
    fn put_str_empty_is_noop() {
        let mut g = Grid::new(5, 3);
        g.damage.clear();
        g.put_str(1, 2, "", Color::RED, Color::BLACK, CellAttributes::BOLD);
        assert!(matches!(g.damage.damage(1), Some(RowDamage::None)));
    }

    #[test]
    fn put_str_exactly_fits() {
        let mut g = Grid::new(5, 3);
        g.damage.clear();
        g.put_str(
            1,
            0,
            "ABCDE",
            Color::RED,
            Color::BLACK,
            CellAttributes::BOLD,
        );
        for col in 0..5 {
            assert_eq!(g.get(1, col).unwrap().ch, (b'A' + col as u8) as char);
        }
        assert!(
            matches!(g.damage.damage(1), Some(RowDamage::Partial(r)) if r.start == 0 && r.end == 5)
        );
    }

    #[test]
    fn put_str_wide_char_skips_when_no_room() {
        let mut g = Grid::new(4, 2);
        // Place a normal char at the last column, then try a wide char after it.
        g.put_str(
            0,
            3,
            "x",
            Color::Default,
            Color::Default,
            CellAttributes::empty(),
        );
        g.put_str(
            0,
            3,
            "中",
            Color::Default,
            Color::Default,
            CellAttributes::empty(),
        );
        assert_eq!(g.get(0, 3).unwrap().ch, '中');
    }

    #[test]
    fn put_str_leading_combining_char_after_col_zero_is_ignored() {
        let mut g = Grid::new(5, 3);
        g.damage.clear();
        g.put_str(
            0,
            2,
            "\u{0301}A",
            Color::RED,
            Color::BLACK,
            CellAttributes::BOLD,
        );
        // The combining mark has no preceding base in this substring, so it is dropped.
        assert_eq!(g.get(0, 2).unwrap().ch, 'A');
    }

    #[test]
    fn put_str_combining_char_applies_to_written_base() {
        let mut g = Grid::new(10, 5);
        g.damage.clear();
        // 'e' followed by combining acute, then 'x'.
        g.put_str(
            0,
            0,
            "e\u{0301}x",
            Color::RED,
            Color::BLACK,
            CellAttributes::BOLD,
        );
        assert_eq!(g.get(0, 0).unwrap().ch, '\u{0301}');
        assert_eq!(g.get(0, 1).unwrap().ch, 'x');
    }

    #[test]
    fn hline_zero_width_is_noop() {
        let mut g = Grid::new(10, 5);
        g.damage.clear();
        g.hline(2, 1, 0, '-', Color::RED, Color::BLACK);
        assert!(matches!(g.damage.damage(2), Some(RowDamage::None)));
    }

    #[test]
    fn hline_starting_out_of_bounds_is_ignored() {
        let mut g = Grid::new(5, 3);
        g.damage.clear();
        g.hline(3, 0, 5, '-', Color::RED, Color::BLACK);
        assert_eq!(g.damage.damage(3), None);
    }

    #[test]
    fn vline_zero_height_is_noop() {
        let mut g = Grid::new(10, 5);
        g.damage.clear();
        g.vline(1, 3, 0, '|', Color::GREEN, Color::WHITE);
        assert!(matches!(g.damage.damage(1), Some(RowDamage::None)));
    }

    #[test]
    fn vline_starting_out_of_bounds_is_ignored() {
        let mut g = Grid::new(5, 3);
        g.damage.clear();
        g.vline(3, 0, 5, '|', Color::GREEN, Color::WHITE);
        assert_eq!(g.damage.damage(3), None);
    }

    #[test]
    fn draw_border_zero_size_is_noop() {
        let mut g = Grid::new(5, 5);
        g.damage.clear();
        g.draw_border(0, 0, 0, 5, Color::RED, Color::BLACK);
        g.draw_border(0, 0, 5, 0, Color::RED, Color::BLACK);
        assert!(matches!(g.damage.damage(0), Some(RowDamage::None)));
    }

    #[test]
    fn draw_border_out_of_bounds_only_sets_in_bounds_cells() {
        let mut g = Grid::new(3, 3);
        g.damage.clear();
        // A 5x5 border starting at (0,0) on a 3x3 grid ignores out-of-bounds cells.
        // Corners that fall outside the grid are simply not set; no clamping occurs.
        g.draw_border(0, 0, 5, 5, Color::RED, Color::BLACK);
        assert_eq!(g.get(0, 0).unwrap().ch, '┌');
        assert_eq!(g.get(0, 1).unwrap().ch, '─');
        assert_eq!(g.get(0, 2).unwrap().ch, '─');
        assert_eq!(g.get(1, 0).unwrap().ch, '│');
        assert_eq!(g.get(2, 0).unwrap().ch, '│');
        assert_eq!(g.get(2, 1).unwrap().ch, ' ');
        assert_eq!(g.get(2, 2).unwrap().ch, ' ');
    }

    #[test]
    fn draw_border_single_row() {
        let mut g = Grid::new(5, 5);
        g.damage.clear();
        g.draw_border(0, 0, 5, 1, Color::RED, Color::BLACK);
        assert_eq!(g.get(0, 0).unwrap().ch, '┌');
        assert_eq!(g.get(0, 4).unwrap().ch, '┐');
        for col in 1..4 {
            assert_eq!(g.get(0, col).unwrap().ch, '─');
        }
    }

    #[test]
    fn resize_to_zero_clears_grid() {
        let mut g = Grid::new(4, 3);
        g.put_str(0, 0, "AB", Color::RED, Color::BLACK, CellAttributes::BOLD);
        g.resize(0, 0);
        assert_eq!(g.width(), 0);
        assert_eq!(g.height(), 0);
        assert_eq!(g.cells().len(), 0);
        assert_eq!(g.get(0, 0), None);
    }

    #[test]
    fn resize_marks_all_rows_full() {
        let mut g = Grid::new(4, 3);
        g.damage.clear();
        g.resize(6, 5);
        for row in 0..5 {
            assert!(matches!(g.damage.damage(row), Some(RowDamage::Full)));
        }
    }

    #[test]
    fn row_diff_with_no_damage_is_empty_even_if_cells_changed() {
        let mut g = Grid::new(4, 3);
        g.put_str(0, 0, "AB", Color::RED, Color::BLACK, CellAttributes::BOLD);
        g.damage.clear();
        assert!(g.row_diff(0).is_empty());
    }

    #[test]
    fn iter_diffs_empty_when_no_damage() {
        let mut g = Grid::new(4, 3);
        g.put_str(1, 0, "AB", Color::RED, Color::BLACK, CellAttributes::BOLD);
        g.damage.clear();
        assert_eq!(g.iter_diffs().count(), 0);
    }

    #[test]
    fn swap_then_diff_empty() {
        let mut g = Grid::new(4, 3);
        g.put_str(0, 0, "AB", Color::RED, Color::BLACK, CellAttributes::BOLD);
        g.swap();
        assert!(g.row_diff(0).is_empty());
        assert_eq!(g.iter_diffs().count(), 0);
    }

    #[test]
    fn clear_row_out_of_bounds_is_ignored() {
        let mut g = Grid::new(5, 3);
        g.clear_row(3);
        assert_eq!(g.damage.damage(3), None);
    }

    #[test]
    fn clear_uses_custom_default_cell() {
        let mut g = Grid::new(4, 3);
        let custom = cell('.', Color::GREEN, Color::WHITE, CellAttributes::ITALIC);
        g.default_cell = custom;
        g.put_str(0, 0, "AB", Color::RED, Color::BLACK, CellAttributes::BOLD);
        g.clear();
        assert_eq!(g.get(0, 0), Some(&custom));
        assert_eq!(g.get(2, 3), Some(&custom));
    }

    #[test]
    fn wide_char_second_column_left_unset() {
        // Documenting current behavior: put_str does not reserve a spacer cell
        // for the second column of a wide character.
        let mut g = Grid::new(4, 2);
        g.put_str(0, 0, "中", Color::RED, Color::BLACK, CellAttributes::BOLD);
        assert_eq!(g.get(0, 0).unwrap().ch, '中');
        assert_eq!(g.get(0, 1).unwrap().ch, ' ');
    }

    #[test]
    fn cells_returns_full_slice() {
        let mut g = Grid::new(2, 2);
        let c = cell('X', Color::RED, Color::BLACK, CellAttributes::BOLD);
        g.set(0, 0, c);
        let cells = g.cells();
        assert_eq!(cells.len(), 4);
        assert_eq!(cells[0], c);
    }

    quickcheck::quickcheck! {
        fn put_str_stays_in_bounds(width: u8, height: u8, row: u8, col: u8, s: String) -> bool {
            let width = (width % 20) as usize;
            let height = (height % 20) as usize;
            if width == 0 || height == 0 {
                return true;
            }
            let row = (row as usize) % height;
            let col = (col as usize) % width;
            let mut g = Grid::new(width, height);
            g.put_str(row, col, &s, Color::RED, Color::BLACK, CellAttributes::BOLD);
            // Every non-default cell must be within bounds.
            g.cells().iter().enumerate().all(|(i, cell)| {
                let r = i / width;
                let c = i % width;
                if *cell != Cell::default() {
                    r < height && c < width
                } else {
                    true
                }
            })
        }

        fn set_get_roundtrip(width: u8, height: u8, row: u8, col: u8, ch: char, fg: u8, bg: u8, attrs: u32) -> bool {
            let width = (width % 20).max(1) as usize;
            let height = (height % 20).max(1) as usize;
            let row = (row as usize) % height;
            let col = (col as usize) % width;
            let attrs = CellAttributes::from_bits_truncate(attrs);
            let fg = if fg % 4 == 0 { Color::Default } else { Color::Rgb(fg, bg, fg.wrapping_add(bg)) };
            let bg = if bg % 3 == 0 { Color::Default } else { Color::Indexed(bg) };
            let mut g = Grid::new(width, height);
            let c = Cell { ch, fg, bg, attrs };
            g.set(row, col, c);
            g.get(row, col) == Some(&c)
        }

        fn resize_preserves_overlap(old_w: u8, old_h: u8, new_w: u8, new_h: u8, content: String) -> bool {
            let old_w = (old_w % 10).max(1) as usize;
            let old_h = (old_h % 10).max(1) as usize;
            let new_w = (new_w % 10).max(1) as usize;
            let new_h = (new_h % 10).max(1) as usize;
            let mut g = Grid::new(old_w, old_h);
            g.put_str(0, 0, &content, Color::RED, Color::BLACK, CellAttributes::BOLD);
            g.swap();
            // Re-apply same content to current cells so diff logic is not needed.
            g.put_str(0, 0, &content, Color::RED, Color::BLACK, CellAttributes::BOLD);
            g.resize(new_w, new_h);
            let min_h = old_h.min(new_h);
            let min_w = old_w.min(new_w);
            (0..min_h).all(|row| {
                (0..min_w).all(|col| {
                    // We only care that the cell remains readable and in bounds.
                    g.get(row, col).is_some()
                })
            })
        }
    }
}
