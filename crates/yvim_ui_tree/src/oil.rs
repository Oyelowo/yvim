//! Oil-style buffer editing mode for the file tree.

use std::path::Path;

use crate::entry::EntryType;
use crate::tree::FileTree;

impl FileTree {
    pub fn enter_oil_mode(&mut self) {
        self.oil_mode = true;
        self.oil_buffer.clear();
        self.oil_original_paths.clear();
        let flat: Vec<_> = self
            .flatten_entries()
            .iter()
            .map(|e| {
                let prefix = "  ".repeat(e.depth);
                let icon = match e.entry_type {
                    EntryType::Directory { .. } => "📁",
                    EntryType::File { .. } => "📄",
                    EntryType::Symlink { .. } => "🔗",
                };
                (format!("{}{} {}", prefix, icon, e.name), e.path.clone())
            })
            .collect();
        for (i, (line, path)) in flat.into_iter().enumerate() {
            self.oil_buffer.push(line);
            self.oil_original_paths.insert(i, path);
        }
    }

    pub fn exit_oil_mode(&mut self) {
        self.oil_mode = false;
        self.oil_buffer.clear();
        self.oil_original_paths.clear();
        self.refresh();
    }

    pub fn apply_oil_changes(&mut self) {
        for (i, line) in self.oil_buffer.iter().enumerate() {
            if let Some(original) = self.oil_original_paths.get(&i) {
                let name = line
                    .trim_start()
                    .trim_start_matches(['📁', '📄', '🔗'])
                    .trim();
                let parent = original.parent().unwrap_or(Path::new(""));
                let new_path = parent.join(name);
                if new_path != *original {
                    let _ = std::fs::rename(original, &new_path);
                }
            }
        }
        self.exit_oil_mode();
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::Write;
    use tempfile::TempDir;

    fn tmpdir() -> TempDir {
        tempfile::tempdir().unwrap()
    }

    #[test]
    fn enter_oil_mode_populates_buffer_and_paths() {
        let tmp = tmpdir();
        std::fs::create_dir_all(tmp.path().join("a")).unwrap();
        std::fs::File::create(tmp.path().join("a/file.txt")).unwrap();
        let mut tree = FileTree::new(tmp.path());
        tree.toggle_expand(0);

        tree.enter_oil_mode();
        assert!(tree.oil_mode);
        assert_eq!(tree.oil_buffer.len(), tree.flatten_entries().len());
        assert!(tree.oil_buffer[1].contains("file.txt"));
        assert_eq!(
            tree.oil_original_paths.get(&1),
            Some(&tmp.path().join("a/file.txt"))
        );
    }

    #[test]
    fn exit_oil_mode_clears_state() {
        let tmp = tmpdir();
        std::fs::File::create(tmp.path().join("x.txt")).unwrap();
        let mut tree = FileTree::new(tmp.path());
        tree.enter_oil_mode();
        tree.exit_oil_mode();
        assert!(!tree.oil_mode);
        assert!(tree.oil_buffer.is_empty());
        assert!(tree.oil_original_paths.is_empty());
    }

    #[test]
    fn apply_oil_changes_renames_file() {
        let tmp = tmpdir();
        let mut file = std::fs::File::create(tmp.path().join("old.txt")).unwrap();
        file.write_all(b"hi").unwrap();

        let mut tree = FileTree::new(tmp.path());
        tree.enter_oil_mode();
        tree.oil_buffer[0] = "📄 new.txt".to_string();
        tree.apply_oil_changes();

        assert!(!tree.oil_mode);
        assert!(tmp.path().join("new.txt").exists());
        assert!(!tmp.path().join("old.txt").exists());
        assert_eq!(tree.entries[0].name, "new.txt");
    }

    #[test]
    fn apply_oil_changes_no_op_when_name_unchanged() {
        let tmp = tmpdir();
        std::fs::File::create(tmp.path().join("same.txt")).unwrap();
        let mut tree = FileTree::new(tmp.path());
        tree.enter_oil_mode();
        tree.apply_oil_changes();
        assert!(tmp.path().join("same.txt").exists());
        assert_eq!(tree.entries[0].name, "same.txt");
    }

    #[test]
    fn apply_oil_changes_empty_buffer_does_not_panic() {
        let tmp = tmpdir();
        let mut tree = FileTree::new(tmp.path());
        tree.enter_oil_mode();
        tree.apply_oil_changes();
        assert!(!tree.oil_mode);
    }

    #[test]
    fn apply_oil_changes_preserves_directory_structure() {
        let tmp = tmpdir();
        std::fs::create_dir_all(tmp.path().join("a")).unwrap();
        std::fs::File::create(tmp.path().join("a/old.txt")).unwrap();

        let mut tree = FileTree::new(tmp.path());
        tree.toggle_expand(0);
        tree.enter_oil_mode();

        // Find the line containing old.txt and rename it.
        let idx = tree
            .oil_buffer
            .iter()
            .position(|l| l.contains("old.txt"))
            .unwrap();
        tree.oil_buffer[idx] = "  📄 renamed.txt".to_string();
        tree.apply_oil_changes();

        assert!(tmp.path().join("a/renamed.txt").exists());
        assert!(!tmp.path().join("a/old.txt").exists());
    }
}
