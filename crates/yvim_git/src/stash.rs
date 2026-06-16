use chrono::{DateTime, Utc};

/// A single git stash entry.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Stash {
    /// Stash reference, e.g. `stash@{0}`.
    pub name: String,
    /// Stash index parsed from `name`.
    pub index: usize,
    /// Commit hash of the stash commit.
    pub hash: String,
    /// Stash message/subject.
    pub message: String,
    /// Commit timestamp if available.
    pub timestamp: Option<DateTime<Utc>>,
}
