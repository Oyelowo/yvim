use crate::Error;
use crate::diff::{hunks_to_signs, status_to_signs};
use crate::sign::GitSign;
use std::collections::HashMap;
use std::path::{Path, PathBuf};

/// Per-buffer cache of git signs.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct GitSignsState {
    cache: HashMap<PathBuf, Vec<GitSign>>,
}

impl GitSignsState {
    /// Create an empty state.
    pub fn new() -> Self {
        Self::default()
    }

    /// Insert signs for a buffer directly (useful for testing).
    pub fn insert(&mut self, path: PathBuf, signs: Vec<GitSign>) {
        self.cache.insert(path, signs);
    }

    /// Update signs for the buffer at `path`.
    ///
    /// Discovers the repository from the path and computes line-level diffs.
    pub async fn update_for_buffer(&mut self, path: &Path) -> Result<(), Error> {
        let repo = yvim_git::Repo::discover(path).await?;
        let file_statuses = repo.status().await?;
        let mut signs = Vec::new();

        // Convert the buffer path to a repo-relative path for comparison with
        // git status entries, which are always relative to the repo root.
        let rel_path = path.strip_prefix(&repo.root).unwrap_or(path);
        for file_status in &file_statuses {
            if file_status.path == rel_path {
                match file_status.status {
                    yvim_git::Status::Untracked => {
                        let count = std::fs::read_to_string(path)?.lines().count();
                        signs.extend(status_to_signs(file_status.status, count));
                    }
                    _ => {
                        let hunks = repo.diff(path).await?;
                        signs.extend(hunks_to_signs(&hunks));
                    }
                }
            }
        }
        self.cache.insert(path.to_path_buf(), signs);
        Ok(())
    }

    /// Get all signs for a given one-based line number across all buffers.
    pub fn signs_for_line(&self, line: usize) -> Vec<GitSign> {
        self.cache
            .values()
            .flat_map(|v| v.iter().filter(|s| s.line == line).copied())
            .collect()
    }

    /// Get signs for a specific buffer path.
    pub fn signs_for_buffer(&self, path: &Path) -> Vec<GitSign> {
        self.cache.get(path).cloned().unwrap_or_default()
    }

    /// Clear all cached signs.
    pub fn clear(&mut self) {
        self.cache.clear();
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::SignType;
    use quickcheck::quickcheck;
    use std::path::Path;

    fn sign(line: usize, sign_type: SignType, priority: i32) -> GitSign {
        GitSign {
            line,
            sign_type,
            priority,
        }
    }

    #[test]
    fn test_new_is_empty() {
        let state = GitSignsState::new();
        assert!(state.signs_for_buffer(Path::new("foo.rs")).is_empty());
        assert!(state.signs_for_line(1).is_empty());
    }

    #[test]
    fn test_insert_and_retrieve() {
        let mut state = GitSignsState::new();
        let path = PathBuf::from("src/main.rs");
        let signs = vec![sign(1, SignType::Add, 5), sign(3, SignType::Change, 5)];
        state.insert(path.clone(), signs.clone());
        assert_eq!(state.signs_for_buffer(&path), signs);
    }

    #[test]
    fn test_signs_for_line_across_buffers() {
        let mut state = GitSignsState::new();
        state.insert(PathBuf::from("a.rs"), vec![sign(2, SignType::Add, 5)]);
        state.insert(PathBuf::from("b.rs"), vec![sign(2, SignType::Change, 5)]);
        state.insert(PathBuf::from("c.rs"), vec![sign(3, SignType::Delete, 10)]);
        let found = state.signs_for_line(2);
        assert_eq!(found.len(), 2);
        assert!(found.iter().any(|s| s.sign_type == SignType::Add));
        assert!(found.iter().any(|s| s.sign_type == SignType::Change));
    }

    #[test]
    fn test_signs_for_line_no_match() {
        let mut state = GitSignsState::new();
        state.insert(PathBuf::from("a.rs"), vec![sign(5, SignType::Add, 5)]);
        assert!(state.signs_for_line(1).is_empty());
    }

    #[test]
    fn test_signs_for_buffer_unknown_path() {
        let state = GitSignsState::new();
        assert!(state.signs_for_buffer(Path::new("missing.rs")).is_empty());
    }

    #[test]
    fn test_insert_overwrites() {
        let mut state = GitSignsState::new();
        let path = PathBuf::from("x.rs");
        state.insert(path.clone(), vec![sign(1, SignType::Add, 5)]);
        state.insert(path.clone(), vec![sign(2, SignType::Delete, 10)]);
        assert_eq!(state.signs_for_buffer(&path).len(), 1);
        assert_eq!(state.signs_for_buffer(&path)[0].sign_type, SignType::Delete);
    }

    #[test]
    fn test_clear() {
        let mut state = GitSignsState::new();
        state.insert(PathBuf::from("a.rs"), vec![sign(1, SignType::Add, 5)]);
        state.clear();
        assert!(state.signs_for_buffer(Path::new("a.rs")).is_empty());
        assert!(state.signs_for_line(1).is_empty());
    }

    #[test]
    fn test_clone_preserves_data() {
        let mut state = GitSignsState::new();
        state.insert(PathBuf::from("a.rs"), vec![sign(1, SignType::Add, 5)]);
        let cloned = state.clone();
        assert_eq!(state, cloned);
    }

    // Property: signs_for_line returns exactly the signs whose line matches.
    #[test]
    fn prop_signs_for_line_filters_by_line() {
        fn prop(signs: Vec<GitSign>, line: usize) -> bool {
            let mut state = GitSignsState::new();
            state.insert(PathBuf::from("test.rs"), signs.clone());
            let found = state.signs_for_line(line);
            found.iter().all(|s| s.line == line)
                && found.len() == signs.iter().filter(|s| s.line == line).count()
        }
        quickcheck(prop as fn(Vec<GitSign>, usize) -> bool);
    }

    // Property: signs_for_buffer returns the exact vector that was inserted.
    #[test]
    fn prop_signs_for_buffer_returns_inserted() {
        fn prop(signs: Vec<GitSign>) -> bool {
            let mut state = GitSignsState::new();
            let path = PathBuf::from("test.rs");
            state.insert(path.clone(), signs.clone());
            state.signs_for_buffer(&path) == signs
        }
        quickcheck(prop as fn(Vec<GitSign>) -> bool);
    }

    async fn run_git(dir: &Path, args: &[&str]) {
        let output = tokio::process::Command::new("git")
            .current_dir(dir)
            .args(args)
            .output()
            .await
            .expect("git command failed");
        assert!(
            output.status.success(),
            "git {} failed: {}",
            args.join(" "),
            String::from_utf8_lossy(&output.stderr)
        );
    }

    async fn init_repo(dir: &Path) {
        run_git(dir, &["init", "-b", "main"]).await;
        run_git(dir, &["config", "user.email", "test@example.com"]).await;
        run_git(dir, &["config", "user.name", "Test User"]).await;
    }

    #[test]
    fn test_update_for_buffer_untracked_file() {
        let rt = tokio::runtime::Runtime::new().unwrap();
        rt.block_on(async {
            let dir = tempfile::tempdir().unwrap();
            let path = dir.path().canonicalize().unwrap();
            init_repo(&path).await;

            let file_path = path.join("untracked.txt");
            tokio::fs::write(&file_path, "a\nb\nc\n").await.unwrap();

            let mut state = GitSignsState::new();
            state.update_for_buffer(&file_path).await.unwrap();

            let signs = state.signs_for_buffer(&file_path);
            assert_eq!(signs.len(), 3);
            assert!(signs.iter().all(|s| s.sign_type == SignType::Untracked));
            assert!(signs.iter().enumerate().all(|(i, s)| s.line == i + 1));
        });
    }

    #[test]
    fn test_update_for_buffer_empty_untracked_file() {
        let rt = tokio::runtime::Runtime::new().unwrap();
        rt.block_on(async {
            let dir = tempfile::tempdir().unwrap();
            let path = dir.path().canonicalize().unwrap();
            init_repo(&path).await;

            let file_path = path.join("empty.txt");
            tokio::fs::write(&file_path, "").await.unwrap();

            let mut state = GitSignsState::new();
            state.update_for_buffer(&file_path).await.unwrap();

            assert!(state.signs_for_buffer(&file_path).is_empty());
        });
    }

    #[test]
    fn test_update_for_buffer_modified_file() {
        let rt = tokio::runtime::Runtime::new().unwrap();
        rt.block_on(async {
            let dir = tempfile::tempdir().unwrap();
            let path = dir.path().canonicalize().unwrap();
            init_repo(&path).await;

            let file_path = path.join("tracked.txt");
            tokio::fs::write(&file_path, "line1\nline2\nline3\n")
                .await
                .unwrap();
            run_git(&path, &["add", "tracked.txt"]).await;
            run_git(&path, &["commit", "-m", "initial"]).await;

            tokio::fs::write(&file_path, "line1\nmodified\nnew\nline3\n")
                .await
                .unwrap();

            let mut state = GitSignsState::new();
            state.update_for_buffer(&file_path).await.unwrap();

            let signs = state.signs_for_buffer(&file_path);
            assert!(!signs.is_empty());
            assert!(signs.iter().any(|s| s.sign_type == SignType::Change));
            assert!(signs.iter().any(|s| s.line == 2));
            assert!(signs.iter().any(|s| s.line == 3));
        });
    }

    #[test]
    fn test_update_for_buffer_deleted_file() {
        let rt = tokio::runtime::Runtime::new().unwrap();
        rt.block_on(async {
            let dir = tempfile::tempdir().unwrap();
            let path = dir.path().canonicalize().unwrap();
            init_repo(&path).await;

            let file_path = path.join("tracked.txt");
            tokio::fs::write(&file_path, "line1\nline2\n")
                .await
                .unwrap();
            run_git(&path, &["add", "tracked.txt"]).await;
            run_git(&path, &["commit", "-m", "initial"]).await;

            tokio::fs::remove_file(&file_path).await.unwrap();

            let mut state = GitSignsState::new();
            state.update_for_buffer(&file_path).await.unwrap();

            let signs = state.signs_for_buffer(&file_path);
            assert_eq!(signs.len(), 1);
            assert_eq!(signs[0].sign_type, SignType::TopDelete);
            assert_eq!(signs[0].line, 1);
        });
    }

    #[test]
    fn test_update_for_buffer_outside_repo() {
        let rt = tokio::runtime::Runtime::new().unwrap();
        rt.block_on(async {
            let dir = tempfile::tempdir().unwrap();
            let file_path = dir.path().join("orphan.txt");
            tokio::fs::write(&file_path, "hello").await.unwrap();

            let mut state = GitSignsState::new();
            let result = state.update_for_buffer(&file_path).await;
            assert!(result.is_err(), "expected error for path outside repo");
        });
    }
}
