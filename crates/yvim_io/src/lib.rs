//! `yvim_io` — Async I/O utilities for YVIM.
//!
//! Provides async file operations, a file watcher with pluggable backends,
//! and atomic temporary-file writes.

#![warn(missing_docs)]

pub mod error;
pub mod file;
pub mod temp;
pub mod watcher;

pub use error::{IoError, Result};
pub use file::{async_read_file, async_write_file};
pub use temp::TempFile;
pub use watcher::{FileWatcher, PollingWatcher, WatchEvent, WatcherBackend};

#[cfg(feature = "notify-watcher")]
pub use watcher::NotifyWatcher;

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn test_integration_read_write_temp() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("integration.txt");

        // Write via TempFile
        let tmp = TempFile::new(&path).await.unwrap();
        tmp.write("integration test").await.unwrap();
        tmp.commit().await.unwrap();

        // Read back
        let contents = async_read_file(&path).await.unwrap();
        assert_eq!(contents, "integration test");

        // Overwrite
        async_write_file(&path, "overwritten").await.unwrap();
        let contents = async_read_file(&path).await.unwrap();
        assert_eq!(contents, "overwritten");
    }
}
