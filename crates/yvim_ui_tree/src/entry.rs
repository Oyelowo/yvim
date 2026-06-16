//! File tree entry types.

use std::path::PathBuf;

/// Type of filesystem entry.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum EntryType {
    File {
        size: u64,
        modified: std::time::SystemTime,
    },
    Directory {
        child_count: usize,
    },
    Symlink {
        target: PathBuf,
    },
}

/// A node in the file tree.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TreeEntry {
    pub path: PathBuf,
    pub name: String,
    pub entry_type: EntryType,
    pub expanded: bool,
    pub children: Vec<TreeEntry>,
    pub depth: usize,
    pub git_status: Option<GitStatus>,
    pub diagnostics: Vec<u8>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum GitStatus {
    Added,
    Modified,
    Deleted,
    Renamed,
    Untracked,
    Ignored,
    Conflicted,
    Staged,
}
