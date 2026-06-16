//! Diagnostic, LSP, and completion types.

use serde::{Deserialize, Serialize};
use std::collections::HashMap;

use crate::Range;

/// Severity of a diagnostic.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum DiagnosticSeverity {
    /// Error.
    Error,
    /// Warning.
    Warning,
    /// Information.
    Information,
    /// Hint.
    Hint,
}

/// LSP completion item kinds.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[allow(missing_docs)]
#[non_exhaustive]
pub enum CompletionItemKind {
    Text,
    Method,
    Function,
    Constructor,
    Field,
    Variable,
    Class,
    Interface,
    Module,
    Property,
    Unit,
    Value,
    Enum,
    Keyword,
    Snippet,
    Color,
    File,
    Reference,
    Folder,
    EnumMember,
    Constant,
    Struct,
    Event,
    Operator,
    TypeParameter,
}

/// LSP symbol kinds.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[allow(missing_docs)]
#[non_exhaustive]
pub enum SymbolKind {
    File,
    Module,
    Namespace,
    Package,
    Class,
    Method,
    Property,
    Field,
    Constructor,
    Enum,
    Interface,
    Function,
    Variable,
    Constant,
    String,
    Number,
    Boolean,
    Array,
    Object,
    Key,
    Null,
    EnumMember,
    Struct,
    Event,
    Operator,
    TypeParameter,
}

/// Message type for UI notifications / LSP showMessage.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum MessageType {
    /// Error.
    Error,
    /// Warning.
    Warning,
    /// Information.
    Info,
    /// Log.
    Log,
}

/// Hover information.
#[derive(Clone, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct Hover {
    /// Markdown / plaintext contents.
    pub contents: String,
    /// Optional range the hover applies to.
    pub range: Option<Range>,
}

/// A location (file + range).
#[derive(Clone, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct Location {
    /// Document URI.
    pub uri: String,
    /// Range within the document.
    pub range: Range,
}

/// A workspace edit (multi-file changes).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct WorkspaceEdit {
    /// Changes per document URI.
    pub changes: HashMap<String, Vec<TextEdit>>,
    /// Document-level changes (create, rename, delete).
    pub document_changes: Vec<DocumentChange>,
}

/// A single text replacement.
#[derive(Clone, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct TextEdit {
    /// Range to replace.
    pub range: Range,
    /// Replacement text.
    pub new_text: String,
}

/// A text document item as sent from the client.
#[derive(Clone, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct TextDocumentItem {
    /// Document URI.
    pub uri: String,
    /// Language identifier (e.g. "rust").
    pub language_id: String,
    /// Document version.
    pub version: i32,
    /// Full document text.
    pub text: String,
}

/// Kind of document highlight.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum DocumentHighlightKind {
    /// General textual occurrence.
    Text,
    /// Read access.
    Read,
    /// Write access.
    Write,
}

/// Format of inserted text.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum InsertTextFormat {
    /// Plain text.
    PlainText,
    /// Snippet with placeholders.
    Snippet,
}

/// How inserted text should be treated.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum InsertTextMode {
    /// Inserted as-is.
    AsIs,
    /// Indentation adjusted to match the insertion position.
    AdjustIndentation,
}

/// Signature help information.
#[derive(Clone, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct SignatureHelp {
    /// Available signatures.
    pub signatures: Vec<SignatureInformation>,
    /// Active signature index.
    pub active_signature: Option<usize>,
    /// Active parameter index within the active signature.
    pub active_parameter: Option<usize>,
}

/// Information about a single function signature.
#[derive(Clone, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct SignatureInformation {
    /// Signature label.
    pub label: String,
    /// Documentation for the signature.
    pub documentation: Option<String>,
    /// Parameters of the signature.
    pub parameters: Vec<ParameterInformation>,
}

/// Information about a single parameter.
#[derive(Clone, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct ParameterInformation {
    /// Parameter label (either a string or a [start, end] offset pair into `label`).
    pub label: String,
    /// Parameter documentation.
    pub documentation: Option<String>,
}

/// LSP code action kinds.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[allow(missing_docs)]
#[non_exhaustive]
pub enum CodeActionKind {
    Empty,
    QuickFix,
    Refactor,
    RefactorExtract,
    RefactorInline,
    RefactorRewrite,
    Source,
    SourceOrganizeImports,
    SourceFixAll,
}

/// Kind of folding range.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum FoldingRangeKind {
    /// Folding range for a comment.
    Comment,
    /// Folding range for imports.
    Imports,
    /// Folding range for a region (e.g. `#region`).
    Region,
}

/// Kind of inlay hint.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum InlayHintKind {
    /// Type annotation.
    Type,
    /// Parameter name.
    Parameter,
}

/// Semantic token types.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[allow(missing_docs)]
#[non_exhaustive]
pub enum SemanticTokenType {
    Namespace,
    Type,
    Class,
    Enum,
    Interface,
    Struct,
    TypeParameter,
    Parameter,
    Variable,
    Property,
    EnumMember,
    Event,
    Function,
    Method,
    Macro,
    Keyword,
    Modifier,
    Comment,
    String,
    Number,
    Regexp,
    Operator,
}

/// Semantic token modifiers.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[allow(missing_docs)]
#[non_exhaustive]
pub enum SemanticTokenModifier {
    Declaration,
    Definition,
    Readonly,
    Static,
    Deprecated,
    Abstract,
    Async,
    Modification,
    Documentation,
    DefaultLibrary,
}

/// A change to an entire document (create, rename, delete).
#[derive(Clone, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum DocumentChange {
    /// Create a new file.
    Create {
        /// URI of the file to create.
        uri: String,
        /// Optional initial contents.
        text: Option<String>,
    },
    /// Rename an existing file.
    Rename {
        /// Old URI.
        old_uri: String,
        /// New URI.
        new_uri: String,
    },
    /// Delete a file.
    Delete {
        /// URI of the file to delete.
        uri: String,
    },
}
