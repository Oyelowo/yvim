/// Working-tree status of a file.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Status {
    /// File is not tracked by git.
    Untracked,
    /// File has unstaged modifications.
    Modified,
    /// File has staged modifications.
    Staged,
    /// File has been renamed.
    Renamed,
    /// File has been deleted.
    Deleted,
    /// File is ignored by git.
    Ignored,
}
