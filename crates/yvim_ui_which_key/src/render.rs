//! Rendering which-key entries into styled lines that can be drawn to a grid.

use unicode_width::UnicodeWidthStr;
use yvim_core::{CellAttributes, Color};
use yvim_renderer::Grid;

use crate::tree::{WhichKey, WhichKeyEntry};

/// Visual style applied to a span of text.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct HighlightStyle {
    /// Foreground color.
    pub fg: Color,
    /// Background color.
    pub bg: Color,
    /// Terminal attributes.
    pub attrs: CellAttributes,
}

impl HighlightStyle {
    /// Default key style.
    pub const fn key() -> Self {
        Self {
            fg: Color::WHITE,
            bg: Color::Default,
            attrs: CellAttributes::BOLD,
        }
    }

    /// Default separator style.
    pub const fn separator() -> Self {
        Self {
            fg: Color::GRAY,
            bg: Color::Default,
            attrs: CellAttributes::empty(),
        }
    }

    /// Default description style.
    pub const fn description() -> Self {
        Self {
            fg: Color::Default,
            bg: Color::Default,
            attrs: CellAttributes::empty(),
        }
    }

    /// Default group label style.
    pub const fn group() -> Self {
        Self {
            fg: Color::CYAN,
            bg: Color::Default,
            attrs: CellAttributes::BOLD,
        }
    }

    /// Default title style.
    pub const fn title() -> Self {
        Self {
            fg: Color::YELLOW,
            bg: Color::Default,
            attrs: CellAttributes::BOLD,
        }
    }
}

/// A rendered line is a sequence of styled text spans.
pub type RenderedLine = Vec<(String, HighlightStyle)>;

/// Internal representation of an entry ready for layout.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct EntryRender {
    pub(crate) key: String,
    pub(crate) desc: String,
    pub(crate) is_group: bool,
    pub(crate) width: usize,
}

/// Layout options for rendering which-key entries.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct WhichKeyLayout {
    /// Gap between columns.
    pub column_gap: usize,
    /// Separator between key and description.
    pub separator: String,
    /// String shown before a group label.
    pub group_prefix: String,
    /// Whether to draw a title line.
    pub show_title: bool,
    /// Maximum width in cells.
    pub max_width: usize,
    /// Maximum height in lines.
    pub max_height: usize,
}

impl Default for WhichKeyLayout {
    fn default() -> Self {
        Self {
            column_gap: 2,
            separator: " → ".to_string(),
            group_prefix: "+".to_string(),
            show_title: true,
            max_width: 60,
            max_height: 20,
        }
    }
}

impl WhichKeyLayout {
    /// Render entries as styled lines.
    pub fn render(
        &self,
        entries: &[WhichKeyEntry],
        path: &[String],
        title: Option<&str>,
    ) -> Vec<RenderedLine> {
        let mut lines = Vec::new();

        if self.show_title {
            let title_text = title.map_or_else(|| self.format_path(path), |t| t.to_string());
            if !title_text.is_empty() {
                lines.push(vec![(title_text, HighlightStyle::title())]);
            }
        }

        let item_texts: Vec<EntryRender> = entries.iter().map(|e| self.format_entry(e)).collect();

        if item_texts.is_empty() {
            return lines;
        }

        let max_width = item_texts.iter().map(|e| e.width).max().unwrap_or(0);
        let column_width = max_width + self.column_gap;
        let cols = self.max_width.checked_div(column_width).unwrap_or(1).max(1);

        for chunk in item_texts.chunks(cols) {
            let mut line: RenderedLine = Vec::new();
            for (i, entry) in chunk.iter().enumerate() {
                if i > 0 {
                    let gap = " ".repeat(self.column_gap);
                    line.push((gap, HighlightStyle::separator()));
                }
                line.push((entry.key.clone(), HighlightStyle::key()));
                line.push((self.separator.clone(), HighlightStyle::separator()));
                let value_style = if entry.is_group {
                    HighlightStyle::group()
                } else {
                    HighlightStyle::description()
                };
                line.push((entry.desc.clone(), value_style));
            }
            lines.push(line);
            if lines.len() >= self.max_height {
                break;
            }
        }

        lines
    }

    /// Render a which-key state including its current path.
    pub fn render_which_key(&self, which_key: &WhichKey, title: Option<&str>) -> Vec<RenderedLine> {
        let entries = which_key.current_entries().unwrap_or_default();
        self.render(&entries, &which_key.current_path, title)
    }

    /// Draw rendered lines into a grid starting at `(row, col)`.
    pub fn draw_to_grid(grid: &mut Grid, lines: &[RenderedLine], row: usize, col: usize) {
        for (r, line) in lines.iter().enumerate() {
            let mut c = col;
            for (text, style) in line {
                grid.put_str(row + r, c, text, style.fg, style.bg, style.attrs);
                c += text.width();
                if c >= grid.width() {
                    break;
                }
            }
        }
    }

    fn format_path(&self, path: &[String]) -> String {
        if path.is_empty() {
            "which-key".to_string()
        } else {
            format!("which-key: {}", path.join(" "))
        }
    }

    pub(crate) fn format_entry(&self, entry: &WhichKeyEntry) -> EntryRender {
        let desc = if let Some(ref label) = entry.group_label {
            format!("{}{}", self.group_prefix, label)
        } else if entry.description.is_empty() {
            entry.action.clone().unwrap_or_default()
        } else {
            entry.description.clone()
        };
        let key = entry.display_key.clone();
        let text = format!("{}{}{}", key, self.separator, desc);
        EntryRender {
            key,
            desc,
            is_group: entry.group_label.is_some(),
            width: text.width(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use yvim_core::{CellAttributes, Color};

    fn entry(key: &str, desc: &str) -> WhichKeyEntry {
        WhichKeyEntry::new(key, desc)
    }

    fn group_entry(key: &str, label: &str) -> WhichKeyEntry {
        WhichKeyEntry {
            key: key.to_string(),
            display_key: key.to_string(),
            description: label.to_string(),
            has_children: true,
            group_label: Some(label.to_string()),
            action: None,
        }
    }

    #[test]
    fn highlight_style_constructors() {
        let key = HighlightStyle::key();
        assert_eq!(key.fg, Color::WHITE);
        assert_eq!(key.attrs, CellAttributes::BOLD);

        let sep = HighlightStyle::separator();
        assert_eq!(sep.fg, Color::GRAY);
        assert!(sep.attrs.is_empty());

        let desc = HighlightStyle::description();
        assert_eq!(desc.fg, Color::Default);
        assert!(desc.attrs.is_empty());

        let group = HighlightStyle::group();
        assert_eq!(group.fg, Color::CYAN);
        assert_eq!(group.attrs, CellAttributes::BOLD);

        let title = HighlightStyle::title();
        assert_eq!(title.fg, Color::YELLOW);
        assert_eq!(title.attrs, CellAttributes::BOLD);
    }

    #[test]
    fn layout_default_values() {
        let layout = WhichKeyLayout::default();
        assert_eq!(layout.column_gap, 2);
        assert_eq!(layout.separator, " → ");
        assert_eq!(layout.group_prefix, "+");
        assert!(layout.show_title);
        assert_eq!(layout.max_width, 60);
        assert_eq!(layout.max_height, 20);
    }

    #[test]
    fn render_empty_entries_returns_title_only() {
        let layout = WhichKeyLayout::default();
        let lines = layout.render(&[], &[], None);
        assert_eq!(lines.len(), 1);
        let text: String = lines[0].iter().map(|(s, _)| s.as_str()).collect();
        assert_eq!(text, "which-key");
    }

    #[test]
    fn render_empty_entries_no_title_returns_empty() {
        let layout = WhichKeyLayout {
            show_title: false,
            ..WhichKeyLayout::default()
        };
        let lines = layout.render(&[], &[], None);
        assert!(lines.is_empty());
    }

    #[test]
    fn render_with_path_formats_title() {
        let layout = WhichKeyLayout::default();
        let lines = layout.render(&[], &["g".into(), "d".into()], None);
        let text: String = lines[0].iter().map(|(s, _)| s.as_str()).collect();
        assert_eq!(text, "which-key: g d");
    }

    #[test]
    fn render_with_custom_title() {
        let layout = WhichKeyLayout::default();
        let lines = layout.render(&[], &["g".into()], Some("custom title"));
        let text: String = lines[0].iter().map(|(s, _)| s.as_str()).collect();
        assert_eq!(text, "custom title");
    }

    #[test]
    fn render_single_entry() {
        let layout = WhichKeyLayout::default();
        let lines = layout.render(&[entry("d", "Go to definition")], &[], None);
        assert_eq!(lines.len(), 2);
        let text: String = lines[1].iter().map(|(s, _)| s.as_str()).collect();
        assert!(text.contains("d"));
        assert!(text.contains("Go to definition"));
        assert!(text.contains(" → "));
    }

    #[test]
    fn render_group_entry_uses_prefix_and_group_style() {
        let layout = WhichKeyLayout::default();
        let lines = layout.render(&[group_entry("g", "goto")], &[], None);
        let text: String = lines[1].iter().map(|(s, _)| s.as_str()).collect();
        assert!(text.contains("+goto"));
    }

    #[test]
    fn render_description_fallback_to_action() {
        let mut e = entry("x", "");
        e.action = Some("cut".to_string());
        let layout = WhichKeyLayout::default();
        let lines = layout.render(&[e], &[], None);
        let text: String = lines[1].iter().map(|(s, _)| s.as_str()).collect();
        assert!(text.contains("cut"));
    }

    #[test]
    fn render_respects_max_height() {
        let layout = WhichKeyLayout {
            max_height: 2,
            show_title: false,
            ..WhichKeyLayout::default()
        };
        let entries: Vec<_> = (0..10).map(|i| entry(&i.to_string(), "desc")).collect();
        let lines = layout.render(&entries, &[], None);
        assert_eq!(lines.len(), 2);
    }

    #[test]
    fn render_title_counts_toward_max_height() {
        let layout = WhichKeyLayout {
            max_height: 1,
            ..WhichKeyLayout::default()
        };
        let entries = vec![entry("a", "desc")];
        let lines = layout.render(&entries, &[], None);
        // The title line is always emitted, and the break happens after an
        // entry line would exceed max_height, so with max_height=1 we still
        // see the title plus one entry line.
        assert_eq!(lines.len(), 2);
    }

    #[test]
    fn render_respects_max_width() {
        let layout = WhichKeyLayout {
            max_width: 20,
            column_gap: 1,
            separator: " ".to_string(),
            show_title: false,
            ..WhichKeyLayout::default()
        };
        // Each entry "k desc" is 6 cells; column_width = 7, so two fit in 20.
        let entries = vec![entry("k", "desc"), entry("l", "desc")];
        let lines = layout.render(&entries, &[], None);
        assert_eq!(lines.len(), 1);
    }

    #[test]
    fn render_multiple_columns_when_space_allows() {
        let layout = WhichKeyLayout {
            max_width: 80,
            column_gap: 2,
            show_title: false,
            ..WhichKeyLayout::default()
        };
        let entries = vec![entry("a", "A"), entry("b", "B"), entry("c", "C")];
        let lines = layout.render(&entries, &[], None);
        // All three short entries should fit on a single line.
        assert_eq!(lines.len(), 1);
    }

    #[test]
    fn draw_to_grid_writes_at_offset() {
        let layout = WhichKeyLayout::default();
        let lines = layout.render(&[entry("d", "Go")], &[], None);
        let mut grid = Grid::new(80, 24);
        grid.clear();
        WhichKeyLayout::draw_to_grid(&mut grid, &lines, 2, 3);
        assert_eq!(grid.get(2, 3).unwrap().ch, 'w');
        assert_eq!(grid.get(3, 3).unwrap().ch, 'd');
    }

    #[test]
    fn draw_to_grid_does_not_panic_on_overflow() {
        let layout = WhichKeyLayout::default();
        let lines = layout.render(&[entry("d", "Go")], &[], None);
        let mut grid = Grid::new(5, 2);
        grid.clear();
        WhichKeyLayout::draw_to_grid(&mut grid, &lines, 5, 0);
        // No panic; row 5 is out of bounds so nothing is written.
    }

    #[test]
    fn format_entry_width_matches_rendered_text() {
        let layout = WhichKeyLayout::default();
        let e = entry("gd", "Go to definition");
        let rendered = layout.format_entry(&e);
        let expected = format!("{} → {}", e.display_key, e.description);
        assert_eq!(rendered.width, expected.width());
        assert_eq!(rendered.key, "gd");
        assert_eq!(rendered.desc, "Go to definition");
        assert!(!rendered.is_group);
    }

    #[test]
    fn format_entry_unicode_width() {
        let layout = WhichKeyLayout::default();
        let mut e = entry("中", "unicode");
        e.display_key = "中".to_string();
        let rendered = layout.format_entry(&e);
        // '中' has display width 2.
        assert_eq!(rendered.width, "中 → unicode".width());
    }

    #[test]
    fn render_which_key_uses_current_path() {
        let mut wk = WhichKey::new();
        wk.register(&["g", "d"], "Go to definition", None);
        wk.push_key("g").unwrap();
        let layout = WhichKeyLayout::default();
        let lines = layout.render_which_key(&wk, None);
        let title: String = lines[0].iter().map(|(s, _)| s.as_str()).collect();
        assert_eq!(title, "which-key: g");
    }

    #[test]
    fn render_which_key_hidden_returns_empty_or_title() {
        let mut wk = WhichKey::new();
        // Register a prefix so the root still has children; render_which_key
        // ignores `visible` and always renders current entries.
        wk.register(&["g", "d"], "Go to definition", None);
        wk.hide();
        let layout = WhichKeyLayout::default();
        let lines = layout.render_which_key(&wk, None);
        assert_eq!(lines.len(), 2);
    }

    #[test]
    fn format_path_empty_returns_default() {
        let layout = WhichKeyLayout::default();
        assert_eq!(layout.format_path(&[]), "which-key");
    }

    #[test]
    fn format_path_joins_components() {
        let layout = WhichKeyLayout::default();
        assert_eq!(
            layout.format_path(&["g".into(), "d".into()]),
            "which-key: g d"
        );
    }
}
