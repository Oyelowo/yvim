use chrono::{DateTime, Utc};

/// A single commit in the repository history.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Commit {
    /// Full commit hash.
    pub hash: String,
    /// Author name.
    pub author: String,
    /// Commit message (first line).
    pub message: String,
    /// Commit timestamp.
    pub timestamp: DateTime<Utc>,
}
