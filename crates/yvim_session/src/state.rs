//! Top-level session state.

use serde::{Deserialize, Serialize};

use crate::buffer::BufferState;
use crate::jumplist::JumplistState;
use crate::mark::MarkState;
use crate::register::RegisterState;
use crate::window::TabpageState;

/// Current session format version. Bumped on breaking changes.
pub const SESSION_VERSION: u32 = 1;

/// The complete state of an editor session.
#[derive(Serialize, Deserialize, Debug, Clone, PartialEq)]
pub struct SessionState {
    /// Session format version.
    pub version: u32,
    /// ISO-8601 timestamp when the session was saved.
    pub created_at: String,
    /// Current working directory at save time.
    pub current_directory: String,
    /// Index of the currently active tabpage.
    #[serde(default)]
    pub current_tab: usize,
    /// Open buffers and their view state.
    pub buffers: Vec<BufferState>,
    /// Tabpages with window layout.
    pub tabpages: Vec<TabpageState>,
    /// Named registers.
    pub registers: Vec<RegisterState>,
    /// Global and local marks.
    pub marks: Vec<MarkState>,
    /// Jump lists per window.
    pub jumplists: Vec<JumplistState>,
}

impl SessionState {
    /// Create a new empty session state with the current timestamp.
    pub fn new(current_directory: impl Into<String>) -> Self {
        Self {
            version: SESSION_VERSION,
            created_at: chrono::Utc::now().to_rfc3339(),
            current_directory: current_directory.into(),
            current_tab: 0,
            buffers: Vec::new(),
            tabpages: Vec::new(),
            registers: Vec::new(),
            marks: Vec::new(),
            jumplists: Vec::new(),
        }
    }

    /// Validate that the session version is supported.
    pub fn validate(&self) -> crate::error::Result<()> {
        if self.version != SESSION_VERSION {
            return Err(crate::error::Error::InvalidData(format!(
                "unsupported session version {} (expected {})",
                self.version, SESSION_VERSION
            )));
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::buffer::{BufferState, CursorState};

    #[test]
    fn test_session_state_new() {
        let state = SessionState::new("/home/user/project");
        assert_eq!(state.version, SESSION_VERSION);
        assert_eq!(state.current_directory, "/home/user/project");
        assert!(!state.created_at.is_empty());
        assert_eq!(state.current_tab, 0);
        assert!(state.buffers.is_empty());
    }

    #[test]
    fn test_validate_version() {
        let mut state = SessionState::new("/tmp");
        state.version = SESSION_VERSION;
        assert!(state.validate().is_ok());

        state.version = 0;
        assert!(state.validate().is_err());

        state.version = 999;
        assert!(state.validate().is_err());
    }

    #[test]
    fn test_serialize_deserialize() {
        let state = SessionState {
            version: SESSION_VERSION,
            created_at: "2024-01-01T00:00:00Z".into(),
            current_directory: "/tmp".into(),
            current_tab: 0,
            buffers: vec![BufferState {
                id: 1,
                path: Some("/tmp/main.rs".into()),
                name: "main.rs".into(),
                cursor: CursorState {
                    line: 0,
                    col: 0,
                    col_display: 0,
                },
                top_line: 0,
                left_col: 0,
                modified: false,
                encoding: "utf-8".into(),
                fileformat: "unix".into(),
                text: "fn main() {}".into(),
            }],
            tabpages: Vec::new(),
            registers: Vec::new(),
            marks: Vec::new(),
            jumplists: Vec::new(),
        };

        let json = serde_json::to_string_pretty(&state).unwrap();
        let restored: SessionState = serde_json::from_str(&json).unwrap();
        assert_eq!(state, restored);
    }

    #[test]
    fn test_session_state_clone_and_eq() {
        let a = SessionState::new("/a");
        let b = a.clone();
        assert_eq!(a, b);
    }

    #[test]
    fn test_validate_rejects_any_non_current_version() {
        fn prop(version: u32) -> bool {
            let mut state = SessionState::new("/tmp");
            state.version = version;
            let ok = state.validate().is_ok();
            ok == (version == SESSION_VERSION)
        }
        quickcheck::quickcheck(prop as fn(u32) -> bool);
    }

    #[test]
    fn test_session_state_serde_roundtrip() {
        fn prop(state: SessionState) -> bool {
            let json = serde_json::to_string(&state).unwrap();
            let restored: SessionState = serde_json::from_str(&json).unwrap();
            state == restored
        }
        quickcheck::quickcheck(prop as fn(SessionState) -> bool);
    }
}
