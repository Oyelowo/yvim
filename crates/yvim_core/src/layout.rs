//! UI geometry and layout types.

use serde::{Deserialize, Serialize};

/// A rectangle in grid coordinates.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct Rect {
    /// X coordinate (column).
    pub x: u16,
    /// Y coordinate (row).
    pub y: u16,
    /// Width in columns.
    pub width: u16,
    /// Height in rows.
    pub height: u16,
}

impl Rect {
    /// Create a new rectangle.
    #[must_use]
    pub const fn new(x: u16, y: u16, width: u16, height: u16) -> Self {
        Self {
            x,
            y,
            width,
            height,
        }
    }

    /// Right edge (exclusive).
    #[must_use]
    pub const fn right(&self) -> u16 {
        self.x + self.width
    }

    /// Bottom edge (exclusive).
    #[must_use]
    pub const fn bottom(&self) -> u16 {
        self.y + self.height
    }

    /// Check if the rectangle contains a point.
    #[must_use]
    pub const fn contains(&self, col: u16, row: u16) -> bool {
        col >= self.x && col < self.right() && row >= self.y && row < self.bottom()
    }
}

/// Anchor corner for floating windows.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum Anchor {
    /// North-West (top-left).
    NW,
    /// North-East (top-right).
    NE,
    /// South-West (bottom-left).
    SW,
    /// South-East (bottom-right).
    SE,
}

/// Border style for floating windows.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum BorderStyle {
    /// No border.
    None,
    /// Single-line border (`─│┌┐└┘`).
    Single,
    /// Double-line border (`═║╔╗╚╝`).
    Double,
    /// Rounded corners (`─│╭╮╰╯`).
    Rounded,
    /// Solid block border.
    Solid,
    /// Shadow effect instead of a border.
    Shadow,
}

/// Characters for drawing a custom border.
#[derive(Clone, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct BorderChars {
    /// Top edge.
    pub top: char,
    /// Bottom edge.
    pub bottom: char,
    /// Left edge.
    pub left: char,
    /// Right edge.
    pub right: char,
    /// Top-left corner.
    pub top_left: char,
    /// Top-right corner.
    pub top_right: char,
    /// Bottom-left corner.
    pub bottom_left: char,
    /// Bottom-right corner.
    pub bottom_right: char,
}

impl BorderChars {
    /// Single-line border characters.
    #[must_use]
    pub const fn single() -> Self {
        Self {
            top: '─',
            bottom: '─',
            left: '│',
            right: '│',
            top_left: '┌',
            top_right: '┐',
            bottom_left: '└',
            bottom_right: '┘',
        }
    }

    /// Double-line border characters.
    #[must_use]
    pub const fn double() -> Self {
        Self {
            top: '═',
            bottom: '═',
            left: '║',
            right: '║',
            top_left: '╔',
            top_right: '╗',
            bottom_left: '╚',
            bottom_right: '╝',
        }
    }

    /// Rounded border characters.
    #[must_use]
    pub const fn rounded() -> Self {
        Self {
            top: '─',
            bottom: '─',
            left: '│',
            right: '│',
            top_left: '╭',
            top_right: '╮',
            bottom_left: '╰',
            bottom_right: '╯',
        }
    }

    /// Solid block border characters.
    #[must_use]
    pub const fn solid() -> Self {
        Self {
            top: '█',
            bottom: '█',
            left: '█',
            right: '█',
            top_left: '█',
            top_right: '█',
            bottom_left: '█',
            bottom_right: '█',
        }
    }
}

/// Direction for scrolling.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum ScrollDirection {
    /// Scroll up / towards the top.
    Up,
    /// Scroll down / towards the bottom.
    Down,
}

/// Direction for window splitting.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum SplitDirection {
    /// Horizontal split (window appears below).
    Horizontal,
    /// Vertical split (window appears to the right).
    Vertical,
}

/// What a floating window is positioned relative to.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum WindowRelative {
    /// Relative to the editor grid.
    Editor,
    /// Relative to another window.
    Win,
    /// Relative to the cursor position.
    Cursor,
    /// Relative to the mouse pointer.
    Mouse,
}
