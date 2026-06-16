//! Core buffer struct.
//!
//! The implementation is split into focused submodules:
//!
//! - [`meta`](self::meta) — buffer identity and metadata.
//! - [`io`](self::io) — file loading, saving, and reloading.
//! - [`text`](self::text) — text editing operations.
//! - [`access`](self::access) — read-only inspection and iteration.

use std::fmt::{self, Display, Formatter};
use std::path::PathBuf;
use std::time::SystemTime;

use yvim_core::BufferType;

use crate::options::{BufferOptions, FileFormat};

pub mod access;
pub mod io;
pub mod meta;
pub mod text;

/// A single editor buffer backed by a rope.
///
/// # Warning: public fields
///
/// Several fields are public for historical reasons and to support callers
/// that mutate the rope directly (e.g. undo managers). Public access
/// bypasses the invariant helpers such as dirty tracking and path/name
/// consistency. New code should prefer the typed methods on this struct.
#[derive(Clone, Debug)]
pub struct Buffer {
    pub id: u64,
    pub rope: yvim_rope::Rope,
    pub path: Option<PathBuf>,
    pub dirty: bool,
    pub name: String,
    pub options: BufferOptions,
    pub encoding: String,
    pub fileformat: FileFormat,
    pub last_modified: Option<SystemTime>,
    pub buffer_type: BufferType,
}

impl Buffer {
    /// Create a new empty buffer of the given type.
    pub fn new_with_type(id: u64, buffer_type: BufferType) -> Self {
        Self {
            id,
            rope: yvim_rope::Rope::new(),
            path: None,
            dirty: false,
            name: "[No Name]".to_string(),
            options: BufferOptions::default(),
            encoding: "utf-8".to_string(),
            fileformat: FileFormat::Unix,
            last_modified: None,
            buffer_type,
        }
    }

    /// Create a new empty buffer.
    pub fn new(id: u64) -> Self {
        Self::new_with_type(id, BufferType::Normal)
    }
}

impl Display for Buffer {
    fn fmt(&self, f: &mut Formatter<'_>) -> fmt::Result {
        Display::fmt(&self.rope, f)
    }
}

#[cfg(test)]
mod tests {
    use std::path::Path;
    use std::sync::atomic::{AtomicUsize, Ordering};
    use std::time::SystemTime;

    use quickcheck::{TestResult, quickcheck};

    use super::*;

    static COUNTER: AtomicUsize = AtomicUsize::new(0);

    fn temp_path(prefix: &str) -> std::path::PathBuf {
        let n = COUNTER.fetch_add(1, Ordering::Relaxed);
        std::env::temp_dir().join(format!("{}_{}_{}", prefix, std::process::id(), n))
    }

    #[test]
    fn new_buffer_is_empty() {
        let buf = Buffer::new(1);
        assert!(buf.is_empty());
        assert_eq!(buf.len(), 0);
        assert_eq!(buf.line_count(), 1);
        assert_eq!(buf.to_text(), "");
        assert_eq!(format!("{buf}"), "");
    }

    #[test]
    fn insert_delete_and_text() {
        let mut buf = Buffer::new(1);
        buf.insert_str(0, "hello world");
        assert_eq!(buf.to_text(), "hello world");
        assert!(buf.is_dirty());

        buf.delete_range(5, 11);
        assert_eq!(buf.to_text(), "hello");

        buf.insert_str(5, "!");
        assert_eq!(buf.to_text(), "hello!");
    }

    #[test]
    fn append_prepend_replace() {
        let mut buf = Buffer::new(1);
        buf.append("world");
        assert_eq!(buf.to_text(), "world");
        buf.prepend("hello ");
        assert_eq!(buf.to_text(), "hello world");
        buf.replace(6, 11, "Rust");
        assert_eq!(buf.to_text(), "hello Rust");
    }

    #[test]
    fn line_conversions() {
        let mut buf = Buffer::new(1);
        buf.set_text("a\nb\nc");
        assert_eq!(buf.line_count(), 3);
        assert_eq!(buf.line(0), "a");
        assert_eq!(buf.line(1), "b");
        assert_eq!(buf.line(2), "c");
        assert_eq!(buf.line_to_char(1), 2);
        assert_eq!(buf.char_to_line_col(3), (1, 1));
        assert_eq!(buf.line_col_to_char(2, 0), 4);
    }

    #[test]
    fn path_and_name_getters() {
        let mut buf = Buffer::new(1);
        assert!(buf.path().is_none());
        buf.set_path("/tmp/foo.rs");
        assert_eq!(buf.path(), Some(Path::new("/tmp/foo.rs")));
        assert_eq!(buf.name(), "foo.rs");
        buf.set_name("custom.rs");
        assert_eq!(buf.name(), "custom.rs");
    }

    #[test]
    fn save_without_path_errors() {
        let mut buf = Buffer::new(1);
        assert!(buf.save().is_err());
    }

    #[test]
    fn clear_and_set_text() {
        let mut buf = Buffer::new(1);
        buf.set_text("hello");
        assert_eq!(buf.len(), 5);
        buf.clear();
        assert!(buf.is_empty());
        assert!(buf.is_dirty());
    }

    #[test]
    fn iterators() {
        let mut buf = Buffer::new(1);
        buf.set_text("a\nb");
        assert_eq!(buf.chars().collect::<Vec<_>>(), vec!['a', '\n', 'b']);
        assert_eq!(buf.bytes().collect::<Vec<_>>(), vec![b'a', b'\n', b'b']);
        assert_eq!(
            buf.lines().map(|s| s.to_string()).collect::<Vec<_>>(),
            vec!["a", "b"]
        );
    }

    #[test]
    fn char_byte_at() {
        let mut buf = Buffer::new(1);
        buf.set_text("hi");
        assert_eq!(buf.char_at(0), Some('h'));
        assert_eq!(buf.char_at(2), None);
        assert_eq!(buf.byte_at(0), Some(b'h'));
        assert_eq!(buf.byte_at(2), None);
    }

    #[test]
    fn display_width_and_graphemes() {
        let mut buf = Buffer::new(1);
        buf.set_text("日本語");
        assert_eq!(buf.display_width(), 6);
        assert_eq!(buf.line_display_width(0), 6);
        assert_eq!(buf.grapheme_count(), 3);
    }

    #[test]
    fn empty_insert_and_delete_do_not_dirty() {
        let mut buf = Buffer::new(1);
        buf.insert_str(0, "");
        assert!(!buf.is_dirty());
        buf.delete_range(0, 0);
        assert!(!buf.is_dirty());
        buf.remove(0);
        assert!(!buf.is_dirty());
        buf.clear();
        assert!(!buf.is_dirty());
    }

    #[test]
    fn out_of_bounds_delete_is_noop() {
        let mut buf = Buffer::new(1);
        buf.set_text("hi");
        buf.mark_clean();
        buf.delete_range(5, 10);
        assert_eq!(buf.to_text(), "hi");
        assert!(!buf.is_dirty());
        buf.remove(10);
        assert_eq!(buf.to_text(), "hi");
        assert!(!buf.is_dirty());
    }

    #[test]
    fn empty_replace_is_noop() {
        let mut buf = Buffer::new(1);
        buf.set_text("hi");
        buf.mark_clean();
        buf.replace(1, 1, "");
        assert_eq!(buf.to_text(), "hi");
        assert!(!buf.is_dirty());
    }

    #[test]
    fn save_empty_buffer_updates_metadata() {
        let dir = std::env::temp_dir();
        let path = dir.join(format!("yvim_empty_save_{}.txt", std::process::id()));
        let mut buf = Buffer::new(1);
        buf.set_path(&path);
        buf.save().expect("save empty buffer");
        assert!(!buf.is_dirty());
        assert!(buf.last_modified().is_some());
        assert_eq!(std::fs::read_to_string(&path).unwrap(), "");
        std::fs::remove_file(&path).ok();
    }

    #[test]
    fn save_preserves_dos_line_endings() {
        let dir = std::env::temp_dir();
        let path = dir.join(format!("yvim_dos_save_{}.txt", std::process::id()));
        let mut buf = Buffer::new(1);
        buf.set_path(&path);
        buf.set_fileformat(FileFormat::Dos);
        buf.set_text("line1\nline2");
        buf.save().expect("save dos buffer");
        let bytes = std::fs::read(&path).unwrap();
        assert_eq!(bytes, b"line1\r\nline2");
        std::fs::remove_file(&path).ok();
    }

    #[test]
    fn save_preserves_mac_line_endings() {
        let dir = std::env::temp_dir();
        let path = dir.join(format!("yvim_mac_save_{}.txt", std::process::id()));
        let mut buf = Buffer::new(1);
        buf.set_path(&path);
        buf.set_fileformat(FileFormat::Mac);
        buf.set_text("line1\nline2");
        buf.save().expect("save mac buffer");
        let bytes = std::fs::read(&path).unwrap();
        assert_eq!(bytes, b"line1\rline2");
        std::fs::remove_file(&path).ok();
    }

    #[test]
    fn from_file_missing_path_creates_empty_named_buffer() {
        let path = std::env::temp_dir().join(format!("yvim_missing_{}.txt", std::process::id()));
        let buf = Buffer::from_file(7, &path).expect("from missing file");
        assert!(buf.is_empty());
        assert_eq!(buf.path(), Some(path.as_path()));
        assert_eq!(buf.name(), path.file_name().unwrap().to_string_lossy());
    }

    #[test]
    fn reload_resets_dirty_and_last_modified() {
        let dir = std::env::temp_dir();
        let path = dir.join(format!("yvim_reload_{}.txt", std::process::id()));
        std::fs::write(&path, "initial").unwrap();
        let mut buf = Buffer::from_file(1, &path).expect("load file");
        buf.set_text("modified");
        assert!(buf.is_dirty());
        buf.reload().expect("reload");
        assert_eq!(buf.to_text(), "initial");
        assert!(!buf.is_dirty());
        assert!(buf.last_modified().is_some());
        std::fs::remove_file(&path).ok();
    }

    #[test]
    fn insert_char_and_remove() {
        let mut buf = Buffer::new(1);
        buf.insert_char(0, 'h');
        assert_eq!(buf.to_text(), "h");
        assert!(buf.is_dirty());

        buf.mark_clean();
        buf.insert_char(0, '!');
        assert_eq!(buf.to_text(), "!h");
        assert!(buf.is_dirty());

        buf.remove(1);
        assert_eq!(buf.to_text(), "!");

        buf.mark_clean();
        buf.remove(10);
        assert_eq!(buf.to_text(), "!");
        assert!(!buf.is_dirty());
    }

    #[test]
    fn insert_str_appends_when_index_out_of_bounds() {
        let mut buf = Buffer::new(1);
        buf.insert_str(10, "hi");
        assert_eq!(buf.to_text(), "hi");
        buf.insert_str(100, "!");
        assert_eq!(buf.to_text(), "hi!");
    }

    #[test]
    fn append_prepend_empty_do_not_dirty() {
        let mut buf = Buffer::new(1);
        buf.append("");
        assert!(!buf.is_dirty());
        buf.prepend("");
        assert!(!buf.is_dirty());
    }

    #[test]
    fn replace_noop_and_out_of_bounds() {
        let mut buf = Buffer::new(1);
        buf.set_text("hello");
        buf.mark_clean();

        buf.replace(1, 1, "");
        assert_eq!(buf.to_text(), "hello");
        assert!(!buf.is_dirty());

        buf.replace(5, 5, "!");
        assert_eq!(buf.to_text(), "hello!");
        assert!(buf.is_dirty());

        buf.mark_clean();
        buf.replace(10, 12, "?");
        assert_eq!(buf.to_text(), "hello!?");
        assert!(buf.is_dirty());

        buf.mark_clean();
        buf.replace(3, 1, "X");
        assert_eq!(buf.to_text(), "hello!?");
        assert!(!buf.is_dirty());
    }

    #[test]
    fn set_text_empty_marks_dirty() {
        let mut buf = Buffer::new(1);
        buf.set_text("");
        assert!(buf.is_dirty());
        assert!(buf.is_empty());
    }

    #[test]
    fn display_and_clone() {
        let empty = Buffer::new(1);
        assert_eq!(format!("{empty}"), "");

        let mut buf = Buffer::new(2);
        buf.set_text("clone me");
        let cloned = buf.clone();
        assert_eq!(cloned.to_text(), "clone me");
        assert_eq!(cloned.id, buf.id);
    }

    #[test]
    fn new_with_type_sets_buffer_type() {
        let normal = Buffer::new_with_type(1, BufferType::Normal);
        assert_eq!(normal.buffer_type, BufferType::Normal);

        let terminal = Buffer::new_with_type(2, BufferType::Terminal);
        assert_eq!(terminal.buffer_type, BufferType::Terminal);
        assert_eq!(terminal.name(), "[No Name]");
        assert!(terminal.is_empty());
    }

    #[test]
    fn line_count_variants() {
        let mut buf = Buffer::new(1);
        assert_eq!(buf.line_count(), 1);

        buf.set_text("single");
        assert_eq!(buf.line_count(), 1);

        buf.set_text("a\nb\nc");
        assert_eq!(buf.line_count(), 3);

        buf.set_text("a\nb\n");
        assert_eq!(buf.line_count(), 3);

        buf.set_text("\n");
        assert_eq!(buf.line_count(), 2);
    }

    #[test]
    fn line_out_of_bounds_returns_empty() {
        let mut buf = Buffer::new(1);
        buf.set_text("a\nb");
        assert_eq!(buf.line(0), "a");
        assert_eq!(buf.line(1), "b");
        assert_eq!(buf.line(2), "");
        assert_eq!(buf.line(usize::MAX), "");
    }

    #[test]
    fn line_to_char_bounds() {
        let mut buf = Buffer::new(1);
        assert_eq!(buf.line_to_char(0), 0);
        assert_eq!(buf.line_to_char(1), 0);

        buf.set_text("a\nb");
        assert_eq!(buf.line_to_char(0), 0);
        assert_eq!(buf.line_to_char(1), 2);
        assert_eq!(buf.line_to_char(2), 3);
        assert_eq!(buf.line_to_char(10), 3);
    }

    #[test]
    fn char_to_line_col_bounds() {
        let mut buf = Buffer::new(1);
        assert_eq!(buf.char_to_line_col(0), (0, 0));

        buf.set_text("a\nb");
        assert_eq!(buf.char_to_line_col(0), (0, 0));
        assert_eq!(buf.char_to_line_col(2), (1, 0));
        assert_eq!(buf.char_to_line_col(3), (1, 1));
        assert_eq!(buf.char_to_line_col(usize::MAX), (1, 1));
    }

    #[test]
    fn line_col_to_char_bounds() {
        let mut buf = Buffer::new(1);
        assert_eq!(buf.line_col_to_char(0, 0), 0);
        assert_eq!(buf.line_col_to_char(5, 5), 0);

        buf.set_text("a\nbc");
        assert_eq!(buf.line_col_to_char(0, 0), 0);
        assert_eq!(buf.line_col_to_char(1, 1), 3);
        assert_eq!(buf.line_col_to_char(1, 10), 4);
        assert_eq!(buf.line_col_to_char(10, 0), 4);
    }

    #[test]
    fn char_and_byte_at_multibyte() {
        let mut buf = Buffer::new(1);
        buf.set_text("é");
        assert_eq!(buf.len(), 1);
        assert_eq!(buf.char_at(0), Some('é'));
        assert_eq!(buf.char_at(1), None);
        assert_eq!(buf.byte_at(0), Some(0xc3));
        assert_eq!(buf.byte_at(1), Some(0xa9));
        assert_eq!(buf.byte_at(2), None);
    }

    #[test]
    fn iterators_and_slice() {
        let mut buf = Buffer::new(1);
        buf.set_text("a\nb");
        assert_eq!(buf.chars().collect::<Vec<_>>(), vec!['a', '\n', 'b']);
        assert_eq!(buf.bytes().collect::<Vec<_>>(), vec![b'a', b'\n', b'b']);
        assert_eq!(
            buf.lines().map(|s| s.to_string()).collect::<Vec<_>>(),
            vec!["a", "b"]
        );
        assert_eq!(buf.chunks().collect::<Vec<_>>(), vec!["a\nb"]);
        assert_eq!(buf.slice(0, 1).to_string(), "a");
        assert_eq!(buf.slice(1, 3).to_string(), "\nb");
        assert_eq!(buf.slice(5, 10).to_string(), "");
    }

    #[test]
    fn find_and_rfind() {
        let mut buf = Buffer::new(1);
        buf.set_text("hello world");
        assert_eq!(buf.find("world"), Some(6));
        assert_eq!(buf.find("missing"), None);
        assert_eq!(buf.rfind("o"), Some(7));
        assert_eq!(buf.rfind("missing"), None);
        assert_eq!(buf.find(""), Some(0));
        assert_eq!(buf.rfind(""), Some(11));
    }

    #[test]
    fn display_width_edge_cases() {
        let mut buf = Buffer::new(1);
        assert_eq!(buf.display_width(), 0);
        assert_eq!(buf.line_display_width(0), 0);
        assert_eq!(buf.line_display_width(usize::MAX), 0);

        buf.set_text("日本語");
        assert_eq!(buf.display_width(), 6);
        assert_eq!(buf.line_display_width(0), 6);
        assert_eq!(buf.line_display_width(1), 0);
    }

    #[test]
    fn grapheme_count_combining() {
        let mut buf = Buffer::new(1);
        buf.set_text("e\u{0301}");
        assert_eq!(buf.len(), 2);
        assert_eq!(buf.grapheme_count(), 1);

        buf.set_text("abc");
        assert_eq!(buf.grapheme_count(), 3);
    }

    #[test]
    fn path_metadata_edge_cases() {
        let mut buf = Buffer::new(1);
        assert_eq!(buf.name(), "[No Name]");
        assert!(buf.path().is_none());

        buf.set_path("/tmp/foo.rs");
        assert_eq!(buf.path(), Some(Path::new("/tmp/foo.rs")));
        assert_eq!(buf.name(), "foo.rs");

        buf.set_path("relative.txt");
        assert_eq!(buf.name(), "relative.txt");

        buf.set_path("/");
        assert_eq!(buf.name(), "[No Name]");
        assert_eq!(buf.path(), Some(Path::new("/")));

        buf.set_name("custom");
        assert_eq!(buf.name(), "custom");
    }

    #[test]
    fn encoding_and_fileformat_accessors() {
        let mut buf = Buffer::new(1);
        assert_eq!(buf.encoding(), "utf-8");
        assert_eq!(buf.fileformat(), FileFormat::Unix);

        buf.set_encoding("latin1");
        assert_eq!(buf.encoding(), "latin1");

        buf.set_fileformat(FileFormat::Dos);
        assert_eq!(buf.fileformat(), FileFormat::Dos);
    }

    #[test]
    fn options_accessors() {
        let mut buf = Buffer::new(1);
        assert_eq!(buf.options().shiftwidth, 4);

        buf.options_mut().shiftwidth = 2;
        assert_eq!(buf.options().shiftwidth, 2);

        let new_options = BufferOptions {
            shiftwidth: 8,
            ..Default::default()
        };
        buf.set_options(new_options);
        assert_eq!(buf.options().shiftwidth, 8);
    }

    #[test]
    fn modifiable_readonly_flags() {
        let mut buf = Buffer::new(1);
        assert!(buf.is_modifiable());
        assert!(!buf.is_readonly());

        buf.options_mut().modifiable = false;
        assert!(!buf.is_modifiable());

        buf.options_mut().readonly = true;
        assert!(buf.is_readonly());
    }

    #[test]
    fn dirty_markers() {
        let mut buf = Buffer::new(1);
        assert!(!buf.is_dirty());
        buf.mark_dirty();
        assert!(buf.is_dirty());
        buf.mark_clean();
        assert!(!buf.is_dirty());
    }

    #[test]
    fn last_modified_accessors() {
        let mut buf = Buffer::new(1);
        assert!(buf.last_modified().is_none());

        let now = SystemTime::now();
        buf.set_last_modified(Some(now));
        assert_eq!(buf.last_modified(), Some(now));

        buf.set_last_modified(None);
        assert!(buf.last_modified().is_none());

        buf.update_last_modified();
        assert!(buf.last_modified().is_none());
    }

    #[test]
    fn save_normalizes_unix_line_endings() {
        let path = temp_path("yvim_unix_save").with_extension("txt");
        let mut buf = Buffer::new(1);
        buf.set_path(&path);
        buf.set_text("a\r\nb\rc\n");
        buf.set_fileformat(FileFormat::Unix);
        buf.save().expect("save unix buffer");

        let bytes = std::fs::read(&path).unwrap();
        assert_eq!(bytes, b"a\nb\nc\n");
        std::fs::remove_file(&path).ok();
    }

    #[test]
    fn save_normalizes_mixed_to_dos() {
        let path = temp_path("yvim_dos_mixed_save").with_extension("txt");
        let mut buf = Buffer::new(1);
        buf.set_path(&path);
        buf.set_fileformat(FileFormat::Dos);
        buf.set_text("a\nb\r\nc");
        buf.save().expect("save dos buffer");

        let bytes = std::fs::read(&path).unwrap();
        assert_eq!(bytes, b"a\r\nb\r\nc");
        std::fs::remove_file(&path).ok();
    }

    #[test]
    fn save_to_missing_parent_errors() {
        let path = temp_path("yvim_missing_parent")
            .join("nested")
            .join("file.txt");
        let mut buf = Buffer::new(1);
        buf.set_path(&path);
        buf.set_text("data");
        assert!(buf.save().is_err());
    }

    #[test]
    fn save_to_directory_errors() {
        let dir = temp_path("yvim_save_dir");
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir(&dir).unwrap();

        let mut buf = Buffer::new(1);
        buf.set_path(&dir);
        buf.set_text("data");
        assert!(buf.save().is_err());

        std::fs::remove_dir(&dir).ok();
    }

    #[test]
    fn from_file_with_bom() {
        let path = temp_path("yvim_bom").with_extension("txt");
        std::fs::write(&path, b"\xef\xbb\xbfcontent").unwrap();

        let buf = Buffer::from_file(1, &path).expect("load bom file");
        assert_eq!(buf.to_text(), "content");
        assert_eq!(buf.encoding(), "utf-8-bom");
        assert_eq!(buf.name(), path.file_name().unwrap().to_string_lossy());

        std::fs::remove_file(&path).ok();
    }

    #[test]
    fn from_file_directory_returns_error() {
        let dir = temp_path("yvim_from_dir");
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir(&dir).unwrap();
        assert!(Buffer::from_file(1, &dir).is_err());
        std::fs::remove_dir(&dir).ok();
    }

    #[test]
    fn reload_missing_file_errors() {
        let path = temp_path("yvim_reload_missing").with_extension("txt");
        let mut buf = Buffer::from_file(1, &path).expect("missing creates empty buffer");
        assert!(buf.reload().is_err());
    }

    #[test]
    fn reload_updates_format_and_content() {
        let path = temp_path("yvim_reload_format").with_extension("txt");
        std::fs::write(&path, b"a\r\nb").unwrap();

        let mut buf = Buffer::from_file(1, &path).expect("load file");
        assert_eq!(buf.to_text(), "a\r\nb");
        assert_eq!(buf.fileformat(), FileFormat::Dos);

        buf.set_text("changed");
        assert!(buf.is_dirty());

        buf.reload().expect("reload");
        assert_eq!(buf.to_text(), "a\r\nb");
        assert_eq!(buf.fileformat(), FileFormat::Dos);
        assert!(!buf.is_dirty());

        std::fs::remove_file(&path).ok();
    }

    #[test]
    fn reload_with_no_path_errors() {
        let mut buf = Buffer::new(1);
        assert!(buf.reload().is_err());
    }

    #[test]
    fn save_with_utf8_bom_writes_bom() {
        let path = temp_path("yvim_save_bom").with_extension("txt");
        let mut buf = Buffer::new(1);
        buf.set_path(&path);
        buf.set_encoding("utf-8-bom");
        buf.set_text("hello");
        buf.save().expect("save bom buffer");

        let bytes = std::fs::read(&path).unwrap();
        assert_eq!(bytes, b"\xef\xbb\xbfhello");
        std::fs::remove_file(&path).ok();
    }

    #[test]
    fn save_then_reload_roundtrip() {
        let path = temp_path("yvim_save_reload").with_extension("txt");
        let mut buf = Buffer::new(1);
        buf.set_path(&path);
        buf.set_text("line1\nline2\n");
        buf.set_fileformat(FileFormat::Unix);
        buf.save().expect("save buffer");

        let reloaded = Buffer::from_file(2, &path).expect("reload buffer");
        assert_eq!(reloaded.to_text(), "line1\nline2\n");
        assert_eq!(reloaded.fileformat(), FileFormat::Unix);
        assert!(!reloaded.is_dirty());

        std::fs::remove_file(&path).ok();
    }

    #[test]
    fn from_file_empty_file_is_one_line() {
        let path = temp_path("yvim_empty_file").with_extension("txt");
        std::fs::write(&path, b"").unwrap();

        let buf = Buffer::from_file(1, &path).expect("load empty file");
        assert!(buf.is_empty());
        assert_eq!(buf.line_count(), 1);
        assert_eq!(buf.to_text(), "");

        std::fs::remove_file(&path).ok();
    }

    #[test]
    fn clone_preserves_all_fields() {
        let mut buf = Buffer::new_with_type(42, BufferType::Terminal);
        buf.set_path("/tmp/clone.rs");
        buf.set_text("cloned");
        buf.set_encoding("utf-8-bom");
        buf.set_fileformat(FileFormat::Dos);
        buf.options_mut().shiftwidth = 2;
        let now = SystemTime::now();
        buf.set_last_modified(Some(now));
        buf.mark_dirty();

        let cloned = buf.clone();
        assert_eq!(cloned.id, buf.id);
        assert_eq!(cloned.to_text(), buf.to_text());
        assert_eq!(cloned.path(), buf.path());
        assert_eq!(cloned.name(), buf.name());
        assert_eq!(cloned.encoding(), buf.encoding());
        assert_eq!(cloned.fileformat(), buf.fileformat());
        assert_eq!(cloned.options(), buf.options());
        assert_eq!(cloned.last_modified(), buf.last_modified());
        assert_eq!(cloned.is_dirty(), buf.is_dirty());
        assert_eq!(cloned.buffer_type, buf.buffer_type);

        // Mutating the clone should not affect the original.
        let mut cloned = cloned;
        cloned.set_text("mutated");
        assert_eq!(buf.to_text(), "cloned");
    }

    #[test]
    fn dirty_tracking_after_operations() {
        let mut buf = Buffer::new(1);
        assert!(!buf.is_dirty());

        buf.mark_dirty();
        assert!(buf.is_dirty());
        buf.mark_clean();
        assert!(!buf.is_dirty());

        buf.insert_char(0, 'x');
        assert!(buf.is_dirty());
        buf.mark_clean();

        buf.insert_str(0, "abc");
        assert!(buf.is_dirty());
        buf.mark_clean();

        buf.delete_range(0, 1);
        assert!(buf.is_dirty());
        buf.mark_clean();

        buf.remove(0);
        assert!(buf.is_dirty());
        buf.mark_clean();

        buf.append("x");
        assert!(buf.is_dirty());
        buf.mark_clean();

        buf.prepend("x");
        assert!(buf.is_dirty());
        buf.mark_clean();

        buf.replace(0, 1, "y");
        assert!(buf.is_dirty());
        buf.mark_clean();

        buf.set_text("new");
        assert!(buf.is_dirty());
        buf.mark_clean();

        buf.clear();
        assert!(buf.is_dirty());
    }

    #[test]
    fn no_ops_do_not_dirty() {
        let mut buf = Buffer::new(1);
        buf.set_text("hello");
        buf.mark_clean();

        buf.insert_str(0, "");
        assert!(!buf.is_dirty());

        buf.delete_range(0, 0);
        assert!(!buf.is_dirty());

        buf.delete_range(10, 20);
        assert!(!buf.is_dirty());

        buf.remove(10);
        assert!(!buf.is_dirty());

        buf.append("");
        assert!(!buf.is_dirty());

        buf.prepend("");
        assert!(!buf.is_dirty());

        buf.replace(1, 1, "");
        assert!(!buf.is_dirty());

        buf.replace(10, 5, "");
        assert!(!buf.is_dirty());

        buf.replace(10, 20, "");
        assert!(!buf.is_dirty());

        // Verify the text is unchanged.
        assert_eq!(buf.to_text(), "hello");
        assert!(!buf.is_dirty());
    }

    #[test]
    fn clear_on_empty_buffer_is_noop() {
        let mut buf = Buffer::new(1);
        buf.clear();
        assert!(!buf.is_dirty());
        assert!(buf.is_empty());
    }

    #[test]
    fn set_path_updates_name_and_preserves_path() {
        let mut buf = Buffer::new(1);
        buf.set_path("/home/user/file.rs");
        assert_eq!(buf.path(), Some(Path::new("/home/user/file.rs")));
        assert_eq!(buf.name(), "file.rs");

        buf.set_name("renamed.rs");
        assert_eq!(buf.name(), "renamed.rs");
        assert_eq!(buf.path(), Some(Path::new("/home/user/file.rs")));
    }

    #[test]
    fn update_last_modified_after_save() {
        let path = temp_path("yvim_last_modified").with_extension("txt");
        let mut buf = Buffer::new(1);
        buf.set_path(&path);
        buf.set_text("data");
        assert!(buf.last_modified().is_none());

        buf.save().expect("save");
        assert!(buf.last_modified().is_some());
        let first = buf.last_modified().unwrap();

        // Saving again updates the timestamp.
        std::thread::sleep(std::time::Duration::from_millis(10));
        buf.set_text("more data");
        buf.save().expect("save again");
        let second = buf.last_modified().unwrap();
        assert!(second >= first);

        std::fs::remove_file(&path).ok();
    }

    // Property tests ------------------------------------------------------------

    #[test]
    fn prop_set_text_roundtrip() {
        fn prop(s: String) -> bool {
            let mut buf = Buffer::new(1);
            buf.set_text(&s);
            buf.to_text() == s && buf.len() == s.chars().count()
        }
        quickcheck(prop as fn(String) -> bool);
    }

    #[test]
    fn prop_insert_then_delete_restores_original() {
        fn prop(s: String, idx: usize, t: String) -> TestResult {
            if t.is_empty() {
                return TestResult::discard();
            }
            let mut buf = Buffer::new(1);
            buf.set_text(&s);
            let original = buf.to_text();
            let len_before = buf.len();
            let actual_idx = idx.min(len_before);
            buf.insert_str(idx, &t);
            let inserted_len = t.chars().count();
            if buf.len() != len_before + inserted_len {
                return TestResult::discard();
            }
            buf.delete_range(actual_idx, actual_idx + inserted_len);
            TestResult::from_bool(buf.to_text() == original)
        }
        quickcheck(prop as fn(String, usize, String) -> TestResult);
    }

    #[test]
    fn prop_append_equals_insert_at_end() {
        fn prop(s: String, t: String) -> bool {
            let mut a = Buffer::new(1);
            a.set_text(&s);
            a.append(&t);

            let mut b = Buffer::new(2);
            b.set_text(&s);
            b.insert_str(b.len(), &t);

            a.to_text() == b.to_text() && a.is_dirty() == b.is_dirty()
        }
        quickcheck(prop as fn(String, String) -> bool);
    }

    #[test]
    fn prop_prepend_equals_insert_at_start() {
        fn prop(s: String, t: String) -> bool {
            let mut a = Buffer::new(1);
            a.set_text(&s);
            a.prepend(&t);

            let mut b = Buffer::new(2);
            b.set_text(&s);
            b.insert_str(0, &t);

            a.to_text() == b.to_text()
        }
        quickcheck(prop as fn(String, String) -> bool);
    }

    #[test]
    fn prop_replace_range_with_itself_is_noop() {
        fn prop(s: String, start: usize, end: usize) -> TestResult {
            if start > end {
                return TestResult::discard();
            }
            let mut buf = Buffer::new(1);
            buf.set_text(&s);
            let replacement = buf.slice(start, end).to_string();
            buf.mark_clean();
            buf.replace(start, end, &replacement);
            TestResult::from_bool(buf.to_text() == s && !buf.is_dirty())
        }
        quickcheck(prop as fn(String, usize, usize) -> TestResult);
    }

    #[test]
    fn prop_chars_bytes_reconstruct_text() {
        fn prop(s: String) -> bool {
            let mut buf = Buffer::new(1);
            buf.set_text(&s);
            let from_chars: String = buf.chars().collect();
            let from_bytes: String =
                String::from_utf8_lossy(&buf.bytes().collect::<Vec<_>>()).into_owned();
            from_chars == s && from_bytes == s && buf.len() == s.chars().count()
        }
        quickcheck(prop as fn(String) -> bool);
    }

    #[test]
    fn prop_line_count_invariant() {
        fn prop(s: String) -> bool {
            let mut buf = Buffer::new(1);
            buf.set_text(&s);
            let expected = if s.is_empty() {
                1
            } else {
                s.matches('\n').count() + 1
            };
            buf.line_count() == expected
        }
        quickcheck(prop as fn(String) -> bool);
    }

    #[test]
    fn prop_insert_out_of_bounds_appends() {
        fn prop(s: String, t: String, idx: usize) -> TestResult {
            let mut buf = Buffer::new(1);
            buf.set_text(&s);
            if idx <= buf.len() {
                return TestResult::discard();
            }
            buf.insert_str(idx, &t);
            TestResult::from_bool(buf.to_text() == s.clone() + &t)
        }
        quickcheck(prop as fn(String, String, usize) -> TestResult);
    }

    #[test]
    fn prop_find_rfind_consistency() {
        fn prop(s: String, pat: String) -> bool {
            let mut buf = Buffer::new(1);
            buf.set_text(&s);
            let find = buf.find(&pat);
            let rfind = buf.rfind(&pat);

            if pat.is_empty() {
                return find == Some(0) && rfind == Some(s.chars().count());
            }

            match (find, rfind) {
                (None, None) => !s.contains(&pat),
                (Some(a), Some(b)) => a <= b && s.contains(&pat),
                _ => false,
            }
        }
        quickcheck(prop as fn(String, String) -> bool);
    }

    #[test]
    fn prop_clear_empties_buffer() {
        fn prop(s: String) -> bool {
            let mut buf = Buffer::new(1);
            buf.set_text(&s);
            buf.clear();
            buf.is_empty() && buf.len() == 0 && buf.line_count() == 1 && buf.is_dirty()
        }
        quickcheck(prop as fn(String) -> bool);
    }

    #[test]
    fn prop_line_col_to_char_then_back() {
        fn prop(s: String, line: usize, col: usize) -> TestResult {
            if s.is_empty() {
                return TestResult::discard();
            }
            let mut buf = Buffer::new(1);
            buf.set_text(&s);
            let line = line.min(buf.line_count() - 1);
            let line_len = buf.line(line).chars().count();
            let char_idx = buf.line_col_to_char(line, col);
            let (got_line, got_col) = buf.char_to_line_col(char_idx);
            TestResult::from_bool(got_line == line && got_col == col.min(line_len))
        }
        quickcheck(prop as fn(String, usize, usize) -> TestResult);
    }
}
