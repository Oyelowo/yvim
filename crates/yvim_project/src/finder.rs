//! File finding with `.gitignore` support.

use std::path::{Path, PathBuf};

use walkdir::WalkDir;

use crate::error::{Error, Result};
use crate::ignore::IgnoreSet;
use crate::options::{FindOptions, SOURCE_EXTENSIONS};

/// Find all files under `root` matching the given options.
///
/// # Errors
///
/// Returns [`Error::Io`] if a directory cannot be read.
pub fn find_files(root: impl AsRef<Path>, options: &FindOptions) -> Result<Vec<PathBuf>> {
    let root = root.as_ref();
    let mut ignores = IgnoreSet::new();
    let mut files = Vec::new();
    let mut walker = WalkDir::new(root)
        .follow_links(options.follow_links)
        .max_depth(options.max_depth.unwrap_or(usize::MAX))
        .into_iter();

    while let Some(entry) = walker.next() {
        let entry = entry.map_err(|e| {
            let path = e
                .path()
                .map(Path::to_path_buf)
                .unwrap_or_else(|| root.to_path_buf());
            Error::Io {
                path,
                source: e.into(),
            }
        })?;

        let path = entry.path();
        let metadata = entry.metadata().ok();
        let is_dir = entry.file_type().is_dir();
        let is_file = entry.file_type().is_file();
        let is_symlink = entry.file_type().is_symlink();

        // Skip symlinks to files when not following links; walkdir still yields
        // them as entries with neither is_file nor is_dir.
        if !options.follow_links && is_symlink {
            continue;
        }

        // Load gitignore when entering a directory.
        if options.respect_gitignore && is_dir {
            ignores.load_gitignore(path)?;
        }

        if is_dir {
            if options.respect_gitignore && ignores.is_ignored(path, true) {
                walker.skip_current_dir();
                continue;
            }
        } else if is_file {
            if options.respect_gitignore && ignores.is_ignored(path, false) {
                continue;
            }

            if !options.extensions.is_empty() {
                let ext = path.extension().and_then(|e| e.to_str()).unwrap_or("");
                if !options.extensions.contains(ext) {
                    continue;
                }
            }

            files.push(path.to_path_buf());
        } else if metadata.as_ref().is_some_and(|m| m.is_file()) {
            // Fallback for followed symlinks where the entry type is symlink
            // but the metadata points to a file.
            files.push(path.to_path_buf());
        }
    }

    Ok(files)
}

/// Find source files under `root`.
///
/// # Errors
///
/// Returns [`Error::Io`] if a directory cannot be traversed.
pub fn find_source_files(root: impl AsRef<Path>, respect_gitignore: bool) -> Result<Vec<PathBuf>> {
    let options = FindOptions {
        respect_gitignore,
        extensions: SOURCE_EXTENSIONS.iter().map(|s| s.to_string()).collect(),
        ..FindOptions::default()
    };
    find_files(root, &options)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;
    use std::os::unix::fs::symlink;
    use tempfile::TempDir;

    #[test]
    fn test_find_files_respects_gitignore() -> Result<()> {
        let tmp = TempDir::new().unwrap();
        let root = tmp.path();

        fs::create_dir(root.join("src")).unwrap();
        fs::write(root.join("src/main.rs"), "fn main() {}").unwrap();
        fs::write(root.join("src/lib.rs"), "").unwrap();
        fs::create_dir(root.join("target")).unwrap();
        fs::write(root.join("target/out"), "").unwrap();
        fs::write(root.join(".gitignore"), "target/\n").unwrap();

        let mut opts = FindOptions::default();
        opts.respect_gitignore = true;
        let files = find_files(root, &opts)?;

        let names: Vec<_> = files
            .iter()
            .map(|p| p.file_name().unwrap().to_string_lossy().into_owned())
            .collect();
        assert!(names.contains(&"main.rs".into()));
        assert!(names.contains(&"lib.rs".into()));
        assert!(!names.contains(&"out".into()));

        Ok(())
    }

    #[test]
    fn test_find_files_by_extension() -> Result<()> {
        let tmp = TempDir::new().unwrap();
        fs::write(tmp.path().join("a.rs"), "").unwrap();
        fs::write(tmp.path().join("b.py"), "").unwrap();
        fs::write(tmp.path().join("c.rs"), "").unwrap();

        let mut opts = FindOptions::default();
        opts.respect_gitignore = false;
        opts.extensions.insert("rs".into());
        let files = find_files(tmp.path(), &opts)?;

        assert_eq!(files.len(), 2);
        Ok(())
    }

    #[test]
    fn test_find_source_files() -> Result<()> {
        let tmp = TempDir::new().unwrap();
        fs::write(tmp.path().join("main.rs"), "").unwrap();
        fs::write(tmp.path().join("readme.md"), "").unwrap();
        fs::write(tmp.path().join("data.json"), "").unwrap();

        let files = find_source_files(tmp.path(), false)?;
        let names: std::collections::HashSet<_> = files
            .iter()
            .map(|p| p.file_name().unwrap().to_string_lossy().into_owned())
            .collect();
        assert!(names.contains("main.rs"));
        assert!(names.contains("readme.md"));
        assert!(names.contains("data.json"));
        Ok(())
    }

    #[test]
    fn test_find_files_skips_symlinks_by_default() -> Result<()> {
        let tmp = TempDir::new().unwrap();
        let root = tmp.path();

        fs::write(root.join("real.rs"), "").unwrap();
        symlink(root.join("real.rs"), root.join("link.rs")).unwrap();

        let mut opts = FindOptions::default();
        opts.respect_gitignore = false;
        opts.follow_links = false;
        let files = find_files(root, &opts)?;

        assert_eq!(files.len(), 1);
        assert!(files[0].ends_with("real.rs"));
        Ok(())
    }

    #[test]
    fn test_find_files_follows_symlinks_when_asked() -> Result<()> {
        let tmp = TempDir::new().unwrap();
        let root = tmp.path();

        fs::write(root.join("real.rs"), "").unwrap();
        symlink(root.join("real.rs"), root.join("link.rs")).unwrap();

        let mut opts = FindOptions::default();
        opts.respect_gitignore = false;
        opts.follow_links = true;
        let files = find_files(root, &opts)?;

        assert_eq!(files.len(), 2);
        Ok(())
    }

    #[test]
    fn test_find_files_max_depth() -> Result<()> {
        let tmp = TempDir::new().unwrap();
        let root = tmp.path();

        fs::write(root.join("a.rs"), "").unwrap();
        fs::create_dir(root.join("sub")).unwrap();
        fs::write(root.join("sub/b.rs"), "").unwrap();
        fs::create_dir(root.join("sub/nested")).unwrap();
        fs::write(root.join("sub/nested/c.rs"), "").unwrap();

        let mut opts = FindOptions::default();
        opts.respect_gitignore = false;
        opts.max_depth = Some(1);
        let files = find_files(root, &opts)?;
        let names: Vec<_> = file_names(&files);
        assert!(names.contains(&"a.rs".into()));
        assert!(!names.contains(&"b.rs".into()));
        assert!(!names.contains(&"c.rs".into()));

        opts.max_depth = Some(2);
        let files = find_files(root, &opts)?;
        let names: Vec<_> = file_names(&files);
        assert!(names.contains(&"a.rs".into()));
        assert!(names.contains(&"b.rs".into()));
        assert!(!names.contains(&"c.rs".into()));

        Ok(())
    }

    #[test]
    fn test_find_files_empty_extensions_returns_all() -> Result<()> {
        let tmp = TempDir::new().unwrap();
        fs::write(tmp.path().join("a.rs"), "").unwrap();
        fs::write(tmp.path().join("b.py"), "").unwrap();
        fs::write(tmp.path().join("noext"), "").unwrap();

        let mut opts = FindOptions::default();
        opts.respect_gitignore = false;
        // extensions already empty by default
        let files = find_files(tmp.path(), &opts)?;
        assert_eq!(files.len(), 3);
        Ok(())
    }

    #[test]
    fn test_find_files_empty_directory() -> Result<()> {
        let tmp = TempDir::new().unwrap();
        let files = find_files(tmp.path(), &FindOptions::default())?;
        assert!(files.is_empty());
        Ok(())
    }

    #[test]
    fn test_find_files_nonexistent_root_errors() {
        let missing = std::path::Path::new("/does/not/exist/yvim_project_test");
        let err = find_files(missing, &FindOptions::default()).unwrap_err();
        assert!(matches!(err, Error::Io { .. }));
    }

    #[test]
    fn test_find_files_includes_hidden_files() -> Result<()> {
        let tmp = TempDir::new().unwrap();
        fs::write(tmp.path().join(".hidden"), "").unwrap();
        fs::write(tmp.path().join("visible"), "").unwrap();

        let mut opts = FindOptions::default();
        opts.respect_gitignore = false;
        let files = find_files(tmp.path(), &opts)?;
        assert_eq!(files.len(), 2);
        Ok(())
    }

    #[test]
    fn test_find_files_disabled_gitignore_includes_ignored() -> Result<()> {
        let tmp = TempDir::new().unwrap();
        fs::write(tmp.path().join("keep.rs"), "").unwrap();
        fs::create_dir(tmp.path().join("target")).unwrap();
        fs::write(tmp.path().join("target/out"), "").unwrap();
        fs::write(tmp.path().join(".gitignore"), "target/\n").unwrap();

        let mut opts = FindOptions::default();
        opts.respect_gitignore = false;
        let files = find_files(tmp.path(), &opts)?;
        let names: Vec<_> = file_names(&files);
        assert!(names.contains(&"keep.rs".into()));
        assert!(names.contains(&"out".into()));
        Ok(())
    }

    #[test]
    fn test_find_source_files_respects_gitignore() -> Result<()> {
        let tmp = TempDir::new().unwrap();
        fs::write(tmp.path().join("main.rs"), "").unwrap();
        fs::write(tmp.path().join("readme.md"), "").unwrap();
        fs::create_dir(tmp.path().join("target")).unwrap();
        fs::write(tmp.path().join("target/out"), "").unwrap();
        fs::write(tmp.path().join(".gitignore"), "target/\n").unwrap();

        let files = find_source_files(tmp.path(), true)?;
        let names: std::collections::HashSet<_> = file_names(&files).into_iter().collect();
        assert!(names.contains("main.rs"));
        assert!(names.contains("readme.md"));
        assert!(!names.contains("out"));
        Ok(())
    }

    #[test]
    fn test_find_files_nested_gitignore_overrides_parent() -> Result<()> {
        let tmp = TempDir::new().unwrap();
        let root = tmp.path();

        fs::create_dir(root.join("sub")).unwrap();
        fs::write(root.join(".gitignore"), "*.log\n").unwrap();
        fs::write(root.join("sub/.gitignore"), "!keep.log\n").unwrap();
        fs::write(root.join("a.log"), "").unwrap();
        fs::write(root.join("sub/b.log"), "").unwrap();
        fs::write(root.join("sub/keep.log"), "").unwrap();

        let files = find_files(root, &FindOptions::default())?;
        let names: Vec<_> = file_names(&files);
        assert!(!names.contains(&"a.log".into()));
        assert!(!names.contains(&"b.log".into()));
        assert!(names.contains(&"keep.log".into()));
        Ok(())
    }

    fn file_names(files: &[PathBuf]) -> Vec<String> {
        files
            .iter()
            .map(|p| p.file_name().unwrap().to_string_lossy().into_owned())
            .collect()
    }
}
