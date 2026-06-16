//! Bufferline types.

use std::time::Instant;

/// A single buffer tab.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct BufferTab {
    pub buffer_id: u64,
    pub name: String,
    pub icon: Option<char>,
    pub modified: bool,
    pub readonly: bool,
    pub pinned: bool,
    pub diagnostics_errors: usize,
    pub diagnostics_warnings: usize,
    pub active: bool,
    pub last_used: Instant,
}

/// Tab separator visual style.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SeparatorStyle {
    None,
    Slant,
    Thick,
    Thin,
    Padded,
}

/// Sort order for buffer tabs.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BufferSort {
    Id,
    Name,
    LastUsed,
    Directory,
}
