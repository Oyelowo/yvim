//! Async file read/write utilities.

use crate::{IoError, Result};
use std::path::Path;
use tracing::{debug, instrument};

/// Asynchronously read the entire contents of a file into a string.
///
/// # Errors
///
/// Returns an error if the file does not exist, is not readable, or contains
/// invalid UTF-8.
#[instrument]
pub async fn async_read_file(path: impl AsRef<Path> + std::fmt::Debug) -> Result<String> {
    let path = path.as_ref();
    debug!("reading file: {}", path.display());

    let contents = tokio::fs::read_to_string(path)
        .await
        .map_err(|e| map_io_error(e, path))?;

    Ok(contents)
}

/// Asynchronously write contents to a file, truncating it if it exists.
///
/// The parent directory must already exist.
///
/// # Errors
///
/// Returns an error if the path is invalid or the write fails.
#[instrument]
pub async fn async_write_file(
    path: impl AsRef<Path> + std::fmt::Debug,
    contents: impl AsRef<[u8]> + std::fmt::Debug,
) -> Result<()> {
    let path = path.as_ref();
    debug!("writing file: {}", path.display());

    tokio::fs::write(path, contents)
        .await
        .map_err(|e| map_io_error(e, path))?;

    Ok(())
}

/// Map a [`std::io::Error`] to our [`IoError`] type.
fn map_io_error(err: std::io::Error, path: &Path) -> IoError {
    let path_str = path.display().to_string();
    match err.kind() {
        std::io::ErrorKind::NotFound => IoError::NotFound(path_str),
        std::io::ErrorKind::PermissionDenied => IoError::PermissionDenied(path_str),
        _ => IoError::Io(format!("{}: {}", path_str, err)),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use quickcheck::quickcheck;

    #[tokio::test]
    async fn test_async_read_file() {
        let tmp = tempfile::NamedTempFile::new().unwrap();
        tokio::fs::write(tmp.path(), "hello world").await.unwrap();

        let contents = async_read_file(tmp.path()).await.unwrap();
        assert_eq!(contents, "hello world");
    }

    #[tokio::test]
    async fn test_async_read_file_not_found() {
        let result = async_read_file("/nonexistent/file.txt").await;
        assert!(matches!(result, Err(IoError::NotFound(_))));
    }

    #[tokio::test]
    async fn test_async_write_file() {
        let tmp = tempfile::tempdir().unwrap();
        let path = tmp.path().join("test.txt");

        async_write_file(&path, "test data").await.unwrap();

        let contents = tokio::fs::read_to_string(&path).await.unwrap();
        assert_eq!(contents, "test data");
    }

    #[tokio::test]
    async fn test_async_write_file_overwrite() {
        let tmp = tempfile::NamedTempFile::new().unwrap();
        async_write_file(tmp.path(), "first").await.unwrap();
        async_write_file(tmp.path(), "second").await.unwrap();

        let contents = async_read_file(tmp.path()).await.unwrap();
        assert_eq!(contents, "second");
    }

    #[tokio::test]
    async fn test_async_read_file_empty() {
        let tmp = tempfile::NamedTempFile::new().unwrap();
        let contents = async_read_file(tmp.path()).await.unwrap();
        assert_eq!(contents, "");
    }

    #[tokio::test]
    async fn test_async_write_file_empty() {
        let tmp = tempfile::tempdir().unwrap();
        let path = tmp.path().join("empty.txt");

        async_write_file(&path, "").await.unwrap();

        let contents = async_read_file(&path).await.unwrap();
        assert_eq!(contents, "");
        let meta = tokio::fs::metadata(&path).await.unwrap();
        assert_eq!(meta.len(), 0);
    }

    #[tokio::test]
    async fn test_async_read_file_invalid_utf8() {
        let tmp = tempfile::NamedTempFile::new().unwrap();
        tokio::fs::write(tmp.path(), &[0xff, 0xfe]).await.unwrap();

        let result = async_read_file(tmp.path()).await;
        assert!(
            matches!(result, Err(IoError::Io(_))),
            "expected Io error for invalid UTF-8, got {:?}",
            result
        );
    }

    #[tokio::test]
    async fn test_async_write_file_missing_parent() {
        let tmp = tempfile::tempdir().unwrap();
        let path = tmp.path().join("missing").join("nested.txt");

        let result = async_write_file(&path, "data").await;
        assert!(
            matches!(result, Err(IoError::NotFound(_))),
            "expected NotFound when parent directory is missing, got {:?}",
            result
        );
    }

    #[tokio::test]
    async fn test_async_write_file_bytes_and_string() {
        let tmp = tempfile::tempdir().unwrap();
        let path = tmp.path().join("bytes.txt");

        async_write_file(&path, b"byte slice").await.unwrap();
        assert_eq!(async_read_file(&path).await.unwrap(), "byte slice");

        async_write_file(&path, String::from("owned string"))
            .await
            .unwrap();
        assert_eq!(async_read_file(&path).await.unwrap(), "owned string");
    }

    #[tokio::test]
    async fn test_async_read_write_roundtrip() {
        let tmp = tempfile::tempdir().unwrap();
        let path = tmp.path().join("roundtrip.txt");

        async_write_file(&path, "hello").await.unwrap();
        let contents = async_read_file(&path).await.unwrap();
        assert_eq!(contents, "hello");
    }

    quickcheck! {
        fn prop_write_then_read_roundtrips_utf8(content: String) -> bool {
            let runtime = tokio::runtime::Runtime::new().unwrap();
            runtime.block_on(async {
                let tmp = tempfile::tempdir().unwrap();
                let path = tmp.path().join("roundtrip.txt");

                async_write_file(&path, &content).await.unwrap();
                let read_back = async_read_file(&path).await.unwrap();
                read_back == content
            })
        }
    }
}
