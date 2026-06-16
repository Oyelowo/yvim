//! Core types for yvim_vim_motions.

use unicode_segmentation::UnicodeSegmentation;

/// Count grapheme clusters in a string (visually correct for cursor positioning).
pub fn grapheme_count(text: &str) -> usize {
    text.graphemes(true).count()
}

/// Get the byte offset of the nth grapheme cluster in a string.
/// Returns `text.len()` if `n` is beyond the end.
pub fn grapheme_col_to_byte(text: &str, col: usize) -> usize {
    text.grapheme_indices(true)
        .nth(col)
        .map(|(i, _)| i)
        .unwrap_or(text.len())
}

/// Get the grapheme cluster at column `col` as a string slice.
pub fn grapheme_at(text: &str, col: usize) -> Option<&str> {
    text.grapheme_indices(true).nth(col).map(|(_, g)| g)
}

/// Convert a byte offset to a grapheme column index.
///
/// If `byte_offset` is not on a UTF-8 character boundary, it is rounded down
/// to the start of the current character before counting.
pub fn byte_to_grapheme_col(text: &str, byte_offset: usize) -> usize {
    let byte_offset = byte_offset.min(text.len());
    let start = if text.is_char_boundary(byte_offset) {
        byte_offset
    } else {
        // Find the previous character boundary.
        (0..byte_offset)
            .rev()
            .find(|&i| text.is_char_boundary(i))
            .unwrap_or(0)
    };
    text[..start].graphemes(true).count()
}

/// Motion kind returned by motion functions.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct MotionRange {
    pub start_line: usize,
    pub start_col: usize,
    pub end_line: usize,
    pub end_col: usize,
    pub inclusive: bool,
    pub linewise: bool,
}

/// Word boundary classification.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CharClass {
    Whitespace,
    Word,
    Keyword,
    Punctuation,
}

pub(crate) fn classify_char(c: char) -> CharClass {
    if c.is_whitespace() {
        CharClass::Whitespace
    } else if c == '_' || c.is_alphanumeric() {
        CharClass::Word
    } else {
        CharClass::Punctuation
    }
}

/// Get line as string from text lines.
pub type GetLine<'a> = Box<dyn Fn(usize) -> Option<&'a str> + 'a>;

/// Context for motion computation.
pub struct MotionContext<'a> {
    pub lines: &'a [String],
    pub current_line: usize,
    pub current_col: usize,
    pub count: usize,
    pub line_count: usize,
    pub screen_height: Option<usize>,
    pub top_line: Option<usize>,
}

impl<'a> MotionContext<'a> {
    pub fn line_text(&self, line: usize) -> &str {
        self.lines.get(line).map(|s| s.as_str()).unwrap_or("")
    }

    pub fn current_text(&self) -> &str {
        self.line_text(self.current_line)
    }
}
