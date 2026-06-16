//! File-finding options and extension lists.

use std::collections::HashSet;

/// Configuration for finding files in a project.
#[derive(Debug, Clone)]
pub struct FindOptions {
    /// Maximum depth to recurse (None = unlimited).
    pub max_depth: Option<usize>,
    /// Additional file extensions to include (empty = all).
    pub extensions: HashSet<String>,
    /// Whether to respect `.gitignore`.
    pub respect_gitignore: bool,
    /// Whether to follow symlinks.
    pub follow_links: bool,
}

impl Default for FindOptions {
    fn default() -> Self {
        Self {
            max_depth: None,
            extensions: HashSet::new(),
            respect_gitignore: true,
            follow_links: false,
        }
    }
}

/// Common source file extensions.
pub const SOURCE_EXTENSIONS: &[&str] = &[
    "rs", "py", "js", "ts", "tsx", "jsx", "go", "java", "kt", "cpp", "c", "h", "hpp", "rb", "php",
    "swift", "scala", "clj", "ex", "exs", "erl", "hs", "lua", "vim", "sh", "bash", "zsh", "fish",
    "ps1", "pl", "pm", "r", "m", "mm", "cs", "fs", "fsx", "ml", "mli", "nim", "cr", "dart",
    "groovy", "gradle", "tf", "nix", "toml", "yaml", "yml", "json", "xml", "sql", "md", "txt",
    "cfg", "ini",
];

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn default_find_options() {
        let opts = FindOptions::default();
        assert_eq!(opts.max_depth, None);
        assert!(opts.extensions.is_empty());
        assert!(opts.respect_gitignore);
        assert!(!opts.follow_links);
    }

    #[test]
    fn source_extensions_has_expected_entries() {
        assert!(SOURCE_EXTENSIONS.contains(&"rs"));
        assert!(SOURCE_EXTENSIONS.contains(&"py"));
        assert!(SOURCE_EXTENSIONS.contains(&"js"));
        assert!(SOURCE_EXTENSIONS.contains(&"md"));
        assert!(SOURCE_EXTENSIONS.contains(&"toml"));
    }

    #[test]
    fn source_extensions_have_no_duplicates() {
        let mut seen = std::collections::HashSet::new();
        for ext in SOURCE_EXTENSIONS {
            assert!(seen.insert(*ext), "duplicate extension: {ext}");
        }
    }
}
