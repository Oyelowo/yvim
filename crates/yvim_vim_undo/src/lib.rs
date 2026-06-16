//! yvim_vim_undo — Persistent undo tree with branching history.
//!
//! Implements vim's undo tree: every edit creates a new node. `u` goes to parent,
//! `C-r` goes to child (most recent). `g-` / `g+` traverse by sequence number.
//! Persistent undo saves/loads from disk.

pub mod node;
pub mod serialize;
pub mod tree;
pub mod types;

pub use node::UndoNode;
pub use tree::*;
pub use types::*;
