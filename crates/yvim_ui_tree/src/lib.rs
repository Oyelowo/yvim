//! yvim_ui_tree — File tree / Oil.nvim equivalent.

pub mod entry;
pub mod fs;
pub mod oil;
pub mod render;
pub mod tree;

pub use entry::{EntryType, GitStatus, TreeEntry};
pub use tree::FileTree;

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::Write;
    use tempfile::TempDir;

    fn tmpdir() -> TempDir {
        tempfile::tempdir().unwrap()
    }

    #[test]
    fn test_tree_build() {
        let tmp = tmpdir();
        std::fs::create_dir_all(tmp.path().join("a/b")).unwrap();
        std::fs::File::create(tmp.path().join("a/file.txt")).unwrap();

        let tree = FileTree::new(tmp.path());
        assert!(!tree.entries.is_empty());
    }

    #[test]
    fn test_tree_expansion() {
        let tmp = tmpdir();
        std::fs::create_dir_all(tmp.path().join("a/b")).unwrap();
        std::fs::File::create(tmp.path().join("a/file.txt")).unwrap();

        let mut tree = FileTree::new(tmp.path());
        assert_eq!(tree.flatten_entries().len(), 1);
        tree.toggle_expand(0);
        assert!(tree.entries[0].expanded);
        let flat = tree.flatten_entries();
        assert_eq!(flat.len(), 3, "expanded dir should show a/ and a/file.txt");
    }

    #[test]
    fn test_tree_navigation() {
        let tmp = tmpdir();
        std::fs::create_dir_all(tmp.path().join("a")).unwrap();
        std::fs::File::create(tmp.path().join("a/file.txt")).unwrap();

        let mut tree = FileTree::new(tmp.path());
        tree.toggle_expand(0);
        tree.move_down();
        assert_eq!(tree.selected_index, 1);
        tree.move_up();
        assert_eq!(tree.selected_index, 0);
        tree.move_up();
        assert_eq!(tree.selected_index, 0);
    }

    #[test]
    fn test_expand_all() {
        let tmp = tmpdir();
        std::fs::create_dir_all(tmp.path().join("a/b/c")).unwrap();
        std::fs::File::create(tmp.path().join("a/b/file.txt")).unwrap();

        let mut tree = FileTree::new(tmp.path());
        tree.expand_all();
        let flat = tree.flatten_entries();
        assert!(flat.iter().any(|e| e.name == "file.txt"));
    }

    #[test]
    fn test_oil_mode() {
        let tmp = tmpdir();
        let mut file = std::fs::File::create(tmp.path().join("old.txt")).unwrap();
        file.write_all(b"test").unwrap();

        let mut tree = FileTree::new(tmp.path());
        tree.enter_oil_mode();
        assert!(tree.oil_mode);
        assert!(!tree.oil_buffer.is_empty());
    }
}
