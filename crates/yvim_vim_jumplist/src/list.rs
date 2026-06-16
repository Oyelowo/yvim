//! Jump list for a single window.

use crate::entry::Jump;
use crate::history::JumpHistory;
use crate::navigation::JumpNavigator;

pub struct Jumplist {
    history: JumpHistory,
    nav: JumpNavigator,
}

impl Default for Jumplist {
    fn default() -> Self {
        Self::new()
    }
}

impl Jumplist {
    pub fn new() -> Self {
        Self::with_capacity(100)
    }

    pub fn with_capacity(max: usize) -> Self {
        Self {
            history: JumpHistory::new(max),
            nav: JumpNavigator::new(),
        }
    }

    /// Record a new jump. If we're not at the end of the list, discard forward jumps.
    pub fn push(&mut self, jump: Jump) {
        self.history.truncate_to(self.nav.current_index());
        self.history.push(jump);
        self.nav.set_current(self.history.len());
    }

    /// Move backward in jump list (C-o). Returns the jump destination.
    pub fn backward(&mut self, count: usize) -> Option<&Jump> {
        self.nav.backward(&self.history, count)
    }

    /// Move forward in jump list (C-i). Returns the jump destination.
    pub fn forward(&mut self, count: usize) -> Option<&Jump> {
        self.nav.forward(&self.history, count)
    }

    /// Get the jump at the current position.
    pub fn current(&self) -> Option<&Jump> {
        self.nav.current(&self.history)
    }

    /// Get all jumps.
    pub fn jumps(&self) -> &[Jump] {
        self.history.slice()
    }

    /// Current index (0-based, points to next free slot when at end).
    pub fn current_index(&self) -> usize {
        self.nav.current_index()
    }

    /// Clear all jumps.
    pub fn clear(&mut self) {
        self.history.clear();
        self.nav.set_current(0);
    }

    /// Update buffer references (e.g., after buffer renumbering).
    pub fn remap_buffer(&mut self, old_id: u64, new_id: u64) {
        self.history.remap_buffer(old_id, new_id);
    }

    /// Remove all jumps to a deleted buffer.
    pub fn remove_buffer(&mut self, buffer_id: u64) {
        let old_len = self.history.len();
        let kept = self.history.remove_buffer(buffer_id);
        self.nav.adjust_after_remove(&kept, old_len);
    }

    /// Update line numbers after insertions/deletions in a buffer.
    pub fn shift_lines(&mut self, buffer_id: u64, line: usize, delta: isize) {
        self.history.shift_lines(buffer_id, line, delta);
    }

    /// Number of jumps in the list.
    pub fn len(&self) -> usize {
        self.history.len()
    }

    pub fn is_empty(&self) -> bool {
        self.history.is_empty()
    }

    /// Get jump at index.
    pub fn get(&self, index: usize) -> Option<&Jump> {
        self.history.get(index)
    }

    /// Peek backward without moving.
    pub fn peek_backward(&self) -> Option<&Jump> {
        self.nav.peek_backward(&self.history)
    }

    /// Peek forward without moving.
    pub fn peek_forward(&self) -> Option<&Jump> {
        self.nav.peek_forward(&self.history)
    }
}

#[cfg(test)]
mod tests;
