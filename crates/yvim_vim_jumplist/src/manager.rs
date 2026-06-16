//! Jump list manager for all windows.

use std::collections::HashMap;

use crate::list::Jumplist;

pub struct JumplistManager {
    lists: HashMap<u64, Jumplist>,
    default_capacity: usize,
}

impl Default for JumplistManager {
    fn default() -> Self {
        Self::new()
    }
}

impl JumplistManager {
    pub fn new() -> Self {
        Self::with_capacity(100)
    }

    pub fn with_capacity(cap: usize) -> Self {
        Self {
            lists: HashMap::new(),
            default_capacity: cap,
        }
    }

    pub fn get_or_create(&mut self, window_id: u64) -> &mut Jumplist {
        self.lists
            .entry(window_id)
            .or_insert_with(|| Jumplist::with_capacity(self.default_capacity))
    }

    pub fn get(&self, window_id: u64) -> Option<&Jumplist> {
        self.lists.get(&window_id)
    }

    pub fn get_mut(&mut self, window_id: u64) -> Option<&mut Jumplist> {
        self.lists.get_mut(&window_id)
    }

    pub fn remove_window(&mut self, window_id: u64) {
        self.lists.remove(&window_id);
    }

    pub fn remove_buffer(&mut self, buffer_id: u64) {
        for list in self.lists.values_mut() {
            list.remove_buffer(buffer_id);
        }
    }

    pub fn shift_lines(&mut self, buffer_id: u64, line: usize, delta: isize) {
        for list in self.lists.values_mut() {
            list.shift_lines(buffer_id, line, delta);
        }
    }

    /// Remove all jump lists.
    pub fn clear(&mut self) {
        self.lists.clear();
    }
}

#[cfg(test)]
mod tests;
