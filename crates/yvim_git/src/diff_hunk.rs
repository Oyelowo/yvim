/// A hunk within a unified diff.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DiffHunk {
    /// Starting line number in the old file.
    pub old_start: usize,
    /// Number of lines in the old file.
    pub old_len: usize,
    /// Starting line number in the new file.
    pub new_start: usize,
    /// Number of lines in the new file.
    pub new_len: usize,
    /// Raw diff lines (prefixed with `+`, `-`, ` `).
    pub lines: Vec<String>,
}
