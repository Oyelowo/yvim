//! Buffer file I/O helpers.

use std::io;
use std::path::{Path, PathBuf};

/// Detect the file encoding of raw bytes.
/// Currently only supports UTF-8 and UTF-8 with BOM.
#[must_use]
pub fn detect_encoding(bytes: &[u8]) -> &'static str {
    if bytes.starts_with(b"\xef\xbb\xbf") {
        "utf-8-bom"
    } else {
        "utf-8"
    }
}

/// Read a file to string, handling encoding.
pub fn read_file(path: impl AsRef<Path>) -> io::Result<(String, String)> {
    let bytes = std::fs::read(path)?;
    let encoding = detect_encoding(&bytes);
    let text = if encoding == "utf-8-bom" {
        String::from_utf8_lossy(&bytes[3..]).into_owned()
    } else {
        String::from_utf8_lossy(&bytes).into_owned()
    };
    Ok((text, encoding.to_string()))
}

/// Write a file with the given encoding.
pub fn write_file(path: impl AsRef<Path>, text: &str, encoding: &str) -> io::Result<()> {
    let bytes = if encoding == "utf-8-bom" {
        let mut b = vec![0xef, 0xbb, 0xbf];
        b.extend_from_slice(text.as_bytes());
        b
    } else {
        text.as_bytes().to_vec()
    };
    std::fs::write(path, bytes)
}

/// Extract a file name from a path for buffer naming.
#[must_use]
pub fn file_name_from_path(path: impl AsRef<Path>) -> String {
    path.as_ref()
        .file_name()
        .map(|n| n.to_string_lossy().to_string())
        .unwrap_or_else(|| "[No Name]".to_string())
}

/// Backup path for a file.
#[must_use]
pub fn backup_path(path: impl AsRef<Path>) -> PathBuf {
    let path = path.as_ref();
    let mut backup = path.as_os_str().to_os_string();
    backup.push("~");
    PathBuf::from(backup)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn detect_encoding_utf8_and_bom() {
        assert_eq!(detect_encoding(b"hello"), "utf-8");
        assert_eq!(detect_encoding(b"\xef\xbb\xbfhello"), "utf-8-bom");
        assert_eq!(detect_encoding(b""), "utf-8");
        assert_eq!(detect_encoding(b"\xef\xbb\xbf"), "utf-8-bom");
    }

    #[test]
    fn file_name_from_path_cases() {
        assert_eq!(file_name_from_path("/tmp/foo.rs"), "foo.rs");
        assert_eq!(file_name_from_path("foo.rs"), "foo.rs");
        assert_eq!(file_name_from_path("/"), "[No Name]");
        assert_eq!(file_name_from_path(""), "[No Name]");
    }

    #[test]
    fn backup_path_appends_tilde() {
        assert_eq!(backup_path("/tmp/foo.rs"), PathBuf::from("/tmp/foo.rs~"));
        assert_eq!(backup_path("foo.rs"), PathBuf::from("foo.rs~"));
    }

    #[test]
    fn read_write_file_roundtrip() -> io::Result<()> {
        let path = std::env::temp_dir().join(format!("yvim_io_rw_{}.txt", std::process::id()));
        write_file(&path, "hello\nworld", "utf-8")?;
        let (text, enc) = read_file(&path)?;
        assert_eq!(text, "hello\nworld");
        assert_eq!(enc, "utf-8");
        std::fs::remove_file(&path)?;
        Ok(())
    }

    #[test]
    fn write_file_utf8_bom() -> io::Result<()> {
        let path = std::env::temp_dir().join(format!("yvim_io_bom_{}.txt", std::process::id()));
        write_file(&path, "hello", "utf-8-bom")?;
        let bytes = std::fs::read(&path)?;
        assert_eq!(bytes, b"\xef\xbb\xbfhello");
        let (text, enc) = read_file(&path)?;
        assert_eq!(text, "hello");
        assert_eq!(enc, "utf-8-bom");
        std::fs::remove_file(&path)?;
        Ok(())
    }

    #[test]
    fn read_file_missing_returns_error() {
        let path = std::env::temp_dir().join(format!("yvim_io_missing_{}.txt", std::process::id()));
        assert!(read_file(&path).is_err());
    }

    #[test]
    fn detect_encoding_partial_bom_is_utf8() {
        // Partial BOM sequences must not be misdetected.
        assert_eq!(detect_encoding(b"\xef"), "utf-8");
        assert_eq!(detect_encoding(b"\xef\xbb"), "utf-8");
        assert_eq!(detect_encoding(b"\xef\xbb\xbf"), "utf-8-bom");
    }

    #[test]
    fn detect_encoding_with_invalid_utf8() {
        // Invalid UTF-8 bytes do not affect encoding detection.
        assert_eq!(detect_encoding(b"\xff\xfe"), "utf-8");
        assert_eq!(detect_encoding(b"\xef\xbb\xbf\xff\xfe"), "utf-8-bom");
    }

    #[test]
    fn file_name_from_path_various() {
        assert_eq!(file_name_from_path("relative/path/to/file.txt"), "file.txt");
        assert_eq!(file_name_from_path(".hidden"), ".hidden");
        assert_eq!(file_name_from_path("/a/b/"), "b");
        // ".." is a relative component, not a file name, so it falls back.
        assert_eq!(file_name_from_path(".."), "[No Name]");
    }

    #[test]
    fn backup_path_edge_cases() {
        assert_eq!(backup_path(""), PathBuf::from("~"));
        assert_eq!(backup_path("/"), PathBuf::from("/~"));
        assert_eq!(backup_path("foo"), PathBuf::from("foo~"));
    }

    #[test]
    fn read_write_file_empty() -> io::Result<()> {
        let path = std::env::temp_dir().join(format!("yvim_io_empty_{}.txt", std::process::id()));
        write_file(&path, "", "utf-8")?;
        let (text, enc) = read_file(&path)?;
        assert_eq!(text, "");
        assert_eq!(enc, "utf-8");
        std::fs::remove_file(&path)?;
        Ok(())
    }

    #[test]
    fn read_write_file_with_newlines() -> io::Result<()> {
        let path = std::env::temp_dir().join(format!("yvim_io_nl_{}.txt", std::process::id()));
        let content = "line1\r\nline2\nline3\r";
        write_file(&path, content, "utf-8")?;
        let (text, enc) = read_file(&path)?;
        assert_eq!(text, content);
        assert_eq!(enc, "utf-8");
        std::fs::remove_file(&path)?;
        Ok(())
    }

    #[test]
    fn write_file_unknown_encoding_writes_utf8_bytes() -> io::Result<()> {
        // Unknown encodings fall through to raw UTF-8 bytes.
        let path = std::env::temp_dir().join(format!("yvim_io_latin1_{}.txt", std::process::id()));
        write_file(&path, "hello", "latin1")?;
        let bytes = std::fs::read(&path)?;
        assert_eq!(bytes, b"hello");
        std::fs::remove_file(&path)?;
        Ok(())
    }

    #[test]
    fn read_file_invalid_utf8_replaces() -> io::Result<()> {
        let path = std::env::temp_dir().join(format!("yvim_io_invalid_{}.txt", std::process::id()));
        std::fs::write(&path, b"\x80\x81valid")?;
        let (text, enc) = read_file(&path)?;
        assert!(text.contains("valid"));
        assert_eq!(enc, "utf-8");
        std::fs::remove_file(&path)?;
        Ok(())
    }
}
