//! Picker state machine and navigation.

use std::collections::HashSet;

use crate::item::PickerItem;
use crate::scorer::{FzfScorer, Scorer};
use yvim_core::{CellAttributes, Color};
use yvim_renderer::Grid;

/// Picker state machine.
pub struct Picker {
    pub items: Vec<PickerItem>,
    pub filtered: Vec<(usize, f64, Vec<usize>)>,
    pub query: String,
    pub cursor: usize,
    pub selection: HashSet<usize>,
    pub multi_select: bool,
    pub preview_enabled: bool,
    pub preview_height: usize,
    pub layout: PickerLayout,
    pub sorter: Box<dyn Scorer>,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum PickerLayout {
    #[default]
    Horizontal,
    Vertical,
    Center {
        width: usize,
        height: usize,
    },
    Ivy,
}

impl Picker {
    pub fn new(items: Vec<PickerItem>) -> Self {
        let mut s = Self {
            items,
            filtered: Vec::new(),
            query: String::new(),
            cursor: 0,
            selection: HashSet::new(),
            multi_select: false,
            preview_enabled: true,
            preview_height: 10,
            layout: PickerLayout::Horizontal,
            sorter: Box::new(FzfScorer),
        };
        s.refresh();
        s
    }

    pub fn with_multi_select(mut self) -> Self {
        self.multi_select = true;
        self
    }

    pub fn with_layout(mut self, layout: PickerLayout) -> Self {
        self.layout = layout;
        self
    }

    pub fn add_item(&mut self, item: PickerItem) {
        self.items.push(item);
        self.refresh();
    }

    pub fn set_query(&mut self, query: &str) {
        self.query = query.to_string();
        self.cursor = 0;
        self.refresh();
    }

    pub fn append_query(&mut self, ch: char) {
        self.query.push(ch);
        self.cursor = 0;
        self.refresh();
    }

    pub fn backspace_query(&mut self) {
        self.query.pop();
        self.cursor = 0;
        self.refresh();
    }

    pub fn clear_query(&mut self) {
        self.query.clear();
        self.cursor = 0;
        self.refresh();
    }

    pub fn refresh(&mut self) {
        self.filtered.clear();
        if self.query.is_empty() {
            for (i, _item) in self.items.iter().enumerate() {
                self.filtered.push((i, 0.0, Vec::new()));
            }
        } else {
            for (i, item) in self.items.iter().enumerate() {
                if let Some(score) = self.sorter.score(&self.query, &item.text)
                    && let Some(indices) = self.sorter.match_indices(&self.query, &item.text)
                {
                    self.filtered.push((i, score, indices));
                }
            }
            self.filtered.sort_by(|a, b| {
                // Treat NaN scores as the worst possible score so a custom scorer
                // cannot panic the picker.
                let a_score = if a.1.is_nan() { f64::NEG_INFINITY } else { a.1 };
                let b_score = if b.1.is_nan() { f64::NEG_INFINITY } else { b.1 };
                b_score.partial_cmp(&a_score).unwrap()
            });
        }
    }

    pub fn move_down(&mut self) {
        if self.cursor + 1 < self.filtered.len() {
            self.cursor += 1;
        }
    }

    pub fn move_up(&mut self) {
        if self.cursor > 0 {
            self.cursor -= 1;
        }
    }

    pub fn move_top(&mut self) {
        self.cursor = 0;
    }

    pub fn move_bottom(&mut self) {
        self.cursor = self.filtered.len().saturating_sub(1);
    }

    pub fn toggle_selection(&mut self) {
        if let Some(&(idx, _, _)) = self.filtered.get(self.cursor) {
            if self.selection.contains(&idx) {
                self.selection.remove(&idx);
            } else {
                self.selection.insert(idx);
            }
        }
    }

    pub fn selected(&self) -> Option<&PickerItem> {
        self.filtered
            .get(self.cursor)
            .map(|(idx, _, _)| &self.items[*idx])
    }

    pub fn selected_indices(&self) -> Vec<usize> {
        if self.selection.is_empty() {
            self.filtered
                .get(self.cursor)
                .map(|(idx, _, _)| vec![*idx])
                .unwrap_or_default()
        } else {
            self.selection.iter().copied().collect()
        }
    }

    pub fn selected_items(&self) -> Vec<&PickerItem> {
        self.selected_indices()
            .iter()
            .map(|&idx| &self.items[idx])
            .collect()
    }

    /// Return the items visible in a window of `height` rows, centered on the cursor.
    ///
    /// The returned `usize` is the index of each item in the sorted filtered list.
    pub fn visible_items(&self, height: usize) -> Vec<(usize, &PickerItem, Option<&Vec<usize>>)> {
        let offset = self.cursor.saturating_sub(height / 2);
        self.filtered
            .iter()
            .enumerate()
            .skip(offset)
            .take(height)
            .map(|(filtered_idx, (idx, _, highlights))| {
                (filtered_idx, &self.items[*idx], Some(highlights))
            })
            .collect()
    }

    pub fn current_preview(&self) -> Option<&str> {
        self.selected().and_then(|item| item.preview.as_deref())
    }

    pub fn is_empty(&self) -> bool {
        self.filtered.is_empty()
    }

    pub fn len(&self) -> usize {
        self.filtered.len()
    }

    /// Render the picker into a [`Grid`] region.
    ///
    /// Draws the current query as a header and the visible items below it. The
    /// currently selected item is highlighted with a reversed background.
    /// Returns the number of rows drawn (including the query line).
    pub fn render_to_grid(
        &self,
        grid: &mut Grid,
        row: usize,
        col: usize,
        width: usize,
        height: usize,
    ) -> usize {
        if row >= grid.height() || height == 0 {
            return 0;
        }
        let header = format!("> {}", self.query);
        grid.put_str(
            row,
            col,
            &truncate(&header, width),
            Color::WHITE,
            Color::BLACK,
            CellAttributes::BOLD,
        );
        let mut drawn = 1usize;
        if height <= 1 {
            return drawn;
        }
        let visible = self.visible_items(height - 1);
        for (filtered_idx, item, _highlights) in visible {
            let line_row = row + drawn;
            if line_row >= grid.height() {
                break;
            }
            let is_selected = filtered_idx == self.cursor;
            let text = truncate(&item.display, width);
            let (fg, bg, attrs) = if is_selected {
                (Color::BLACK, Color::WHITE, CellAttributes::empty())
            } else {
                (Color::WHITE, Color::BLACK, CellAttributes::empty())
            };
            grid.put_str(line_row, col, &text, fg, bg, attrs);
            drawn += 1;
        }
        drawn
    }
}

pub(crate) fn truncate(text: &str, width: usize) -> String {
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
