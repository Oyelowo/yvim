//! Read-only buffer inspection and iteration.

use crate::buffer::Buffer;

impl Buffer {
    pub fn len(&self) -> usize {
        self.rope.len()
    }

    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.rope.is_empty()
    }

    pub fn line_count(&self) -> usize {
        self.rope.line_count()
    }

    pub fn line(&self, line_idx: usize) -> String {
        self.rope.line(line_idx).to_string()
    }

    pub fn line_to_char(&self, line_idx: usize) -> usize {
        self.rope.line_to_char(line_idx)
    }

    pub fn char_to_line_col(&self, char_idx: usize) -> (usize, usize) {
        self.rope.char_to_line_col(char_idx)
    }

    pub fn line_col_to_char(&self, line: usize, col: usize) -> usize {
        self.rope.line_col_to_char(line, col)
    }

    pub fn char_at(&self, idx: usize) -> Option<char> {
        self.rope.char_at(idx)
    }

    pub fn byte_at(&self, idx: usize) -> Option<u8> {
        self.rope.byte_at(idx)
    }

    pub fn chars(&self) -> yvim_rope::CharsIter<'_> {
        self.rope.chars()
    }

    pub fn bytes(&self) -> yvim_rope::BytesIter<'_> {
        self.rope.bytes()
    }

    pub fn lines(&self) -> yvim_rope::LinesIter<'_> {
        self.rope.lines()
    }

    pub fn chunks(&self) -> yvim_rope::ChunksIter<'_> {
        self.rope.chunks()
    }

    pub fn slice(&self, start: usize, end: usize) -> yvim_rope::RopeSlice<'_> {
        self.rope.slice(start..end)
    }

    pub fn display_width(&self) -> usize {
        self.rope.display_width()
    }

    pub fn line_display_width(&self, line_idx: usize) -> usize {
        self.rope.line_display_width(line_idx)
    }

    pub fn grapheme_count(&self) -> usize {
        self.rope.grapheme_count()
    }

    /// Returns the full buffer text.
    #[must_use]
    pub fn to_text(&self) -> String {
        self.rope.to_string()
    }

    /// Find the first occurrence of `pat` in the buffer, returning the char index.
    pub fn find(&self, pat: &str) -> Option<usize> {
        self.rope.find(pat)
    }

    /// Find the last occurrence of `pat` in the buffer, returning the char index.
    pub fn rfind(&self, pat: &str) -> Option<usize> {
        self.rope.rfind(pat)
    }
}
