use crate::iterators::{BytesIter, CharsIter, ChunksIter, LinesIter};
use crate::rope::Rope;
use std::ops::Range;
use unicode_width::UnicodeWidthStr;

/// A borrowed view into a contiguous region of a `Rope`.
#[derive(Debug, Clone, Copy)]
pub struct RopeSlice<'a> {
    pub(crate) rope: &'a Rope,
    pub(crate) start: usize,
    pub(crate) end: usize,
}

impl<'a> RopeSlice<'a> {
    pub(crate) fn new(rope: &'a Rope, start: usize, end: usize) -> Self {
        RopeSlice { rope, start, end }
    }

    /// Character length of the slice.
    pub fn len(&self) -> usize {
        self.end - self.start
    }

    /// Returns `true` if the slice is empty.
    pub fn is_empty(&self) -> bool {
        self.start == self.end
    }

    /// Character at `idx` relative to the slice, or `None`.
    pub fn char_at(&self, idx: usize) -> Option<char> {
        self.rope.char_at(self.start + idx)
    }

    /// Convert the slice to a `String`.
    #[allow(clippy::inherent_to_string)]
    pub fn to_string(&self) -> String {
        self.chars().collect()
    }

    /// Iterator over the characters of the slice.
    pub fn chars(&self) -> CharsIter<'a> {
        CharsIter::new(ChunksIter::new(self.rope, self.start, self.end))
    }

    /// Iterator over the bytes of the slice.
    pub fn bytes(&self) -> BytesIter<'a> {
        BytesIter::new(ChunksIter::new(self.rope, self.start, self.end))
    }

    /// Iterator over the lines that intersect this slice.
    pub fn lines(&self) -> LinesIter<'a> {
        LinesIter::new(self.rope, self.start, self.end)
    }

    /// Iterator over contiguous string slices covering this range.
    pub fn chunks(&self) -> ChunksIter<'a> {
        ChunksIter::new(self.rope, self.start, self.end)
    }

    /// Return a sub-slice.
    pub fn slice(&self, range: Range<usize>) -> RopeSlice<'a> {
        let mut start = (self.start + range.start).min(self.end);
        let mut end = (self.start + range.end).min(self.end);
        if start > end {
            std::mem::swap(&mut start, &mut end);
        }
        RopeSlice::new(self.rope, start, end)
    }

    /// Display width of this slice (respecting fullwidth characters).
    pub fn display_width(&self) -> usize {
        self.chunks().map(UnicodeWidthStr::width).sum()
    }
}

impl<'a> PartialEq for RopeSlice<'a> {
    fn eq(&self, other: &RopeSlice<'a>) -> bool {
        if self.len() != other.len() {
            return false;
        }
        self.chars().zip(other.chars()).all(|(a, b)| a == b)
    }
}

impl<'a> Eq for RopeSlice<'a> {}

impl<'a> PartialEq<Rope> for RopeSlice<'a> {
    fn eq(&self, other: &Rope) -> bool {
        if self.len() != other.len() {
            return false;
        }
        self.chars().zip(other.chars()).all(|(a, b)| a == b)
    }
}

impl<'a> PartialEq<RopeSlice<'a>> for Rope {
    fn eq(&self, other: &RopeSlice<'a>) -> bool {
        other == self
    }
}

impl<'a> PartialEq<str> for RopeSlice<'a> {
    fn eq(&self, other: &str) -> bool {
        if self.len() != other.chars().count() {
            return false;
        }
        self.chars().zip(other.chars()).all(|(a, b)| a == b)
    }
}

impl<'a> PartialEq<RopeSlice<'a>> for str {
    fn eq(&self, other: &RopeSlice<'a>) -> bool {
        other == self
    }
}

impl<'a> PartialEq<&str> for RopeSlice<'a> {
    fn eq(&self, other: &&str) -> bool {
        self == *other
    }
}

impl<'a> PartialEq<RopeSlice<'a>> for &str {
    fn eq(&self, other: &RopeSlice<'a>) -> bool {
        other == *self
    }
}
