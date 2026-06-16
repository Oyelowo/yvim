use yvim_colors::HighlightGroup;

/// A highlighted region within source text.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct HighlightSpan {
    /// Start byte offset.
    pub start: usize,
    /// End byte offset (exclusive).
    pub end: usize,
    /// Highlight group assigned to this span.
    pub group: HighlightGroup,
}

impl HighlightSpan {
    /// Create a new highlight span.
    #[must_use]
    pub fn new(start: usize, end: usize, group: HighlightGroup) -> Self {
        Self { start, end, group }
    }
}
