//! yvim_project — Project/workspace detection and file discovery.
//!
//! Detects project roots by marker files, finds files recursively,
//! respects `.gitignore`, and provides project-relative path utilities.
//!
//! # Example
//!
//! ```
//! use yvim_project::Project;
//! use std::path::Path;
//!
//! // Detect from current directory or a specific path
//! if let Some(project) = Project::detect(Path::new(".")) {
//!     println!("root: {}", project.root.display());
//!     let files = project.find_files().unwrap();
//!     println!("found {} files", files.len());
//! }
//! ```

#![warn(missing_docs)]

pub mod detector;
pub mod error;
pub mod finder;
pub mod ignore;
pub mod options;

pub use detector::{DEFAULT_MARKERS, detect_root, detect_root_default};
pub use error::{Error, Result};
pub use finder::{find_files, find_source_files};
pub use ignore::{Gitignore, IgnoreSet};
pub use options::{FindOptions, SOURCE_EXTENSIONS};

use std::path::{Path, PathBuf};

/// A detected project with a known root directory.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Project {
    /// Absolute path to the project root.
    pub root: PathBuf,
}

impl Project {
    /// Detect a project root starting from `path` using the default markers.
    ///
    /// Returns `None` if no marker is found.
    #[must_use]
    pub fn detect(path: impl AsRef<Path>) -> Option<Self> {
        let root = detect_root_default(path)?;
        Some(Self { root })
    }

    /// Detect a project root using custom markers.
    ///
    /// Returns `None` if no marker is found.
    #[must_use]
    pub fn detect_with_markers(path: impl AsRef<Path>, markers: &[&str]) -> Option<Self> {
        let root = detect_root(path, markers)?;
        Some(Self { root })
    }

    /// Find all files under the project root.
    ///
    /// Respects `.gitignore` by default.
    ///
    /// # Errors
    ///
    /// Returns [`Error::Io`] if the filesystem cannot be traversed.
    pub fn find_files(&self) -> Result<Vec<PathBuf>> {
        finder::find_files(&self.root, &FindOptions::default())
    }

    /// Find all source files under the project root.
    ///
    /// # Errors
    ///
    /// Returns [`Error::Io`] if the filesystem cannot be traversed.
    pub fn source_files(&self) -> Result<Vec<PathBuf>> {
        finder::find_source_files(&self.root, true)
    }

    /// Get the project-relative path for an absolute or relative path.
    ///
    /// Returns `None` if the path is outside the project root.
    #[must_use]
    pub fn relative_path(&self, path: impl AsRef<Path>) -> Option<PathBuf> {
        let path = path.as_ref();
        let abs = if path.is_absolute() {
            path.to_path_buf()
        } else {
            self.root.join(path)
        };
        let normalized = normalize_path(&abs);
        normalized
            .strip_prefix(&self.root)
            .ok()
            .map(Path::to_path_buf)
    }

    /// Check whether a path lies inside the project root.
    #[must_use]
    pub fn contains(&self, path: impl AsRef<Path>) -> bool {
        let path = path.as_ref();
        let abs = if path.is_absolute() {
            path.to_path_buf()
        } else {
            self.root.join(path)
        };
        let normalized = normalize_path(&abs);
        normalized.starts_with(&self.root)
    }

    /// Join a relative path with the project root.
    #[must_use]
    pub fn join(&self, path: impl AsRef<Path>) -> PathBuf {
        self.root.join(path)
    }
}

/// Lexically normalize a path by resolving `.` and `..` components.
///
/// This does not touch the filesystem (so symlinks are not resolved), but it
/// is sufficient to detect paths that try to escape a prefix using `..`.
fn normalize_path(path: &Path) -> PathBuf {
    use std::path::Component;
    let mut normalized = PathBuf::new();
    let mut has_root = false;

    for component in path.components() {
        match component {
            Component::Prefix(_) | Component::RootDir => {
                normalized = PathBuf::new();
                normalized.push(component.as_os_str());
                has_root = true;
            }
            Component::CurDir => {}
            Component::ParentDir => {
                if !normalized.pop() && !has_root {
                    normalized.push("..");
                }
            }
            Component::Normal(c) => normalized.push(c),
        }
    }

    normalized
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;
    use tempfile::TempDir;

    #[test]
    fn test_project_detect() {
        let tmp = TempDir::new().unwrap();
        fs::create_dir(tmp.path().join(".git")).unwrap();
        let project = Project::detect(tmp.path()).unwrap();
        assert_eq!(project.root, tmp.path());
    }

    #[test]
    fn test_relative_path() {
        let tmp = TempDir::new().unwrap();
        fs::create_dir(tmp.path().join(".git")).unwrap();
        let project = Project::detect(tmp.path()).unwrap();

        assert_eq!(
            project.relative_path(tmp.path().join("src/main.rs")),
            Some(PathBuf::from("src/main.rs"))
        );
        assert_eq!(
            project.relative_path("src/main.rs"),
            Some(PathBuf::from("src/main.rs"))
        );
    }

    #[test]
    fn test_contains() {
        let tmp = TempDir::new().unwrap();
        fs::create_dir(tmp.path().join(".git")).unwrap();
        let project = Project::detect(tmp.path()).unwrap();

        assert!(project.contains("src/main.rs"));
        assert!(project.contains(tmp.path().join("src/main.rs")));
        assert!(!project.contains("/etc/passwd"));
    }

    #[test]
    fn test_join() {
        let tmp = TempDir::new().unwrap();
        fs::create_dir(tmp.path().join(".git")).unwrap();
        let project = Project::detect(tmp.path()).unwrap();
        assert_eq!(project.join("Cargo.toml"), tmp.path().join("Cargo.toml"));
    }

    #[test]
    fn test_find_files_integration() -> Result<()> {
        let tmp = TempDir::new().unwrap();
        fs::create_dir(tmp.path().join(".git")).unwrap();
        fs::create_dir(tmp.path().join("src")).unwrap();
        fs::write(tmp.path().join("src/lib.rs"), "").unwrap();
        fs::write(tmp.path().join("Cargo.toml"), "").unwrap();

        let project = Project::detect(tmp.path()).unwrap();
        let files = project.find_files()?;
        let names: Vec<_> = files
            .iter()
            .map(|p| p.file_name().unwrap().to_string_lossy().into_owned())
            .collect();
        assert!(names.contains(&"lib.rs".into()));
        assert!(names.contains(&"Cargo.toml".into()));
        Ok(())
    }

    #[test]
    fn test_detect_with_markers() {
        let tmp = TempDir::new().unwrap();
        fs::write(tmp.path().join("custom.txt"), "").unwrap();
        let project = Project::detect_with_markers(tmp.path(), &["custom.txt"]).unwrap();
        assert_eq!(project.root, tmp.path());
    }

    #[test]
    fn test_detect_with_markers_missing() {
        let tmp = TempDir::new().unwrap();
        assert!(Project::detect_with_markers(tmp.path(), &["missing.marker"]).is_none());
    }

    #[test]
    fn test_relative_path_root_itself() {
        let tmp = TempDir::new().unwrap();
        fs::create_dir(tmp.path().join(".git")).unwrap();
        let project = Project::detect(tmp.path()).unwrap();
        assert_eq!(project.relative_path(tmp.path()), Some(PathBuf::from("")));
    }

    #[test]
    fn test_relative_path_outside_root() {
        let tmp = TempDir::new().unwrap();
        fs::create_dir(tmp.path().join(".git")).unwrap();
        let project = Project::detect(tmp.path()).unwrap();
        assert!(project.relative_path("/etc/passwd").is_none());
    }

    #[test]
    fn test_relative_path_dotdot_outside() {
        let tmp = TempDir::new().unwrap();
        fs::create_dir(tmp.path().join(".git")).unwrap();
        let project = Project::detect(tmp.path()).unwrap();
        assert!(project.relative_path("../outside.txt").is_none());
    }

    #[test]
    fn test_contains_root_itself() {
        let tmp = TempDir::new().unwrap();
        fs::create_dir(tmp.path().join(".git")).unwrap();
        let project = Project::detect(tmp.path()).unwrap();
        assert!(project.contains(tmp.path()));
    }

    #[test]
    fn test_contains_outside_root() {
        let tmp = TempDir::new().unwrap();
        fs::create_dir(tmp.path().join(".git")).unwrap();
        let project = Project::detect(tmp.path()).unwrap();
        assert!(!project.contains("/etc/passwd"));
    }

    #[test]
    fn test_contains_dotdot_outside() {
        let tmp = TempDir::new().unwrap();
        fs::create_dir(tmp.path().join(".git")).unwrap();
        let project = Project::detect(tmp.path()).unwrap();
        assert!(!project.contains("../outside.txt"));
    }

    #[test]
    fn test_contains_sibling_directory() {
        let tmp = TempDir::new().unwrap();
        fs::create_dir(tmp.path().join(".git")).unwrap();
        let project = Project::detect(tmp.path()).unwrap();

        let sibling = format!("{}-sibling", tmp.path().to_string_lossy());
        fs::create_dir(&sibling).unwrap();
        assert!(!project.contains(&sibling));
    }

    #[test]
    fn test_join_empty_path() {
        let tmp = TempDir::new().unwrap();
        fs::create_dir(tmp.path().join(".git")).unwrap();
        let project = Project::detect(tmp.path()).unwrap();
        assert_eq!(project.join(""), tmp.path());
    }

    #[test]
    fn test_source_files() -> Result<()> {
        let tmp = TempDir::new().unwrap();
        fs::create_dir(tmp.path().join(".git")).unwrap();
        fs::write(tmp.path().join("main.rs"), "").unwrap();
        fs::write(tmp.path().join("readme.md"), "").unwrap();
        fs::write(tmp.path().join("binary"), "").unwrap();

        let project = Project::detect(tmp.path()).unwrap();
        let files = project.source_files()?;
        let names: std::collections::HashSet<_> = files
            .iter()
            .map(|p| p.file_name().unwrap().to_string_lossy().into_owned())
            .collect();
        assert!(names.contains("main.rs"));
        assert!(names.contains("readme.md"));
        assert!(!names.contains("binary"));
        Ok(())
    }

    #[test]
    fn test_find_files_with_nested_gitignore() -> Result<()> {
        let tmp = TempDir::new().unwrap();
        fs::create_dir(tmp.path().join(".git")).unwrap();
        fs::create_dir(tmp.path().join("sub")).unwrap();
        fs::write(tmp.path().join(".gitignore"), "*.log\n").unwrap();
        fs::write(tmp.path().join("sub/.gitignore"), "!keep.log\n").unwrap();
        fs::write(tmp.path().join("a.log"), "").unwrap();
        fs::write(tmp.path().join("sub/b.log"), "").unwrap();
        fs::write(tmp.path().join("sub/keep.log"), "").unwrap();

        let project = Project::detect(tmp.path()).unwrap();
        let files = project.find_files()?;
        let names: Vec<_> = files
            .iter()
            .map(|p| p.file_name().unwrap().to_string_lossy().into_owned())
            .collect();
        assert!(!names.contains(&"a.log".into()));
        assert!(!names.contains(&"b.log".into()));
        assert!(names.contains(&"keep.log".into()));
        Ok(())
    }

    // ------------------------------------------------------------------
    // Property tests
    // ------------------------------------------------------------------

    use quickcheck::{Arbitrary, Gen};

    /// A path component guaranteed to be non-empty and free of separators.
    #[derive(Debug, Clone)]
    struct Component(String);

    impl Arbitrary for Component {
        fn arbitrary(g: &mut Gen) -> Self {
            let len = usize::arbitrary(g).rem_euclid(8) + 1;
            let alphabet: Vec<char> = "abcdefghijklmnopqrstuvwxyz0123456789-_".chars().collect();
            let s: String = (0..len)
                .map(|_| {
                    let idx = usize::arbitrary(g).rem_euclid(alphabet.len());
                    alphabet[idx]
                })
                .collect();
            Self(s)
        }
    }

    quickcheck::quickcheck! {
        fn relative_path_round_trip(components: Vec<Component>) -> bool {
            let project = Project { root: PathBuf::from("/project") };
            let rel: PathBuf = components.iter().map(|c| c.0.as_str()).collect();
            let abs = project.join(&rel);
            project.relative_path(&abs) == Some(rel)
        }

        fn contains_child_paths(components: Vec<Component>) -> bool {
            let project = Project { root: PathBuf::from("/project") };
            let rel: PathBuf = components.iter().map(|c| c.0.as_str()).collect();
            let abs = project.join(&rel);
            project.contains(&abs)
        }

        fn does_not_contain_outside_paths(components: Vec<Component>) -> bool {
            let project = Project { root: PathBuf::from("/project") };
            let rel: PathBuf = components.iter().map(|c| c.0.as_str()).collect();
            let outside = PathBuf::from("/other").join(&rel);
            !project.contains(&outside)
        }
    }
}
