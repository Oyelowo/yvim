//! Filesystem operations for the file tree.

use std::path::Path;

use crate::tree::FileTree;

impl FileTree {
    pub fn create_file(&mut self, path: impl AsRef<Path>) -> std::io::Result<()> {
        let path = path.as_ref();
        if let Some(parent) = path.parent() {
            std::fs::create_dir_all(parent)?;
        }
        std::fs::File::create(path)?;
        self.refresh();
        Ok(())
    }

    pub fn create_dir(&mut self, path: impl AsRef<Path>) -> std::io::Result<()> {
        std::fs::create_dir_all(path)?;
        self.refresh();
        Ok(())
    }

    pub fn delete(&mut self, path: impl AsRef<Path>) -> std::io::Result<()> {
        let path = path.as_ref();
        if path.is_dir() {
            std::fs::remove_dir_all(path)?;
        } else {
            std::fs::remove_file(path)?;
        }
        self.refresh();
        Ok(())
    }

    pub fn rename(&mut self, from: impl AsRef<Path>, to: impl AsRef<Path>) -> std::io::Result<()> {
        std::fs::rename(from, to)?;
        self.refresh();
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::entry::EntryType;
    use tempfile::TempDir;

    fn tmpdir() -> TempDir {
        tempfile::tempdir().unwrap()
    }

    #[test]
    fn create_file_updates_tree() {
        let tmp = tmpdir();
        let mut tree = FileTree::new(tmp.path());
        assert!(tree.entries.is_empty());

        tree.create_file(tmp.path().join("new.txt")).unwrap();
        assert_eq!(tree.entries.len(), 1);
        assert!(tmp.path().join("new.txt").exists());
    }

    #[test]
    fn create_dir_updates_tree() {
        let tmp = tmpdir();
        let mut tree = FileTree::new(tmp.path());
        tree.create_dir(tmp.path().join("sub")).unwrap();
        assert_eq!(tree.entries.len(), 1);
        assert!(matches!(
            tree.entries[0].entry_type,
            EntryType::Directory { .. }
        ));
    }

    #[test]
    fn create_file_creates_parent_directories() {
        let tmp = tmpdir();
        let mut tree = FileTree::new(tmp.path());
        tree.create_file(tmp.path().join("a/b/c.txt")).unwrap();
        assert!(tmp.path().join("a/b/c.txt").exists());
    }

    #[test]
    fn delete_file_updates_tree() {
        let tmp = tmpdir();
        std::fs::File::create(tmp.path().join("old.txt")).unwrap();
        let mut tree = FileTree::new(tmp.path());
        assert_eq!(tree.entries.len(), 1);

        tree.delete(tmp.path().join("old.txt")).unwrap();
        assert!(tree.entries.is_empty());
        assert!(!tmp.path().join("old.txt").exists());
    }

    #[test]
    fn delete_directory_updates_tree() {
        let tmp = tmpdir();
        std::fs::create_dir(tmp.path().join("dir")).unwrap();
        let mut tree = FileTree::new(tmp.path());
        assert_eq!(tree.entries.len(), 1);

        tree.delete(tmp.path().join("dir")).unwrap();
        assert!(tree.entries.is_empty());
    }

    #[test]
    fn rename_file_updates_tree() {
        let tmp = tmpdir();
        std::fs::File::create(tmp.path().join("old.txt")).unwrap();
        let mut tree = FileTree::new(tmp.path());
        assert_eq!(tree.entries[0].name, "old.txt");

        tree.rename(tmp.path().join("old.txt"), tmp.path().join("new.txt"))
            .unwrap();
        assert_eq!(tree.entries.len(), 1);
        assert_eq!(tree.entries[0].name, "new.txt");
        assert!(tmp.path().join("new.txt").exists());
        assert!(!tmp.path().join("old.txt").exists());
    }

    #[test]
    fn delete_nonexistent_returns_error() {
        let tmp = tmpdir();
        let mut tree = FileTree::new(tmp.path());
        assert!(tree.delete(tmp.path().join("nope.txt")).is_err());
    }
}
