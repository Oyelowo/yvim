//! A single terminal grid cell.

use serde::{Deserialize, Serialize};

use crate::style::{CellAttributes, Color};

/// A single cell on the terminal grid.
///
/// # Warning: public fields
///
/// Fields are public so that rendering code can construct cells with struct
/// literals for performance. Callers are responsible for keeping the
/// attributes in a valid state.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct Cell {
    /// The character to display.
    pub ch: char,
    /// Foreground color.
    pub fg: Color,
    /// Background color.
    pub bg: Color,
    /// Visual attributes.
    pub attrs: CellAttributes,
}

impl Default for Cell {
    fn default() -> Self {
        Self {
            ch: ' ',
            fg: Color::Default,
            bg: Color::Default,
            attrs: CellAttributes::empty(),
        }
    }
}

impl Cell {
    /// Create a new cell with the given character, colors, and attributes.
    pub fn new(ch: char, fg: Color, bg: Color, attrs: CellAttributes) -> Self {
        Self { ch, fg, bg, attrs }
    }

    /// Return a copy of the cell with the given foreground color.
    pub fn with_fg(mut self, fg: Color) -> Self {
        self.fg = fg;
        self
    }

    /// Return a copy of the cell with the given background color.
    pub fn with_bg(mut self, bg: Color) -> Self {
        self.bg = bg;
        self
    }

    /// Return a copy of the cell with the given attributes.
    pub fn with_attrs(mut self, attrs: CellAttributes) -> Self {
        self.attrs = attrs;
        self
    }

    /// Return a copy of the cell with additional attributes set.
    pub fn with_added_attrs(mut self, attrs: CellAttributes) -> Self {
        self.attrs |= attrs;
        self
    }

    /// Return a copy of the cell with the given attributes cleared.
    pub fn without_attrs(mut self, attrs: CellAttributes) -> Self {
        self.attrs &= !attrs;
        self
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn default_cell_is_blank() {
        let cell = Cell::default();
        assert_eq!(cell.ch, ' ');
        assert_eq!(cell.fg, Color::Default);
        assert_eq!(cell.bg, Color::Default);
        assert!(cell.attrs.is_empty());
    }

    #[test]
    fn cell_builder_style() {
        let cell = Cell::new('x', Color::RED, Color::BLACK, CellAttributes::BOLD)
            .with_bg(Color::WHITE)
            .with_added_attrs(CellAttributes::ITALIC)
            .without_attrs(CellAttributes::BOLD);
        assert_eq!(cell.ch, 'x');
        assert_eq!(cell.fg, Color::RED);
        assert_eq!(cell.bg, Color::WHITE);
        assert_eq!(cell.attrs, CellAttributes::ITALIC);
    }

    #[test]
    fn cell_equality() {
        let a = Cell::new('a', Color::Default, Color::Default, CellAttributes::empty());
        let b = Cell::new('a', Color::Default, Color::Default, CellAttributes::empty());
        let c = Cell::new('b', Color::Default, Color::Default, CellAttributes::empty());
        assert_eq!(a, b);
        assert_ne!(a, c);
    }
}
