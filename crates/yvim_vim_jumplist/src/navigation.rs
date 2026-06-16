//! Cursor navigation over a jump history.

use crate::entry::Jump;
use crate::history::JumpHistory;

pub struct JumpNavigator {
    current: usize,
}

impl JumpNavigator {
    pub fn new() -> Self {
        Self { current: 0 }
    }

    pub fn current_index(&self) -> usize {
        self.current
    }

    pub fn set_current(&mut self, current: usize) {
        self.current = current;
    }

    pub fn adjust_after_remove(&mut self, kept: &[bool], old_len: usize) {
        if kept.is_empty() {
            self.current = 0;
            return;
        }
        let old_current = self.current.min(old_len);
        let new_current = kept.iter().take(old_current).filter(|&&k| k).count();
        self.current = new_current.min(kept.iter().filter(|&&k| k).count());
    }

    #[allow(dead_code)] // reserved for bounded-history jumplist integration
    pub fn adjust_after_capacity_drain(&mut self, overflow: usize) {
        self.current = self.current.saturating_sub(overflow);
    }

    /// Move backward in jump list (C-o). Returns the jump destination.
    pub fn backward<'a>(&mut self, history: &'a JumpHistory, count: usize) -> Option<&'a Jump> {
        let count = count.max(1);
        let new_current = self.current.saturating_sub(count);
        if new_current == self.current {
            return None;
        }
        self.current = new_current;
        if self.current == 0 {
            None
        } else {
            history.get(self.current - 1)
        }
    }

    /// Move forward in jump list (C-i). Returns the jump destination.
    pub fn forward<'a>(&mut self, history: &'a JumpHistory, count: usize) -> Option<&'a Jump> {
        let count = count.max(1);
        let max_forward = history.len().saturating_sub(self.current);
        if max_forward == 0 {
            return None;
        }
        let move_count = count.min(max_forward);
        self.current += move_count;
        history.get(self.current.saturating_sub(1))
    }

    /// Get the jump at the current position.
    pub fn current<'a>(&self, history: &'a JumpHistory) -> Option<&'a Jump> {
        if self.current > 0 {
            history.get(self.current.saturating_sub(1))
        } else {
            None
        }
    }

    /// Peek backward without moving.
    pub fn peek_backward<'a>(&self, history: &'a JumpHistory) -> Option<&'a Jump> {
        if self.current > 1 {
            history.get(self.current.saturating_sub(2))
        } else {
            None
        }
    }

    /// Peek forward without moving.
    pub fn peek_forward<'a>(&self, history: &'a JumpHistory) -> Option<&'a Jump> {
        history.get(self.current)
    }
}

impl Default for JumpNavigator {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests;
