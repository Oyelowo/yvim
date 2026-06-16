use std::ops::Range;

use crate::node::{concat, node_from_str, split_node};
use crate::rope::Rope;

impl Rope {
    /// Insert `text` at char position `idx`, returning a new rope.
    pub fn insert(&self, idx: usize, text: &str) -> Self {
        let (left, right) = split_node(self.root.clone(), idx);
        let mid = node_from_str(text);
        let new_root = concat(concat(left, mid), right);
        let len = new_root.len();
        let line_breaks = new_root.line_breaks();
        Rope {
            root: new_root,
            len,
            line_breaks,
        }
    }

    /// Delete the given char range, returning a new rope.
    pub fn delete(&self, range: Range<usize>) -> Self {
        let (left, mid_right) = split_node(self.root.clone(), range.start);
        let (_, right) = split_node(mid_right, range.end.saturating_sub(range.start));
        let new_root = concat(left, right);
        let len = new_root.len();
        let line_breaks = new_root.line_breaks();
        Rope {
            root: new_root,
            len,
            line_breaks,
        }
    }

    /// Replace the given char range with `text`, returning a new rope.
    pub fn replace(&self, range: Range<usize>, text: &str) -> Self {
        let (left, mid_right) = split_node(self.root.clone(), range.start);
        let (_, right) = split_node(mid_right, range.end.saturating_sub(range.start));
        let mid = node_from_str(text);
        let new_root = concat(concat(left, mid), right);
        let len = new_root.len();
        let line_breaks = new_root.line_breaks();
        Rope {
            root: new_root,
            len,
            line_breaks,
        }
    }

    /// Concatenate two ropes, returning a new rope.
    pub fn concat(&self, other: &Rope) -> Self {
        let new_root = concat(self.root.clone(), other.root.clone());
        let len = new_root.len();
        let line_breaks = new_root.line_breaks();
        Rope {
            root: new_root,
            len,
            line_breaks,
        }
    }

    /// Split the rope at char index `idx`, returning `(left, right)`.
    pub fn split(&self, idx: usize) -> (Self, Self) {
        let (l, r) = split_node(self.root.clone(), idx);
        let left = Rope {
            len: l.len(),
            line_breaks: l.line_breaks(),
            root: l,
        };
        let right = Rope {
            len: r.len(),
            line_breaks: r.line_breaks(),
            root: r,
        };
        (left, right)
    }

    /// Insert a single character at `idx`.
    pub fn insert_char(&self, idx: usize, ch: char) -> Self {
        let mut buf = [0; 4];
        let s = ch.encode_utf8(&mut buf);
        self.insert(idx, s)
    }

    /// Remove the character at `idx`, returning a new rope.
    ///
    /// Out-of-bounds indices leave the rope unchanged.
    pub fn remove(&self, idx: usize) -> Self {
        if idx >= self.len {
            return self.clone();
        }
        self.delete(idx..idx + 1)
    }

    /// Prepend `text` to the rope.
    pub fn prepend(&self, text: &str) -> Self {
        self.insert(0, text)
    }

    /// Append `text` to the rope.
    pub fn append(&self, text: &str) -> Self {
        self.insert(self.len, text)
    }
}
