//! yvim_vim_macros — Macro recording and playback system.
//!
//! Records key events into registers (typically a-z). Playback replays the keys
//! as if typed. Supports recursive and non-recursive playback.

pub mod manager;
pub mod types;

pub use manager::MacroManager;
pub use types::{Macro, MacroError};
