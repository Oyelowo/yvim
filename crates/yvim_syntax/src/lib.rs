//! Regex-based syntax highlighting engine.
//!
//! Provides [`SyntaxDefinition`], [`SyntaxPattern`], [`SyntaxHighlighter`],
//! and [`HighlightSpan`] for applying regex-based highlighting to source text.
//! Built-in definitions are available for common languages.

#![warn(missing_docs)]

/// Built-in syntax definitions for common languages.
pub mod builtin;
/// Syntax definition types.
pub mod definition;
/// Error types.
pub mod error;
/// Regex-based syntax highlighter.
pub mod highlighter;
/// Syntax pattern types.
pub mod pattern;
/// Highlight span types.
pub mod span;

pub use builtin::{
    bash, c, cpp, css, go, html, java, javascript, json, lua, markdown, python, rust, sql, toml,
    typescript, yaml,
};
pub use definition::SyntaxDefinition;
pub use error::SyntaxError;
pub use highlighter::SyntaxHighlighter;
pub use pattern::SyntaxPattern;
pub use span::HighlightSpan;
