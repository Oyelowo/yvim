//! File tree state and traversal.

use std::collections::HashMap;
use std::path::{Path, PathBuf};

use crate::entry::{EntryType, GitStatus, TreeEntry};

/// File tree state.
pub struct FileTree {
    pub root_path: PathBuf,
    pub entries: Vec<TreeEntry>,
    pub selected_index: usize,
    pub show_hidden: bool,
    pub git_status: HashMap<PathBuf, GitStatus>,
    pub oil_mode: bool,
    pub oil_buffer: Vec<String>,
    pub oil_original_paths: HashMap<usize, PathBuf>,
}

impl FileTree {
    pub fn new(root: impl Into<PathBuf>) -> Self {
        let root_path = root.into();
        let mut tree = Self {
            root_path: root_path.clone(),
            entries: Vec::new(),
            selected_index: 0,
            show_hidden: false,
            git_status: HashMap::new(),
            oil_mode: false,
            oil_buffer: Vec::new(),
            oil_original_paths: HashMap::new(),
        };
        tree.refresh();
        tree
    }

    pub fn refresh(&mut self) {
        self.entries = self.read_dir(&self.root_path, 0);
    }

    fn read_dir(&self, path: &Path, depth: usize) -> Vec<TreeEntry> {
        let mut entries = Vec::new();
        let Ok(read_dir) = std::fs::read_dir(path) else {
            return entries;
        };
        let mut items: Vec<_> = read_dir.filter_map(|e| e.ok()).collect();
        items.sort_by(|a, b| {
            let a_dir = a.file_type().map(|t| t.is_dir()).unwrap_or(false);
            let b_dir = b.file_type().map(|t| t.is_dir()).unwrap_or(false);
            b_dir
                .cmp(&a_dir)
                .then_with(|| a.file_name().cmp(&b.file_name()))
        });

        for item in items {
            let name = item.file_name().to_string_lossy().into_owned();
            if !self.show_hidden && name.starts_with('.') {
                continue;
            }

            let entry_type = match item.file_type() {
                Ok(t) if t.is_dir() => EntryType::Directory { child_count: 0 },
                Ok(t) if t.is_symlink() => EntryType::Symlink {
                    target: item.path().read_link().unwrap_or_default(),
                },
                _ => {
                    let meta = item.metadata();
                    EntryType::File {
                        size: meta.as_ref().map(|m| m.len()).unwrap_or(0),
                        modified: meta
                            .ok()
                            .and_then(|m| m.modified().ok())
                            .unwrap_or(std::time::UNIX_EPOCH),
                    }
                }
            };

            let git_status = self.git_status.get(&item.path()).copied();
            let path = item.path();

            entries.push(TreeEntry {
                path,
                name,
                entry_type,
                expanded: false,
                children: Vec::new(),
                depth,
                git_status,
                diagnostics: Vec::new(),
            });
        }
        entries
    }

    pub fn toggle_expand(&mut self, index: usize) {
        let flat = self.flatten_entries();
        let Some(entry) = flat.get(index) else { return };
        let path = entry.path.clone();
        let needs_load = if let Some(e) = self.find_mut(&path) {
            if matches!(e.entry_type, EntryType::Directory { .. }) {
                e.expanded = !e.expanded;
                e.expanded && e.children.is_empty()
            } else {
                false
            }
        } else {
            false
        };
        if needs_load {
            let depth = self.find(&path).map(|e| e.depth).unwrap_or(0);
            let children = self.read_dir(&path, depth + 1);
            if let Some(e) = self.find_mut(&path) {
                e.children = children;
            }
        }
    }

    pub fn expand_all(&mut self) {
        let top_level_paths: Vec<PathBuf> = self.entries.iter().map(|e| e.path.clone()).collect();
        for path in top_level_paths {
            self.expand_recursive(&path);
        }
    }

    fn expand_recursive(&mut self, path: &Path) {
        let needs_load = if let Some(e) = self.find_mut(path) {
            if matches!(e.entry_type, EntryType::Directory { .. }) {
                let load = !e.expanded || e.children.is_empty();
                e.expanded = true;
                load
            } else {
                false
            }
        } else {
            return;
        };
        if needs_load {
            let depth = self.find(path).map(|e| e.depth).unwrap_or(0);
            let children = self.read_dir(path, depth + 1);
            if let Some(e) = self.find_mut(path) {
                e.children = children;
            }
        }
        let children_paths: Vec<PathBuf> = if let Some(e) = self.find(path) {
            e.children.iter().map(|c| c.path.clone()).collect()
        } else {
            Vec::new()
        };
        for child_path in children_paths {
            self.expand_recursive(&child_path);
        }
    }

    pub fn collapse_all(&mut self) {
        for e in &mut self.entries {
            e.expanded = false;
            e.children.clear();
        }
    }

    pub fn selected(&self) -> Option<&TreeEntry> {
        let flat = self.flatten_entries();
        flat.get(self.selected_index).copied()
    }

    pub fn selected_mut(&mut self) -> Option<&mut TreeEntry> {
        let path = self
            .flatten_entries()
            .get(self.selected_index)?
            .path
            .clone();
        self.find_mut(&path)
    }

    pub fn move_down(&mut self) {
        let flat = self.flatten_entries();
        if self.selected_index + 1 < flat.len() {
            self.selected_index += 1;
        }
    }

    pub fn move_up(&mut self) {
        if self.selected_index > 0 {
            self.selected_index -= 1;
        }
    }

    pub fn move_to_parent(&mut self) {
        let flat = self.flatten_entries();
        if let Some(entry) = flat.get(self.selected_index)
            && let Some(parent) = entry.path.parent()
        {
            for (i, e) in flat.iter().enumerate() {
                if e.path == parent {
                    self.selected_index = i;
                    return;
                }
            }
        }
    }

    pub fn flatten_entries(&self) -> Vec<&TreeEntry> {
        let mut result = Vec::new();
        for e in &self.entries {
            self.flatten_entry(e, &mut result);
        }
        result
    }

    fn flatten_entry<'a>(&self, entry: &'a TreeEntry, result: &mut Vec<&'a TreeEntry>) {
        result.push(entry);
        if entry.expanded {
            for child in &entry.children {
                self.flatten_entry(child, result);
            }
        }
    }

    fn find(&self, path: &Path) -> Option<&TreeEntry> {
        Self::find_in_vec_imm(&self.entries, path)
    }

    fn find_mut(&mut self, path: &Path) -> Option<&mut TreeEntry> {
        Self::find_in_vec(&mut self.entries, path)
    }

    fn find_in_vec_imm<'a>(entries: &'a Vec<TreeEntry>, path: &Path) -> Option<&'a TreeEntry> {
        for e in entries {
            if e.path == path {
                return Some(e);
            }
            if let Some(found) = Self::find_in_vec_imm(&e.children, path) {
                return Some(found);
            }
        }
        None
    }

    fn find_in_vec<'a>(entries: &'a mut Vec<TreeEntry>, path: &Path) -> Option<&'a mut TreeEntry> {
        for e in entries {
            if e.path == path {
                return Some(e);
            }
            if let Some(found) = Self::find_in_vec(&mut e.children, path) {
                return Some(found);
            }
        }
        None
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use tempfile::TempDir;

    fn tmpdir() -> TempDir {
        tempfile::tempdir().unwrap()
    }

    #[test]
    fn new_empty_dir_has_no_entries() {
        let tmp = tmpdir();
        let tree = FileTree::new(tmp.path());
        assert!(tree.entries.is_empty());
        assert_eq!(tree.selected_index, 0);
    }

    #[test]
    fn new_nonexistent_path_has_no_entries() {
        let tmp = tmpdir();
        let missing = tmp.path().join("does_not_exist");
        let tree = FileTree::new(&missing);
        assert!(tree.entries.is_empty());
    }

    #[test]
    fn refresh_updates_after_filesystem_change() {
        let tmp = tmpdir();
        let mut tree = FileTree::new(tmp.path());
        assert!(tree.entries.is_empty());

        std::fs::File::create(tmp.path().join("new.txt")).unwrap();
        tree.refresh();
        assert_eq!(tree.entries.len(), 1);
        assert_eq!(tree.entries[0].name, "new.txt");
    }

    #[test]
    fn toggle_expand_file_does_nothing() {
        let tmp = tmpdir();
        std::fs::File::create(tmp.path().join("file.txt")).unwrap();
        let mut tree = FileTree::new(tmp.path());
        assert!(!tree.entries[0].expanded);
        tree.toggle_expand(0);
        assert!(!tree.entries[0].expanded);
    }

    #[test]
    fn toggle_expand_invalid_index_is_noop() {
        let tmp = tmpdir();
        std::fs::File::create(tmp.path().join("file.txt")).unwrap();
        let mut tree = FileTree::new(tmp.path());
        tree.toggle_expand(100);
        assert_eq!(tree.entries.len(), 1);
    }

    #[test]
    fn collapse_all_clears_children() {
        let tmp = tmpdir();
        std::fs::create_dir_all(tmp.path().join("a/b/c")).unwrap();
        let mut tree = FileTree::new(tmp.path());
        tree.expand_all();
        assert!(tree.entries[0].expanded);
        assert!(!tree.entries[0].children.is_empty());

        tree.collapse_all();
        assert!(!tree.entries[0].expanded);
        assert!(tree.entries[0].children.is_empty());
    }

    #[test]
    fn navigation_bounds_on_empty_tree() {
        let tmp = tmpdir();
        let mut tree = FileTree::new(tmp.path());
        tree.move_down();
        tree.move_up();
        tree.move_to_parent();
        assert_eq!(tree.selected_index, 0);
    }

    #[test]
    fn move_to_parent_root_is_noop() {
        let tmp = tmpdir();
        std::fs::File::create(tmp.path().join("file.txt")).unwrap();
        let mut tree = FileTree::new(tmp.path());
        tree.selected_index = 0;
        tree.move_to_parent();
        assert_eq!(tree.selected_index, 0);
    }

    #[test]
    fn selected_returns_none_when_empty() {
        let tmp = tmpdir();
        let mut tree = FileTree::new(tmp.path());
        assert!(tree.selected().is_none());
        assert!(tree.selected_mut().is_none());
    }

    #[test]
    fn show_hidden_filters_dotfiles() {
        let tmp = tmpdir();
        std::fs::File::create(tmp.path().join("visible.txt")).unwrap();
        std::fs::File::create(tmp.path().join(".hidden")).unwrap();

        let mut tree = FileTree::new(tmp.path());
        assert_eq!(tree.entries.len(), 1);
        assert_eq!(tree.entries[0].name, "visible.txt");

        tree.show_hidden = true;
        tree.refresh();
        assert_eq!(tree.entries.len(), 2);
        assert!(tree.entries.iter().any(|e| e.name == ".hidden"));
    }

    #[test]
    fn sorting_directories_before_files_alphabetically() {
        let tmp = tmpdir();
        std::fs::File::create(tmp.path().join("z.txt")).unwrap();
        std::fs::File::create(tmp.path().join("a.txt")).unwrap();
        std::fs::create_dir(tmp.path().join("dir_b")).unwrap();
        std::fs::create_dir(tmp.path().join("dir_a")).unwrap();

        let tree = FileTree::new(tmp.path());
        let names: Vec<_> = tree.entries.iter().map(|e| e.name.as_str()).collect();
        assert_eq!(names, &["dir_a", "dir_b", "a.txt", "z.txt"]);
        assert!(matches!(
            tree.entries[0].entry_type,
            EntryType::Directory { .. }
        ));
        assert!(matches!(
            tree.entries[1].entry_type,
            EntryType::Directory { .. }
        ));
        assert!(matches!(tree.entries[2].entry_type, EntryType::File { .. }));
        assert!(matches!(tree.entries[3].entry_type, EntryType::File { .. }));
    }

    #[test]
    fn expand_all_recurses_into_nested_directories() {
        let tmp = tmpdir();
        std::fs::create_dir_all(tmp.path().join("a/b/c")).unwrap();
        std::fs::File::create(tmp.path().join("a/b/file.txt")).unwrap();

        let mut tree = FileTree::new(tmp.path());
        tree.expand_all();
        let flat = tree.flatten_entries();
        assert!(flat.iter().any(|e| e.name == "file.txt"));
        assert!(flat.iter().any(|e| e.name == "c"));
    }

    #[test]
    fn toggle_collapse_preserves_children() {
        let tmp = tmpdir();
        std::fs::create_dir_all(tmp.path().join("a/b")).unwrap();
        let mut tree = FileTree::new(tmp.path());
        tree.toggle_expand(0);
        assert!(tree.entries[0].expanded);
        assert!(!tree.entries[0].children.is_empty());

        tree.toggle_expand(0);
        assert!(!tree.entries[0].expanded);
        assert!(!tree.entries[0].children.is_empty());

        // Re-expanding should not need to reload because children are cached.
        tree.toggle_expand(0);
        assert!(tree.entries[0].expanded);
    }

    #[test]
    fn selected_and_selected_mut_after_navigation() {
        let tmp = tmpdir();
        std::fs::create_dir_all(tmp.path().join("a")).unwrap();
        std::fs::File::create(tmp.path().join("a/file.txt")).unwrap();
        let mut tree = FileTree::new(tmp.path());
        tree.toggle_expand(0);
        tree.move_down();
        assert_eq!(tree.selected().map(|e| e.name.as_str()), Some("file.txt"));
        {
            let e = tree.selected_mut().unwrap();
            e.diagnostics.push(1);
        }
        assert_eq!(tree.flatten_entries()[1].diagnostics, &[1]);
    }

    #[test]
    fn selected_out_of_bounds_returns_none() {
        let tmp = tmpdir();
        std::fs::File::create(tmp.path().join("x.txt")).unwrap();
        let mut tree = FileTree::new(tmp.path());
        tree.selected_index = 100;
        assert!(tree.selected().is_none());
        assert!(tree.selected_mut().is_none());
    }

    #[test]
    fn move_down_clamps_at_end_of_list() {
        let tmp = tmpdir();
        std::fs::File::create(tmp.path().join("a.txt")).unwrap();
        std::fs::File::create(tmp.path().join("b.txt")).unwrap();
        let mut tree = FileTree::new(tmp.path());
        tree.selected_index = 1;
        tree.move_down();
        assert_eq!(tree.selected_index, 1);
    }

    #[test]
    fn move_to_parent_finds_parent_entry() {
        let tmp = tmpdir();
        std::fs::create_dir_all(tmp.path().join("a")).unwrap();
        std::fs::File::create(tmp.path().join("a/file.txt")).unwrap();
        let mut tree = FileTree::new(tmp.path());
        tree.toggle_expand(0);
        tree.selected_index = 1;
        tree.move_to_parent();
        assert_eq!(tree.selected_index, 0);
    }
}
