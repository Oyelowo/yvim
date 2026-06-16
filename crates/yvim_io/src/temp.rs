//! Temporary file utility for atomic writes.

use crate::{IoError, Result};
use std::path::{Path, PathBuf};
use tracing::{debug, instrument};

/// A temporary file that atomically replaces the target on commit.
///
/// # Example
///
/// ```no_run
/// use yvim_io::TempFile;
///
/// # async fn example() -> Result<(), Box<dyn std::error::Error>> {
/// let mut tmp = TempFile::new("/etc/config.toml").await?;
/// tmp.write("new config").await?;
/// tmp.commit().await?;
/// # Ok(())
/// # }
/// ```
#[derive(Debug)]
pub struct TempFile {
    target: PathBuf,
    temp: PathBuf,
}

impl TempFile {
    /// Create a new [`TempFile`] for the given target path.
    ///
    /// The temporary file is created in the same directory as the target
    /// with a `.tmp` suffix.
    #[instrument]
    pub async fn new(target: impl AsRef<Path> + std::fmt::Debug) -> Result<Self> {
        let target = target.as_ref();
        let parent = target
            .parent()
            .ok_or_else(|| IoError::InvalidPath(format!("no parent: {}", target.display())))?;
        let name = target
            .file_name()
            .ok_or_else(|| IoError::InvalidPath(format!("no file name: {}", target.display())))?
            .to_string_lossy();
        let temp = parent.join(format!(".{}.tmp", name));

        debug!("creating temp file: {}", temp.display());
        tokio::fs::write(&temp, b"").await.map_err(|e| {
            IoError::Io(format!(
                "failed to create temp file {}: {}",
                temp.display(),
                e
            ))
        })?;

        Ok(Self {
            target: target.to_path_buf(),
            temp,
        })
    }

    /// Write data to the temporary file.
    #[instrument(skip(data))]
    pub async fn write(&self, data: impl AsRef<[u8]>) -> Result<()> {
        tokio::fs::write(&self.temp, data)
            .await
            .map_err(|e| IoError::Io(format!("temp write failed: {}", e)))?;
        Ok(())
    }

    /// Atomically replace the target file with the temporary file.
    ///
    /// On Unix this uses `rename(2)` which is atomic within the same
    /// filesystem. If the target does not exist it is created.
    #[instrument]
    pub async fn commit(self) -> Result<()> {
        tokio::fs::rename(&self.temp, &self.target)
            .await
            .map_err(|e| IoError::Io(format!("commit failed: {}", e)))?;
        debug!("committed temp file to {}", self.target.display());
        Ok(())
    }

    /// Return the temporary file path.
    pub fn temp_path(&self) -> &Path {
        &self.temp
    }

    /// Return the target file path.
    pub fn target_path(&self) -> &Path {
        &self.target
    }

    /// Abort the temporary file, removing it if it exists.
    #[instrument]
    pub async fn abort(self) -> Result<()> {
        let _ = tokio::fs::remove_file(&self.temp).await;
        debug!("aborted temp file: {}", self.temp.display());
        Ok(())
    }
}

impl Drop for TempFile {
    fn drop(&mut self) {
        // Best-effort cleanup: if the temporary file was neither committed nor
        // explicitly aborted, remove it synchronously so we don't leak `.tmp`
        // files on unexpected drops.
        let _ = std::fs::remove_file(&self.temp);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use quickcheck::quickcheck;

    #[tokio::test]
    async fn test_temp_file_paths() {
        let dir = tempfile::tempdir().unwrap();
        let target = dir.path().join("target.txt");

        let tmp = TempFile::new(&target).await.unwrap();
        assert_eq!(tmp.target_path(), target);
        assert_eq!(
            tmp.temp_path(),
            dir.path().join(".target.txt.tmp"),
            "temp path should be hidden and suffixed"
        );
    }

    #[tokio::test]
    async fn test_temp_file_commit() {
        let dir = tempfile::tempdir().unwrap();
        let target = dir.path().join("target.txt");

        let tmp = TempFile::new(&target).await.unwrap();
        let temp_path = tmp.temp_path().to_path_buf();
        tmp.write("committed data").await.unwrap();
        tmp.commit().await.unwrap();

        let contents = tokio::fs::read_to_string(&target).await.unwrap();
        assert_eq!(contents, "committed data");
        assert!(
            !temp_path.exists(),
            "temp file should be removed after commit"
        );
    }

    #[tokio::test]
    async fn test_temp_file_abort() {
        let dir = tempfile::tempdir().unwrap();
        let target = dir.path().join("target.txt");

        let tmp = TempFile::new(&target).await.unwrap();
        tmp.write("discarded data").await.unwrap();
        let temp_path = tmp.temp_path().to_path_buf();
        tmp.abort().await.unwrap();

        assert!(!temp_path.exists());
        assert!(!target.exists());
    }

    #[tokio::test]
    async fn test_temp_file_abort_without_write() {
        let dir = tempfile::tempdir().unwrap();
        let target = dir.path().join("target.txt");

        let tmp = TempFile::new(&target).await.unwrap();
        let temp_path = tmp.temp_path().to_path_buf();
        tmp.abort().await.unwrap();

        assert!(!temp_path.exists());
    }

    #[tokio::test]
    async fn test_temp_file_drop_cleans_temp() {
        let dir = tempfile::tempdir().unwrap();
        let target = dir.path().join("target.txt");

        let temp_path = {
            let tmp = TempFile::new(&target).await.unwrap();
            tmp.write("orphaned").await.unwrap();
            tmp.temp_path().to_path_buf()
        };

        assert!(
            !temp_path.exists(),
            "dropping a TempFile should remove the temporary file"
        );
        assert!(!target.exists());
    }

    #[tokio::test]
    async fn test_temp_file_overwrite_target() {
        let dir = tempfile::tempdir().unwrap();
        let target = dir.path().join("target.txt");
        tokio::fs::write(&target, "old").await.unwrap();

        let tmp = TempFile::new(&target).await.unwrap();
        tmp.write("new").await.unwrap();
        tmp.commit().await.unwrap();

        let contents = tokio::fs::read_to_string(&target).await.unwrap();
        assert_eq!(contents, "new");
    }

    #[tokio::test]
    async fn test_temp_file_commit_without_write() {
        let dir = tempfile::tempdir().unwrap();
        let target = dir.path().join("target.txt");

        let tmp = TempFile::new(&target).await.unwrap();
        tmp.commit().await.unwrap();

        assert!(target.exists());
        let contents = tokio::fs::read_to_string(&target).await.unwrap();
        assert_eq!(contents, "");
    }

    #[tokio::test]
    async fn test_temp_file_write_empty() {
        let dir = tempfile::tempdir().unwrap();
        let target = dir.path().join("target.txt");

        let tmp = TempFile::new(&target).await.unwrap();
        tmp.write("").await.unwrap();
        tmp.commit().await.unwrap();

        let meta = tokio::fs::metadata(&target).await.unwrap();
        assert_eq!(meta.len(), 0);
    }

    #[tokio::test]
    async fn test_temp_file_write_overwrites_previous() {
        let dir = tempfile::tempdir().unwrap();
        let target = dir.path().join("target.txt");

        let tmp = TempFile::new(&target).await.unwrap();
        tmp.write("first").await.unwrap();
        tmp.write("second").await.unwrap();
        tmp.commit().await.unwrap();

        let contents = tokio::fs::read_to_string(&target).await.unwrap();
        assert_eq!(contents, "second");
    }

    #[tokio::test]
    async fn test_temp_file_invalid_path() {
        let result = TempFile::new("").await;
        assert!(matches!(result, Err(IoError::InvalidPath(_))));
    }

    #[tokio::test]
    async fn test_temp_file_root_path_invalid() {
        let result = TempFile::new("/").await;
        assert!(matches!(result, Err(IoError::InvalidPath(_))));
    }

    #[tokio::test]
    async fn test_temp_file_missing_parent_fails_new() {
        let dir = tempfile::tempdir().unwrap();
        let target = dir.path().join("missing").join("target.txt");

        let result = TempFile::new(&target).await;
        assert!(
            matches!(result, Err(IoError::Io(_))),
            "new() should fail when the target's parent directory does not exist"
        );
    }

    quickcheck! {
        fn prop_temp_file_commit_roundtrips(content: String) -> bool {
            let runtime = tokio::runtime::Runtime::new().unwrap();
            runtime.block_on(async {
                let dir = tempfile::tempdir().unwrap();
                let target = dir.path().join("target.txt");

                let tmp = TempFile::new(&target).await.unwrap();
                tmp.write(&content).await.unwrap();
                tmp.commit().await.unwrap();

                let read_back = tokio::fs::read_to_string(&target).await.unwrap();
                read_back == content
            })
        }
    }
}
