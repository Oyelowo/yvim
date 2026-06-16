//! Layout tree definitions.

use crate::window::WindowId;

/// Layout tree node.
#[derive(Clone)]
pub enum LayoutNode {
    Leaf(WindowId),
    Split {
        direction: SplitDirection,
        ratio: f64,
        left: Box<LayoutNode>,
        right: Box<LayoutNode>,
    },
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SplitDirection {
    Horizontal, // Side by side
    Vertical,   // Stacked
}
