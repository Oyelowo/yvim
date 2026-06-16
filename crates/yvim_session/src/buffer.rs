//! Serializable buffer state types.

use serde::{Deserialize, Serialize};

/// A single buffer's saved state.
#[derive(Serialize, Deserialize, Debug, Clone, PartialEq, Eq)]
pub struct BufferState {
    /// Buffer ID.
    pub id: u64,
    /// Absolute file path, if any.
    pub path: Option<String>,
    /// Display name.
    pub name: String,
    /// Cursor position.
    pub cursor: CursorState,
    /// Top visible line.
    pub top_line: usize,
    /// Left visible column.
    pub left_col: usize,
    /// Whether the buffer was modified.
    pub modified: bool,
    /// Encoding name (e.g. "utf-8").
    pub encoding: String,
    /// Line ending style.
    pub fileformat: String,
    /// Buffer text content.
    pub text: String,
}

/// Cursor position.
#[derive(Serialize, Deserialize, Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct CursorState {
    /// Zero-based line number.
    pub line: usize,
    /// Zero-based byte column.
    pub col: usize,
    /// Zero-based display column.
    pub col_display: usize,
}

impl From<yvim_core::Position> for CursorState {
    fn from(pos: yvim_core::Position) -> Self {
        Self {
            line: pos.line,
            col: pos.col,
            col_display: pos.col_display,
        }
    }
}

impl From<CursorState> for yvim_core::Position {
    fn from(c: CursorState) -> Self {
        Self::new(c.line, c.col, c.col_display)
    }
}

impl From<&yvim_buffer::Buffer> for BufferState {
    fn from(buf: &yvim_buffer::Buffer) -> Self {
        Self {
            id: buf.id,
            path: buf.path().map(|p| p.to_string_lossy().to_string()),
            name: buf.name().to_string(),
            cursor: CursorState::default(),
            top_line: 0,
            left_col: 0,
            modified: buf.is_dirty(),
            encoding: buf.encoding().to_string(),
            fileformat: fileformat_to_string(buf.fileformat()),
            text: buf.to_text(),
        }
    }
}

impl BufferState {
    /// Apply this saved state to an existing buffer.
    pub fn apply_to(&self, buf: &mut yvim_buffer::Buffer) {
        buf.id = self.id;
        if let Some(ref path) = self.path {
            buf.set_path(path);
        } else {
            buf.path = None;
        }
        buf.set_name(&self.name);
        buf.set_text(&self.text);
        buf.set_encoding(&self.encoding);
        buf.set_fileformat(fileformat_from_string(&self.fileformat));
        if self.modified {
            buf.mark_dirty();
        } else {
            buf.mark_clean();
        }
    }
}

fn fileformat_to_string(format: yvim_buffer::FileFormat) -> String {
    match format {
        yvim_buffer::FileFormat::Unix => "unix".to_string(),
        yvim_buffer::FileFormat::Dos => "dos".to_string(),
        yvim_buffer::FileFormat::Mac => "mac".to_string(),
    }
}

fn fileformat_from_string(s: &str) -> yvim_buffer::FileFormat {
    match s {
        "dos" => yvim_buffer::FileFormat::Dos,
        "mac" => yvim_buffer::FileFormat::Mac,
        _ => yvim_buffer::FileFormat::Unix,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_cursor_roundtrip() {
        let pos = yvim_core::Position::new(5, 10, 10);
        let cursor: CursorState = pos.into();
        let back: yvim_core::Position = cursor.into();
        assert_eq!(pos, back);
    }

    #[test]
    fn test_cursor_default() {
        let cursor = CursorState::default();
        assert_eq!(cursor.line, 0);
        assert_eq!(cursor.col, 0);
        assert_eq!(cursor.col_display, 0);
    }

    #[test]
    fn test_buffer_state_from_buffer() {
        let mut buf = yvim_buffer::Buffer::new(7);
        buf.set_path("/tmp/test.rs");
        buf.set_text("fn main() {}\n");
        buf.set_encoding("utf-8");
        buf.set_fileformat(yvim_buffer::FileFormat::Unix);
        buf.mark_clean();

        let state: BufferState = (&buf).into();
        assert_eq!(state.id, 7);
        assert_eq!(state.path, Some("/tmp/test.rs".to_string()));
        assert_eq!(state.name, "test.rs");
        assert_eq!(state.text, "fn main() {}\n");
        assert_eq!(state.encoding, "utf-8");
        assert_eq!(state.fileformat, "unix");
        assert!(!state.modified);
    }

    #[test]
    fn test_buffer_state_apply_to() {
        let mut buf = yvim_buffer::Buffer::new(1);
        let state = BufferState {
            id: 42,
            path: Some("/tmp/applied.txt".to_string()),
            name: "applied.txt".to_string(),
            cursor: CursorState::default(),
            top_line: 0,
            left_col: 0,
            modified: true,
            encoding: "latin1".to_string(),
            fileformat: "dos".to_string(),
            text: "line1\r\nline2".to_string(),
        };

        state.apply_to(&mut buf);
        assert_eq!(buf.id, 42);
        assert_eq!(buf.path(), Some(std::path::Path::new("/tmp/applied.txt")));
        assert_eq!(buf.name(), "applied.txt");
        assert_eq!(buf.to_text(), "line1\r\nline2");
        assert_eq!(buf.encoding(), "latin1");
        assert_eq!(buf.fileformat(), yvim_buffer::FileFormat::Dos);
        assert!(buf.is_dirty());
    }

    #[test]
    fn test_buffer_state_from_buffer_no_path() {
        let mut buf = yvim_buffer::Buffer::new(3);
        buf.set_text("no path");
        buf.set_name("scratch");
        let state: BufferState = (&buf).into();
        assert_eq!(state.id, 3);
        assert_eq!(state.path, None);
        assert_eq!(state.name, "scratch");
        assert_eq!(state.text, "no path");
    }

    #[test]
    fn test_buffer_state_modified_flag_roundtrip() {
        let mut buf = yvim_buffer::Buffer::new(1);
        buf.set_text("x");
        assert!(buf.is_dirty());

        let state: BufferState = (&buf).into();
        assert!(state.modified);

        let mut restored = yvim_buffer::Buffer::new(0);
        state.apply_to(&mut restored);
        assert!(restored.is_dirty());

        let clean_state = BufferState {
            modified: false,
            ..state.clone()
        };
        let mut restored2 = yvim_buffer::Buffer::new(0);
        clean_state.apply_to(&mut restored2);
        assert!(!restored2.is_dirty());
    }

    #[test]
    fn test_fileformat_roundtrip() {
        let mut buf = yvim_buffer::Buffer::new(1);

        for (format, name) in [
            (yvim_buffer::FileFormat::Unix, "unix"),
            (yvim_buffer::FileFormat::Dos, "dos"),
            (yvim_buffer::FileFormat::Mac, "mac"),
        ] {
            buf.set_fileformat(format);
            let state: BufferState = (&buf).into();
            assert_eq!(state.fileformat, name);

            let mut restored = yvim_buffer::Buffer::new(0);
            state.apply_to(&mut restored);
            assert_eq!(restored.fileformat(), format);
        }
    }

    #[test]
    fn test_fileformat_unknown_defaults_to_unix() {
        let state = BufferState {
            fileformat: "weird".to_string(),
            ..BufferState::from(&yvim_buffer::Buffer::new(1))
        };
        let mut restored = yvim_buffer::Buffer::new(0);
        state.apply_to(&mut restored);
        assert_eq!(restored.fileformat(), yvim_buffer::FileFormat::Unix);
    }

    #[test]
    fn test_apply_to_clears_path_when_none() {
        let mut buf = yvim_buffer::Buffer::new(1);
        buf.set_path("/tmp/old.txt");

        let state = BufferState {
            path: None,
            ..BufferState::from(&buf)
        };
        state.apply_to(&mut buf);
        assert_eq!(buf.path(), None);
    }

    #[test]
    fn test_buffer_state_serde_roundtrip() {
        fn prop(state: BufferState) -> bool {
            let json = serde_json::to_string(&state).unwrap();
            let restored: BufferState = serde_json::from_str(&json).unwrap();
            state == restored
        }
        quickcheck::quickcheck(prop as fn(BufferState) -> bool);
    }

    #[test]
    fn test_cursor_state_serde_roundtrip() {
        fn prop(cursor: CursorState) -> bool {
            let json = serde_json::to_string(&cursor).unwrap();
            let restored: CursorState = serde_json::from_str(&json).unwrap();
            cursor == restored
        }
        quickcheck::quickcheck(prop as fn(CursorState) -> bool);
    }
}
