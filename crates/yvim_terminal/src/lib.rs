//! yvim_terminal — Raw terminal I/O from scratch. No crossterm, no ratatui.

pub mod csi;
pub mod events;
pub mod paste;
pub mod terminal;

pub use events::{ColorSupport, CursorShape, InputEvent};
pub use paste::PasteState;
pub use terminal::Terminal;
