use chrono::{DateTime, Utc};
use std::path::PathBuf;

/// A file recently opened by the editor.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RecentFile {
    /// Absolute or relative path to the file.
    pub path: PathBuf,
    /// When the file was last opened.
    pub last_opened: DateTime<Utc>,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_recent_file_new() {
        let now = Utc::now();
        let rf = RecentFile {
            path: PathBuf::from("/tmp/main.rs"),
            last_opened: now,
        };
        assert_eq!(rf.path, PathBuf::from("/tmp/main.rs"));
        assert_eq!(rf.last_opened, now);
    }

    #[test]
    fn test_recent_file_clone_equality() {
        let rf = RecentFile {
            path: PathBuf::from("/tmp/main.rs"),
            last_opened: Utc::now(),
        };
        let cloned = rf.clone();
        assert_eq!(rf, cloned);
    }
}
