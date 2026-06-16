/// Information about a branch.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Branch {
    /// Local or remote branch name.
    pub name: String,
    /// Remote name (e.g. `origin`).
    pub remote: Option<String>,
    /// Upstream branch (e.g. `origin/main`).
    pub upstream: Option<String>,
    /// Number of commits ahead of upstream.
    pub ahead: usize,
    /// Number of commits behind upstream.
    pub behind: usize,
    /// Whether this is the currently checked-out branch.
    pub is_current: bool,
    /// Whether this is a remote-tracking branch.
    pub is_remote: bool,
}
