//! Tree-sitter wrapper for incremental parsing.
//!
//! This crate provides a stub implementation of tree-sitter-style
//! parsing with mock syntax trees, safe cursor traversal, and
//! highlight queries. It gracefully falls back to regex-based
//! highlighting when a grammar is unavailable.

#![warn(missing_docs)]

/// Safe tree cursor for traversal.
pub mod cursor;
/// Error types.
pub mod error;
/// Parser wrapper and language detection.
pub mod parser;
/// Highlight query engine.
pub mod query;
/// Syntax tree and node types.
pub mod tree;

pub use cursor::TreeCursor;
pub use error::TreesitterError;
pub use parser::{Language, TreeSitterParser};
pub use query::HighlightQuery;
pub use tree::{Node, SyntaxTree};
