use crate::error::TreesitterError;
use crate::tree::SyntaxTree;
use tracing::trace;

/// A language identifier.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Language {
    /// Rust.
    Rust,
    /// Python.
    Python,
    /// JavaScript.
    JavaScript,
    /// TypeScript.
    TypeScript,
    /// C.
    C,
    /// C++.
    Cpp,
    /// Go.
    Go,
}

impl Language {
    /// Try to detect a language from a file path.
    pub fn from_path(path: &str) -> Option<Self> {
        let path = path.to_lowercase();
        if path.ends_with(".rs") {
            Some(Language::Rust)
        } else if path.ends_with(".py") {
            Some(Language::Python)
        } else if path.ends_with(".js") || path.ends_with(".jsx") {
            Some(Language::JavaScript)
        } else if path.ends_with(".ts") || path.ends_with(".tsx") {
            Some(Language::TypeScript)
        } else if path.ends_with(".c") || path.ends_with(".h") {
            Some(Language::C)
        } else if path.ends_with(".cpp") || path.ends_with(".cc") || path.ends_with(".hpp") {
            Some(Language::Cpp)
        } else if path.ends_with(".go") {
            Some(Language::Go)
        } else {
            None
        }
    }
}

/// A wrapper around a tree-sitter parser.
///
/// This stub implementation provides the API surface without
/// requiring actual tree-sitter grammar binaries.
#[derive(Clone, Debug, Default)]
pub struct TreeSitterParser {
    language: Option<Language>,
}

impl TreeSitterParser {
    /// Create a new parser for the given language.
    #[must_use]
    pub fn new(language: Language) -> Self {
        trace!("creating parser for {:?}", language);
        Self {
            language: Some(language),
        }
    }

    /// Try to create a parser from a file path.
    ///
    /// # Errors
    ///
    /// Returns [`TreesitterError::GrammarUnavailable`] if the path
    /// does not match any known language.
    pub fn from_path(path: &str) -> Result<Self, TreesitterError> {
        match Language::from_path(path) {
            Some(lang) => Ok(Self::new(lang)),
            None => Err(TreesitterError::GrammarUnavailable(path.to_string())),
        }
    }

    /// Parse source text into a syntax tree.
    ///
    /// # Errors
    ///
    /// Returns [`TreesitterError::NoParser`] if no language is set.
    pub fn parse(&self, source: &str) -> Result<SyntaxTree, TreesitterError> {
        trace!("parsing {} bytes", source.len());
        match self.language {
            Some(lang) => Ok(SyntaxTree::mock(lang, source)),
            None => Err(TreesitterError::NoParser),
        }
    }

    /// Returns `true` if a grammar is available for this language.
    pub fn is_available(&self) -> bool {
        self.language.is_some()
    }

    /// Get the configured language.
    pub fn language(&self) -> Option<Language> {
        self.language
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn detect_rust() {
        assert_eq!(Language::from_path("main.rs"), Some(Language::Rust));
    }

    #[test]
    fn detect_python() {
        assert_eq!(Language::from_path("script.py"), Some(Language::Python));
    }

    #[test]
    fn detect_unknown() {
        assert_eq!(Language::from_path("file.unknown"), None);
    }

    #[test]
    fn parse_mock_tree() {
        let parser = TreeSitterParser::new(Language::Rust);
        let tree = parser.parse("fn main() {}").unwrap();
        assert_eq!(tree.language, Language::Rust);
        assert_eq!(tree.root.kind, "source_file");
    }

    #[test]
    fn fallback_when_unavailable() {
        let parser = TreeSitterParser::default();
        assert!(!parser.is_available());
        assert!(parser.parse("").is_err());
    }

    #[test]
    fn detect_all_languages() {
        assert_eq!(Language::from_path("main.rs"), Some(Language::Rust));
        assert_eq!(Language::from_path("script.py"), Some(Language::Python));
        assert_eq!(Language::from_path("app.js"), Some(Language::JavaScript));
        assert_eq!(Language::from_path("app.jsx"), Some(Language::JavaScript));
        assert_eq!(Language::from_path("app.ts"), Some(Language::TypeScript));
        assert_eq!(Language::from_path("app.tsx"), Some(Language::TypeScript));
        assert_eq!(Language::from_path("main.c"), Some(Language::C));
        assert_eq!(Language::from_path("main.h"), Some(Language::C));
        assert_eq!(Language::from_path("main.cpp"), Some(Language::Cpp));
        assert_eq!(Language::from_path("main.cc"), Some(Language::Cpp));
        assert_eq!(Language::from_path("main.hpp"), Some(Language::Cpp));
        assert_eq!(Language::from_path("main.go"), Some(Language::Go));
    }

    #[test]
    fn detect_case_insensitive() {
        assert_eq!(Language::from_path("MAIN.RS"), Some(Language::Rust));
        assert_eq!(Language::from_path("Lib.PY"), Some(Language::Python));
        assert_eq!(Language::from_path("App.TSX"), Some(Language::TypeScript));
        assert_eq!(Language::from_path("App.CPP"), Some(Language::Cpp));
    }

    #[test]
    fn detect_unknown_extensions() {
        assert_eq!(Language::from_path("file.unknown"), None);
        assert_eq!(Language::from_path("README.md"), None);
        assert_eq!(Language::from_path(""), None);
        assert_eq!(Language::from_path("rs"), None);
        // A known extension appearing only as a middle suffix should not match.
        assert_eq!(Language::from_path("archive.rs.tar"), None);
    }

    #[test]
    fn from_path_known() {
        let parser = TreeSitterParser::from_path("src/main.rs").unwrap();
        assert!(parser.is_available());
        assert_eq!(parser.language(), Some(Language::Rust));
    }

    #[test]
    fn from_path_unknown() {
        let err = TreeSitterParser::from_path("file.xyz").unwrap_err();
        match err {
            TreesitterError::GrammarUnavailable(path) => assert_eq!(path, "file.xyz"),
            other => panic!("expected GrammarUnavailable, got {:?}", other),
        }
    }

    #[test]
    fn new_parser_roundtrip() {
        let parser = TreeSitterParser::new(Language::Go);
        assert!(parser.is_available());
        assert_eq!(parser.language(), Some(Language::Go));
    }

    #[test]
    fn parse_all_languages() {
        for lang in [
            Language::Rust,
            Language::Python,
            Language::JavaScript,
            Language::TypeScript,
            Language::C,
            Language::Cpp,
            Language::Go,
        ] {
            let parser = TreeSitterParser::new(lang);
            let tree = parser.parse("example source").unwrap();
            assert_eq!(tree.language, lang);
            assert_eq!(tree.root.kind, "source_file");
            assert_eq!(tree.source, "example source");
        }
    }

    #[test]
    fn parse_empty_source() {
        let parser = TreeSitterParser::new(Language::Rust);
        let tree = parser.parse("").unwrap();
        assert_eq!(tree.root.kind, "source_file");
        assert_eq!(tree.root.start_byte, 0);
        assert_eq!(tree.root.end_byte, 0);
        // The mock Rust builder still injects a `module` child for empty input.
        assert!(
            tree.root
                .children
                .iter()
                .any(|n| n.kind == "module" && n.end_byte == 0)
        );
    }

    #[test]
    fn parse_default_returns_no_parser() {
        let parser = TreeSitterParser::default();
        let err = parser.parse("anything").unwrap_err();
        assert!(matches!(err, TreesitterError::NoParser));
        assert_eq!(err.to_string(), "no parser configured");
    }

    #[test]
    fn parse_preserves_metadata() {
        fn prop(lang_idx: u8, source: String) -> bool {
            let lang = match lang_idx % 7 {
                0 => Language::Rust,
                1 => Language::Python,
                2 => Language::JavaScript,
                3 => Language::TypeScript,
                4 => Language::C,
                5 => Language::Cpp,
                _ => Language::Go,
            };
            let parser = TreeSitterParser::new(lang);
            let tree = parser.parse(&source).unwrap();
            tree.language == lang
                && tree.source == source
                && tree.root.kind == "source_file"
                && tree.root.end_byte == source.len()
        }
        quickcheck::quickcheck(prop as fn(u8, String) -> bool);
    }
}
