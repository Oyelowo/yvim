//! yvim_snippets — LSP snippet parser and expansion.
//!
//! Supports tab stops, placeholders, choices, variables, and transforms.
//!
//! # Example
//!
//! ```
//! use yvim_snippets::{Snippet, ExpandedSnippet};
//!
//! let snippet = Snippet::parse("fn ${1:name}() { $0 }").unwrap();
//! let expanded = ExpandedSnippet::expand(&snippet, &|_name| None).unwrap();
//! assert_eq!(expanded.text, "fn name() { 0 }");
//! assert_eq!(expanded.tab_stops.len(), 2);
//! ```

#![warn(missing_docs)]

pub mod error;
pub mod expand;
pub mod parser;

pub use error::{Error, Result};
pub use expand::{ExpandedSnippet, TabStop, VariableResolver};
pub use parser::{Element, Snippet, Transform};
