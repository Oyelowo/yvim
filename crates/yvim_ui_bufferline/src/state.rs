//! Bufferline state and tab lifecycle.

use crate::{BufferSort, BufferTab};

/// Bufferline state.
pub struct Bufferline {
    pub tabs: Vec<BufferTab>,
    pub visible_start: usize,
    pub pick_mode: bool,
    pub pick_chars: Vec<char>,
    pub separator_style: crate::SeparatorStyle,
    pub max_name_length: usize,
    pub show_close_icon: bool,
    pub show_buffer_icons: bool,
    pub diagnostics_indicator: bool,
}

impl Default for Bufferline {
    fn default() -> Self {
        Self::new()
    }
}

impl Bufferline {
    /// Create a new empty bufferline.
    pub fn new() -> Self {
        Self {
            tabs: Vec::new(),
            visible_start: 0,
            pick_mode: false,
            pick_chars: "asdfjkl;ghnmxcvbziowerutyqpASDFJKLGHNMXCVBZIOWERUTYQP"
                .chars()
                .collect(),
            separator_style: crate::SeparatorStyle::Thin,
            max_name_length: 18,
            show_close_icon: true,
            show_buffer_icons: true,
            diagnostics_indicator: true,
        }
    }

    /// Update the tab list from the current set of buffers.
    pub fn update_buffers(&mut self, buffers: &[(u64, String, bool, bool)]) {
        let mut new_tabs = Vec::new();
        for &(id, ref name, modified, readonly) in buffers {
            let existing = self.tabs.iter().find(|t| t.buffer_id == id);
            new_tabs.push(BufferTab {
                buffer_id: id,
                name: truncate_name(name, self.max_name_length),
                icon: self.file_icon(name),
                modified,
                readonly,
                pinned: existing.map(|t| t.pinned).unwrap_or(false),
                diagnostics_errors: 0,
                diagnostics_warnings: 0,
                active: false,
                last_used: existing
                    .map(|t| t.last_used)
                    .unwrap_or(std::time::Instant::now()),
            });
        }
        self.tabs = new_tabs;
        self.normalize_visible_start();
    }

    /// Mark the given buffer as active.
    pub fn set_active(&mut self, buffer_id: u64) {
        for tab in &mut self.tabs {
            tab.active = tab.buffer_id == buffer_id;
            if tab.active {
                tab.last_used = std::time::Instant::now();
            }
        }
    }

    /// Remove a buffer from the tab list.
    pub fn close_buffer(&mut self, buffer_id: u64) {
        self.tabs.retain(|t| t.buffer_id != buffer_id);
        self.normalize_visible_start();
    }

    /// Ensure `visible_start` points to a valid position after tab mutations.
    fn normalize_visible_start(&mut self) {
        if self.tabs.is_empty() {
            self.visible_start = 0;
        } else if self.visible_start >= self.tabs.len() {
            self.visible_start = self.tabs.len() - 1;
        }
    }

    /// Toggle the pinned state of a buffer tab.
    pub fn toggle_pin(&mut self, buffer_id: u64) {
        if let Some(tab) = self.tabs.iter_mut().find(|t| t.buffer_id == buffer_id) {
            tab.pinned = !tab.pinned;
        }
    }

    /// Set diagnostic counts for a buffer.
    pub fn set_diagnostics(&mut self, buffer_id: u64, errors: usize, warnings: usize) {
        if let Some(tab) = self.tabs.iter_mut().find(|t| t.buffer_id == buffer_id) {
            tab.diagnostics_errors = errors;
            tab.diagnostics_warnings = warnings;
        }
    }

    /// Enter pick mode (quick-jump to tabs by character).
    pub fn enter_pick_mode(&mut self) {
        self.pick_mode = true;
    }

    /// Exit pick mode.
    pub fn exit_pick_mode(&mut self) {
        self.pick_mode = false;
    }

    /// Find a buffer by its pick character.
    pub fn pick_by_char(&self, ch: char) -> Option<u64> {
        if !self.pick_mode {
            return None;
        }
        for (i, tab) in self.tabs.iter().enumerate() {
            if let Some(&pick) = self.pick_chars.get(i)
                && pick == ch
            {
                return Some(tab.buffer_id);
            }
        }
        None
    }

    /// Scroll visible tabs left.
    pub fn scroll_left(&mut self) {
        if self.visible_start > 0 {
            self.visible_start -= 1;
        }
    }

    /// Scroll visible tabs right.
    pub fn scroll_right(&mut self) {
        if self.visible_start + 1 < self.tabs.len() {
            self.visible_start += 1;
        }
    }

    /// Sort tabs by the given criteria.
    pub fn sort_by(&mut self, sort: BufferSort) {
        match sort {
            BufferSort::Id => self.tabs.sort_by_key(|t| t.buffer_id),
            BufferSort::Name => self.tabs.sort_by(|a, b| a.name.cmp(&b.name)),
            BufferSort::LastUsed => self.tabs.sort_by_key(|b| std::cmp::Reverse(b.last_used)),
            BufferSort::Directory => self.tabs.sort_by(|a, b| {
                let a_dir = a.name.contains('/');
                let b_dir = b.name.contains('/');
                b_dir.cmp(&a_dir).then_with(|| a.name.cmp(&b.name))
            }),
        }
    }
}

/// Truncate `name` so that its display width is at most `max_width`, appending an ellipsis.
fn truncate_name(name: &str, max_width: usize) -> String {
    if max_width == 0 {
        return String::new();
    }
    if unicode_width::UnicodeWidthStr::width(name) <= max_width {
        return name.to_string();
    }
    let mut result = String::new();
    let mut len = 0;
    for ch in name.chars() {
        let w = unicode_width::UnicodeWidthChar::width(ch).unwrap_or(1);
        if len + w + 1 > max_width {
            break;
        }
        result.push(ch);
        len += w;
    }
    result.push('…');
    result
}

#[cfg(test)]
pub(crate) fn truncate_name_for_test(name: &str, max_width: usize) -> String {
    truncate_name(name, max_width)
}
