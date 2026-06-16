//! `yvim_core` — Core types for YVIM.
//!
//! This crate defines the fundamental types used across the entire editor.
//! Nothing in this crate depends on other yvim crates, making it the root
//! of the dependency graph.

#![warn(missing_docs)]

pub mod buffer;
pub mod buffer_id;
pub mod diagnostic;
pub mod error;
pub mod event;
pub mod layout;
pub mod mode;
pub mod position;
pub mod style;

#[cfg(test)]
mod tests;

// Re-exports for backward compatibility.
pub use buffer::{BufferType, ConcealCursorMode, Encoding, FileFormat, SignColumnMode};
pub use buffer_id::{BufferId, ProcessId, RequestId, ServerId, TabpageId, TimerId, WindowId};
pub use diagnostic::{
    CodeActionKind, CompletionItemKind, DiagnosticSeverity, DocumentChange, DocumentHighlightKind,
    FoldingRangeKind, Hover, InlayHintKind, InsertTextFormat, InsertTextMode, Location,
    MessageType, ParameterInformation, SemanticTokenModifier, SemanticTokenType, SignatureHelp,
    SignatureInformation, SymbolKind, TextDocumentItem, TextEdit, WorkspaceEdit,
};
pub use error::YvimError;
pub use event::{
    KeyCode, KeyEvent, KeyEventKind, KeyModifiers, MediaKeyCode, ModifierKeyCode, MouseButton,
    MouseEvent, MouseEventKind,
};
pub use layout::{
    Anchor, BorderChars, BorderStyle, Rect, ScrollDirection, SplitDirection, WindowRelative,
};
pub use mode::{Mode, SelectMode, VisualMode};
pub use position::{Position, Range};
pub use style::{Cell, CellAttributes, Color, HighlightGroup};

pub use std::collections::HashMap;
pub use std::collections::HashSet;
