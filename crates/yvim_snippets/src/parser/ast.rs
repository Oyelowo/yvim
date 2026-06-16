//! AST types for LSP snippets.

/// A parsed snippet element.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Element {
    /// Plain text fragment.
    Text(String),
    /// Tab stop (possibly with placeholder content).
    TabStop {
        /// Tab stop number (0 = final cursor position).
        id: u32,
        /// Placeholder elements (may be nested).
        placeholder: Vec<Element>,
    },
    /// Choice between several options.
    Choice {
        /// Tab stop number.
        id: u32,
        /// Available options.
        options: Vec<String>,
    },
    /// Variable reference.
    Variable {
        /// Variable name (e.g. `TM_FILENAME`).
        name: String,
        /// Default value if the variable is not defined.
        default: Option<Vec<Element>>,
        /// Regex transform.
        transform: Option<Transform>,
    },
}

/// A regex transform applied to a variable.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Transform {
    /// The regex pattern.
    pub regex: String,
    /// Replacement string (may contain `$1`, `${1}`, etc.).
    pub replacement: String,
    /// Regex options (e.g. `g`, `i`).
    pub options: String,
}

/// A fully parsed snippet.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Snippet {
    /// Top-level elements.
    pub elements: Vec<Element>,
}

impl Snippet {
    /// Create a snippet from its AST elements.
    #[must_use]
    pub fn new(elements: Vec<Element>) -> Self {
        Self { elements }
    }
}
