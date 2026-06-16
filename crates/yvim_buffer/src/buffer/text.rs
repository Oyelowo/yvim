//! Buffer text editing operations.

use crate::buffer::Buffer;

impl Buffer {
    pub fn insert_char(&mut self, idx: usize, ch: char) {
        self.rope = self.rope.insert_char(idx, ch);
        self.dirty = true;
    }

    pub fn insert_str(&mut self, idx: usize, s: &str) {
        if s.is_empty() {
            return;
        }
        self.rope = self.rope.insert(idx, s);
        self.dirty = true;
    }

    pub fn delete_range(&mut self, start: usize, end: usize) {
        if start >= end || start >= self.rope.len() {
            return;
        }
        self.rope = self.rope.delete(start..end);
        self.dirty = true;
    }

    pub fn remove(&mut self, idx: usize) {
        if idx >= self.rope.len() {
            return;
        }
        self.rope = self.rope.remove(idx);
        self.dirty = true;
    }

    pub fn append(&mut self, s: &str) {
        if s.is_empty() {
            return;
        }
        self.rope = self.rope.append(s);
        self.dirty = true;
    }

    pub fn prepend(&mut self, s: &str) {
        if s.is_empty() {
            return;
        }
        self.rope = self.rope.prepend(s);
        self.dirty = true;
    }

    pub fn replace(&mut self, start: usize, end: usize, s: &str) {
        if start > end || (start == end && s.is_empty()) {
            return;
        }
        // Replacing past the end of the rope with an empty string does nothing.
        if s.is_empty() && start >= self.rope.len() {
            return;
        }
        // If the replacement is identical to the existing range, this is a no-op.
        if self.rope.slice(start..end) == s {
            return;
        }
        self.rope = self.rope.replace(start..end, s);
        self.dirty = true;
    }

    /// Replace the entire buffer contents.
    pub fn set_text(&mut self, s: &str) {
        self.rope = yvim_rope::Rope::from_str(s);
        self.dirty = true;
    }

    /// Clear all buffer contents.
    pub fn clear(&mut self) {
        if self.rope.is_empty() {
            return;
        }
        self.rope = yvim_rope::Rope::new();
        self.dirty = true;
    }
}
