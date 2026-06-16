use crate::pattern::SyntaxPattern;

/// A complete syntax definition for a language.
#[derive(Clone, Debug)]
pub struct SyntaxDefinition {
    /// Language name.
    pub name: String,
    /// File extensions associated with this language.
    pub extensions: Vec<String>,
    /// Syntax matching patterns.
    pub patterns: Vec<SyntaxPattern>,
}

impl SyntaxDefinition {
    /// Create a new syntax definition.
    #[must_use]
    pub fn new(name: impl Into<String>) -> Self {
        Self {
            name: name.into(),
            extensions: Vec::new(),
            patterns: Vec::new(),
        }
    }

    /// Add a file extension.
    pub fn add_extension(&mut self, ext: impl Into<String>) {
        self.extensions.push(ext.into());
    }

    /// Add a syntax pattern.
    pub fn add_pattern(&mut self, pattern: SyntaxPattern) {
        self.patterns.push(pattern);
    }

    /// Check if a file path matches this language.
    pub fn matches_path(&self, path: &str) -> bool {
        let lower = path.to_lowercase();
        self.extensions
            .iter()
            .any(|ext| lower.ends_with(&format!(".{}", ext)))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn matches_path() {
        let mut def = SyntaxDefinition::new("rust");
        def.add_extension("rs");
        assert!(def.matches_path("main.rs"));
        assert!(!def.matches_path("main.py"));
    }
}
