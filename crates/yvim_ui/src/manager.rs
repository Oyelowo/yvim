//! UI manager for all tabpages.

use crate::tab::{Tabpage, TabpageId};

/// UI manager for all tabpages.
pub struct UIManager {
    pub tabpages: Vec<Tabpage>,
    pub current_tab: usize,
    next_tab_id: u64,
}

impl Default for UIManager {
    fn default() -> Self {
        Self::new()
    }
}

impl UIManager {
    pub fn new() -> Self {
        Self {
            tabpages: vec![Tabpage::new(TabpageId(1), 80, 24)],
            current_tab: 0,
            next_tab_id: 2,
        }
    }

    pub fn current_tab(&self) -> &Tabpage {
        &self.tabpages[self.current_tab]
    }

    pub fn current_tab_mut(&mut self) -> &mut Tabpage {
        &mut self.tabpages[self.current_tab]
    }

    pub fn new_tab(&mut self, width: usize, height: usize) -> TabpageId {
        let id = TabpageId(self.next_tab_id);
        self.next_tab_id += 1;
        self.tabpages.push(Tabpage::new(id, width, height));
        self.current_tab = self.tabpages.len() - 1;
        id
    }

    pub fn close_tab(&mut self, idx: usize) {
        if self.tabpages.len() <= 1 || idx >= self.tabpages.len() {
            return;
        }
        self.tabpages.remove(idx);
        self.current_tab = self.current_tab.min(self.tabpages.len() - 1);
    }

    pub fn next_tab(&mut self) {
        self.current_tab = (self.current_tab + 1) % self.tabpages.len();
    }

    pub fn prev_tab(&mut self) {
        self.current_tab = self
            .current_tab
            .checked_sub(1)
            .unwrap_or(self.tabpages.len() - 1);
    }

    pub fn goto_tab(&mut self, idx: usize) {
        if idx < self.tabpages.len() {
            self.current_tab = idx;
        }
    }

    pub fn resize_all(&mut self, width: usize, height: usize) {
        for tab in &mut self.tabpages {
            tab.resize(width, height);
        }
    }

    /// Set the next tab id counter. Used during session restore.
    pub fn set_next_tab_id(&mut self, id: u64) {
        self.next_tab_id = id;
    }
}
