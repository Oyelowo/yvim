//! yvim_vim_jumplist — Vim jump list implementation (C-o / C-i).
//!
//! Maintains a stack of cursor positions per window. New jumps push onto the stack.
//! C-o moves backward, C-i moves forward. Jumps older than the current position
//! are discarded when a new jump is made from a rewound position.

mod entry;
mod history;
mod list;
mod manager;
mod navigation;

pub use entry::Jump;
pub use list::Jumplist;
pub use manager::JumplistManager;
