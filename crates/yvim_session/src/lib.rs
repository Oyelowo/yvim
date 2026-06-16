//! yvim_session — Session save/restore for yvim.
//!
//! Captures and persists editor state including window layouts, open buffers,
//! cursor positions, current directory, registers, marks, and jumplists.
//!
//! Sessions are stored as JSON in `~/.local/share/yvim/sessions/<name>.json`.
//!
//! # Example
//!
//! ```
//! use tempfile::TempDir;
//! use yvim_session::{SessionState, SessionStorage};
//!
//! let tmp = TempDir::new().unwrap();
//! let storage = SessionStorage::with_dir(tmp.path());
//! let state = SessionState::new("/home/user/project");
//! storage.save("my_session", &state).unwrap();
//!
//! let loaded = storage.load("my_session").unwrap();
//! assert_eq!(loaded.current_directory, "/home/user/project");
//! ```

#![warn(missing_docs)]

pub mod buffer;
pub mod error;
pub mod jumplist;
pub mod manager;
pub mod mark;
pub mod register;
pub mod state;
pub mod storage;
pub mod window;

pub use buffer::{BufferState, CursorState};
pub use error::{Error, Result};
pub use jumplist::{JumpState, JumplistState};
pub use manager::SessionManager;
pub use mark::MarkState;
pub use register::RegisterState;
pub use state::{SESSION_VERSION, SessionState};
pub use storage::SessionStorage;
pub use window::{LayoutNodeState, TabpageState, WindowOptionsState, WindowState};

#[cfg(test)]
mod test_helpers;
