use crate::iterators::{BytesIter, CharsIter, ChunksIter, LinesIter};
use crate::node::{Node, byte_at, char_to_line, nth_newline};
use crate::slice::RopeSlice;
use std::cmp::Ordering;
use std::sync::Arc;
use unicode_segmentation::UnicodeSegmentation;
use unicode_width::UnicodeWidthStr;

mod edit;

/// An immutable rope data structure.
#[derive(Debug, Clone)]
pub struct Rope {
    pub(crate) root: Arc<Node>,
    pub(crate) len: usize,
    pub(crate) line_breaks: usize,
}

impl Rope {
    /// Create an empty rope.
    pub fn new() -> Self {
        Rope {
            root: Arc::new(Node::Leaf {
                text: String::new(),
                len: 0,
                byte_len: 0,
                line_breaks: 0,
            }),
            len: 0,
            line_breaks: 0,
        }
    }

    /// Create a rope from a string slice.
    #[allow(clippy::should_implement_trait)]
    pub fn from_str(s: &str) -> Self {
        let root = crate::node::node_from_str(s);
        let len = root.len();
        let line_breaks = root.line_breaks();
        Rope {
            root,
            len,
            line_breaks,
        }
    }

    /// Character length of the rope.
    pub fn len(&self) -> usize {
        self.len
    }

    /// Returns `true` if the rope has no characters.
    pub fn is_empty(&self) -> bool {
        self.len == 0
    }

    /// Number of lines in the rope.  An empty rope counts as one line.
    pub fn line_count(&self) -> usize {
        if self.len == 0 {
            1
        } else {
            self.line_breaks + 1
        }
    }

    /// Character at `idx`, or `None` if out of bounds.
    pub fn char_at(&self, idx: usize) -> Option<char> {
        if idx >= self.len {
            return None;
        }
        let mut node = self.root.as_ref();
        let mut idx = idx;
        loop {
            match node {
                Node::Leaf { text, .. } => return text.chars().nth(idx),
                Node::Internal {
                    left,
                    right,
                    weight,
                    ..
                } => {
                    if idx < *weight {
                        node = left.as_ref();
                    } else {
                        idx -= weight;
                        node = right.as_ref();
                    }
                }
            }
        }
    }

    /// Return a borrowed slice of the rope over the given char range.
    pub fn slice(&self, range: std::ops::Range<usize>) -> RopeSlice<'_> {
        let mut start = range.start.min(self.len);
        let mut end = range.end.min(self.len);
        if start > end {
            std::mem::swap(&mut start, &mut end);
        }
        RopeSlice::new(self, start, end)
    }

    /// Return a slice containing the content of line `line_idx` (0-indexed),
    /// not including the trailing newline character.
    pub fn line(&self, line_idx: usize) -> RopeSlice<'_> {
        if line_idx >= self.line_count() {
            return RopeSlice::new(self, 0, 0);
        }
        let start = self.line_to_char(line_idx);
        let end = if line_idx + 1 < self.line_count() {
            self.line_to_char(line_idx + 1) - 1
        } else {
            self.len
        };
        RopeSlice::new(self, start, end)
    }

    /// Iterator over the lines of the rope.
    pub fn lines(&self) -> LinesIter<'_> {
        LinesIter::new(self, 0, self.len)
    }

    /// Convert a line index to the char index of the start of that line.
    pub fn line_to_char(&self, line_idx: usize) -> usize {
        if line_idx == 0 {
            return 0;
        }
        if line_idx >= self.line_count() {
            return self.len;
        }
        nth_newline(&self.root, line_idx - 1)
            .map(|n| n + 1)
            .unwrap_or(self.len)
    }

    /// Convert a char index to the line number containing it.
    pub fn char_to_line(&self, char_idx: usize) -> usize {
        if char_idx >= self.len {
            return self.line_breaks;
        }
        char_to_line(&self.root, char_idx)
    }

    /// Convert a char index to a `(line, col)` pair.
    ///
    /// Out-of-bounds indices are clamped to the end of the rope.
    pub fn char_to_line_col(&self, char_idx: usize) -> (usize, usize) {
        let char_idx = char_idx.min(self.len);
        let line = self.char_to_line(char_idx);
        let line_start = self.line_to_char(line);
        let col = char_idx.saturating_sub(line_start);
        (line, col)
    }

    /// Convert a `(line, col)` pair to a char index.
    ///
    /// Out-of-bounds columns are clamped to the end of the requested line.
    pub fn line_col_to_char(&self, line: usize, col: usize) -> usize {
        let line_start = self.line_to_char(line);
        let line_end = if line + 1 < self.line_count() {
            self.line_to_char(line + 1) - 1
        } else {
            self.len
        };
        let col = col.min(line_end.saturating_sub(line_start));
        line_start + col
    }

    /// Number of grapheme clusters in the rope.
    pub fn grapheme_count(&self) -> usize {
        self.to_string().graphemes(true).count()
    }

    /// Return the display width of the rope (respecting fullwidth characters).
    pub fn display_width(&self) -> usize {
        self.chunks().map(UnicodeWidthStr::width).sum()
    }

    /// Return the display width of a given line.
    pub fn line_display_width(&self, line_idx: usize) -> usize {
        self.line(line_idx).display_width()
    }

    /// Byte at byte position `idx`, or `None` if out of bounds.
    pub fn byte_at(&self, idx: usize) -> Option<u8> {
        if idx >= self.root.byte_len() {
            return None;
        }
        byte_at(&self.root, idx)
    }

    /// Iterator over the bytes of the rope.
    pub fn bytes(&self) -> BytesIter<'_> {
        BytesIter::new(ChunksIter::new(self, 0, self.len))
    }

    /// Iterator over the characters of the rope.
    pub fn chars(&self) -> CharsIter<'_> {
        CharsIter::new(ChunksIter::new(self, 0, self.len))
    }

    /// Iterator over contiguous string slices (leaves) of the rope.
    pub fn chunks(&self) -> ChunksIter<'_> {
        ChunksIter::new(self, 0, self.len)
    }

    /// Lexicographic comparison with another rope.
    #[allow(clippy::should_implement_trait)]
    pub fn cmp(&self, other: &Rope) -> Ordering {
        let mut a = self.chars();
        let mut b = other.chars();
        loop {
            match (a.next(), b.next()) {
                (None, None) => return Ordering::Equal,
                (None, Some(_)) => return Ordering::Less,
                (Some(_), None) => return Ordering::Greater,
                (Some(ca), Some(cb)) => {
                    if ca != cb {
                        return ca.cmp(&cb);
                    }
                }
            }
        }
    }
}

impl Default for Rope {
    fn default() -> Self {
        Self::new()
    }
}

impl std::fmt::Display for Rope {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        for chunk in self.chunks() {
            f.write_str(chunk)?;
        }
        Ok(())
    }
}

impl PartialEq for Rope {
    fn eq(&self, other: &Rope) -> bool {
        if self.len != other.len {
            return false;
        }
        self.chars().zip(other.chars()).all(|(a, b)| a == b)
    }
}

impl Eq for Rope {}

impl PartialOrd for Rope {
    fn partial_cmp(&self, other: &Rope) -> Option<Ordering> {
        Some(std::cmp::Ord::cmp(self, other))
    }
}

impl Ord for Rope {
    fn cmp(&self, other: &Rope) -> Ordering {
        self.cmp(other)
    }
}
