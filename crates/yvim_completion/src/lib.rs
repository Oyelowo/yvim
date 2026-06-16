//! yvim_completion — Completion engine for YVIM.

#![warn(missing_docs)]

pub mod engine;
pub mod item;
pub mod source;

pub use engine::CompletionEngine;
pub use item::{CompletionItem, CompletionItemKind, ExpandedSnippet};
pub use source::{
    BufferCompletionSource, CompletionSource, LspCompletionClient, LspCompletionSource,
    PathCompletionSource,
};
