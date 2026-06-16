use crate::node::{Node, char_idx_to_byte_idx};
use crate::rope::Rope;
use crate::slice::RopeSlice;

/// Iterator over contiguous string slices of a rope.
pub struct ChunksIter<'a> {
    #[allow(dead_code)]
    rope: &'a Rope,
    start: usize,
    end: usize,
    stack: Vec<(&'a Node, usize)>,
}

impl<'a> ChunksIter<'a> {
    pub(crate) fn new(rope: &'a Rope, start: usize, end: usize) -> Self {
        let mut stack = Vec::new();
        if start < end {
            stack.push((rope.root.as_ref(), 0));
        }
        ChunksIter {
            rope,
            start,
            end,
            stack,
        }
    }
}

impl<'a> Iterator for ChunksIter<'a> {
    type Item = &'a str;

    fn next(&mut self) -> Option<&'a str> {
        while let Some((node, offset)) = self.stack.pop() {
            match node {
                Node::Leaf { text, .. } => {
                    let node_start = offset;
                    let node_end = offset + text.chars().count();
                    if node_end <= self.start || node_start >= self.end {
                        continue;
                    }
                    if self.start <= node_start && self.end >= node_end {
                        return Some(text.as_str());
                    }
                    let rel_start = self.start.saturating_sub(node_start);
                    let rel_end = (self.end - node_start).min(node_end - node_start);
                    let byte_start = char_idx_to_byte_idx(text, rel_start);
                    let byte_end = char_idx_to_byte_idx(text, rel_end);
                    return Some(&text[byte_start..byte_end]);
                }
                Node::Internal {
                    left,
                    right,
                    weight,
                    ..
                } => {
                    self.stack.push((right.as_ref(), offset + *weight));
                    self.stack.push((left.as_ref(), offset));
                }
            }
        }
        None
    }
}

/// Iterator over the characters of a rope.
pub struct CharsIter<'a> {
    chunks: ChunksIter<'a>,
    current: std::str::Chars<'a>,
}

impl<'a> CharsIter<'a> {
    pub(crate) fn new(chunks: ChunksIter<'a>) -> Self {
        CharsIter {
            chunks,
            current: "".chars(),
        }
    }
}

impl<'a> Iterator for CharsIter<'a> {
    type Item = char;

    fn next(&mut self) -> Option<char> {
        loop {
            if let Some(ch) = self.current.next() {
                return Some(ch);
            }
            let chunk = self.chunks.next()?;
            self.current = chunk.chars();
        }
    }
}

/// Iterator over the bytes of a rope.
pub struct BytesIter<'a> {
    chunks: ChunksIter<'a>,
    current: std::str::Bytes<'a>,
}

impl<'a> BytesIter<'a> {
    pub(crate) fn new(chunks: ChunksIter<'a>) -> Self {
        BytesIter {
            chunks,
            current: "".bytes(),
        }
    }
}

impl<'a> Iterator for BytesIter<'a> {
    type Item = u8;

    fn next(&mut self) -> Option<u8> {
        loop {
            if let Some(b) = self.current.next() {
                return Some(b);
            }
            let chunk = self.chunks.next()?;
            self.current = chunk.bytes();
        }
    }
}

/// Iterator over the lines of a rope or slice.
pub struct LinesIter<'a> {
    rope: &'a Rope,
    chars: CharsIter<'a>,
    idx: usize,
    end: usize,
}

impl<'a> LinesIter<'a> {
    pub(crate) fn new(rope: &'a Rope, start: usize, end: usize) -> Self {
        let mut chars = rope.chars();
        // Advance the character iterator to the start of the slice.  The
        // cost is paid once; subsequent line scanning is linear in the
        // slice length rather than logarithmic per character.
        for _ in 0..start {
            let _ = chars.next();
        }
        LinesIter {
            rope,
            chars,
            idx: start,
            end,
        }
    }
}

impl<'a> Iterator for LinesIter<'a> {
    type Item = RopeSlice<'a>;

    fn next(&mut self) -> Option<RopeSlice<'a>> {
        if self.idx >= self.end {
            return None;
        }
        let line_start = self.idx;
        while self.idx < self.end {
            match self.chars.next() {
                Some('\n') => {
                    let slice = RopeSlice::new(self.rope, line_start, self.idx);
                    self.idx += 1;
                    return Some(slice);
                }
                Some(_) => {
                    self.idx += 1;
                }
                None => break,
            }
        }
        let slice = RopeSlice::new(self.rope, line_start, self.end);
        self.idx = self.end + 1;
        Some(slice)
    }
}
