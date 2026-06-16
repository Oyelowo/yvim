//! Project root detection by marker files/directories.

use std::path::{Path, PathBuf};

/// Default markers that indicate a project root.
pub const DEFAULT_MARKERS: &[&str] = &[
    ".git",
    ".hg",
    ".svn",
    "Cargo.toml",
    "package.json",
    "go.mod",
    "pyproject.toml",
    "setup.py",
    "setup.cfg",
    "requirements.txt",
    "Pipfile",
    "Gemfile",
    "composer.json",
    "CMakeLists.txt",
    "Makefile",
    ".project",
    ".idea",
    ".vscode",
    "build.gradle",
    "pom.xml",
    "stack.yaml",
    "cabal.project",
    "dune-project",
    "mix.exs",
    "rebar.config",
    "flake.nix",
    "shell.nix",
    ".cargo",
];

/// Detect the project root by walking upward from `start` looking for marker files.
///
/// If no marker is found before reaching the filesystem root, returns `None`.
/// If `start` itself contains a marker, returns `start`.
pub fn detect_root(start: impl AsRef<Path>, markers: &[&str]) -> Option<PathBuf> {
    let start = start.as_ref();
    let mut current = if start.is_file() {
        start.parent()?
    } else {
        start
    };

    loop {
        for marker in markers {
            let candidate = current.join(marker);
            if candidate.exists() {
                return Some(current.to_path_buf());
            }
        }

        match current.parent() {
            Some(parent) => current = parent,
            None => return None,
        }
    }
}

/// Detect the project root using the default set of markers.
pub fn detect_root_default(start: impl AsRef<Path>) -> Option<PathBuf> {
    detect_root(start, DEFAULT_MARKERS)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;
    use tempfile::TempDir;

    #[test]
    fn test_detects_git() {
        let tmp = TempDir::new().unwrap();
        let git_dir = tmp.path().join(".git");
        fs::create_dir(&git_dir).unwrap();

        let sub = tmp.path().join("src").join("nested");
        fs::create_dir_all(&sub).unwrap();

        let root = detect_root_default(&sub).unwrap();
        assert_eq!(root, tmp.path());
    }

    #[test]
    fn test_detects_cargo_toml() {
        let tmp = TempDir::new().unwrap();
        fs::write(tmp.path().join("Cargo.toml"), "").unwrap();

        let root = detect_root_default(tmp.path()).unwrap();
        assert_eq!(root, tmp.path());
    }

    #[test]
    fn test_no_marker() {
        let tmp = TempDir::new().unwrap();
        let sub = tmp.path().join("a").join("b");
        fs::create_dir_all(&sub).unwrap();
        assert!(detect_root_default(&sub).is_none());
    }

    #[test]
    fn test_from_file() {
        let tmp = TempDir::new().unwrap();
        fs::create_dir(tmp.path().join(".git")).unwrap();
        let file = tmp.path().join("main.rs");
        fs::write(&file, "").unwrap();
        let root = detect_root_default(&file).unwrap();
        assert_eq!(root, tmp.path());
    }

    #[test]
    fn test_empty_markers_returns_none() {
        let tmp = tempfile::TempDir::new().unwrap();
        fs::write(tmp.path().join("Cargo.toml"), "").unwrap();
        assert!(detect_root(tmp.path(), &[]).is_none());
    }

    #[test]
    fn test_custom_markers() {
        let tmp = tempfile::TempDir::new().unwrap();
        fs::write(tmp.path().join("custom.marker"), "").unwrap();
        let root = detect_root(tmp.path(), &["custom.marker"]).unwrap();
        assert_eq!(root, tmp.path());
    }

    #[test]
    fn test_detects_from_nested_subdirectory() {
        let tmp = tempfile::TempDir::new().unwrap();
        fs::write(tmp.path().join("package.json"), "{}").unwrap();
        let deep = tmp.path().join("a").join("b").join("c");
        fs::create_dir_all(&deep).unwrap();
        let root = detect_root_default(&deep).unwrap();
        assert_eq!(root, tmp.path());
    }

    #[test]
    fn test_marker_directory() {
        let tmp = tempfile::TempDir::new().unwrap();
        fs::create_dir(tmp.path().join(".cargo")).unwrap();
        let root = detect_root_default(tmp.path()).unwrap();
        assert_eq!(root, tmp.path());
    }

    #[test]
    fn test_no_marker_in_empty_tree() {
        let tmp = tempfile::TempDir::new().unwrap();
        let sub = tmp.path().join("x").join("y");
        fs::create_dir_all(&sub).unwrap();
        assert!(detect_root_default(&sub).is_none());
    }

    #[test]
    fn test_starting_from_nonexistent_file_uses_parent() {
        let tmp = tempfile::TempDir::new().unwrap();
        fs::create_dir(tmp.path().join(".git")).unwrap();
        let missing = tmp.path().join("does").join("not").join("exist.rs");
        let root = detect_root_default(&missing).unwrap();
        assert_eq!(root, tmp.path());
    }
}
