//! Position and range types.

use serde::{Deserialize, Serialize};

/// A position in a buffer.
///
/// `col` is the **byte offset** into the line, while `col_display` is the
/// offset in display cells (accounting for multi-byte characters, tabs, etc.).
#[derive(
    Clone, Copy, Debug, Default, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize,
)]
pub struct Position {
    /// Zero-based line number.
    pub line: usize,
    /// Zero-based byte column.
    pub col: usize,
    /// Zero-based display column.
    pub col_display: usize,
}

impl Position {
    /// Create a new `Position`.
    #[must_use]
    pub const fn new(line: usize, col: usize, col_display: usize) -> Self {
        Self {
            line,
            col,
            col_display,
        }
    }

    /// Create a position from line and byte column, assuming `col_display == col`.
    #[must_use]
    pub const fn from_line_col(line: usize, col: usize) -> Self {
        Self {
            line,
            col,
            col_display: col,
        }
    }
}

/// An inclusive / exclusive range between two [`Position`]s.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct Range {
    /// Start position.
    pub start: Position,
    /// End position.
    pub end: Position,
}

impl Range {
    /// Create a new range.
    #[must_use]
    pub const fn new(start: Position, end: Position) -> Self {
        Self { start, end }
    }
}
