//! Completion item types.

pub use yvim_core::CompletionItemKind;
pub use yvim_snippets::ExpandedSnippet;

/// A single completion suggestion.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CompletionItem {
    /// The text to insert.
    pub label: String,
    /// Additional description (e.g. type info).
    pub detail: Option<String>,
    /// The kind of completion.
    pub kind: CompletionItemKind,
    /// Optional text to insert if different from the label.
    pub insert_text: Option<String>,
    /// Expanded snippet information, populated when the completion uses the
    /// LSP snippet format.
    pub expanded_snippet: Option<ExpandedSnippet>,
}

impl CompletionItem {
    /// Create a new completion item.
    #[must_use]
    pub fn new(label: impl Into<String>, kind: CompletionItemKind) -> Self {
        Self {
            label: label.into(),
            detail: None,
            kind,
            insert_text: None,
            expanded_snippet: None,
        }
    }

    /// Set the detail field.
    #[must_use]
    pub fn with_detail(mut self, detail: impl Into<String>) -> Self {
        self.detail = Some(detail.into());
        self
    }

    /// Set the insert text field.
    #[must_use]
    pub fn with_insert_text(mut self, insert_text: impl Into<String>) -> Self {
        self.insert_text = Some(insert_text.into());
        self
    }

    /// Set the expanded snippet field.
    #[must_use]
    pub fn with_expanded_snippet(mut self, expanded: ExpandedSnippet) -> Self {
        self.expanded_snippet = Some(expanded);
        self
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn new_completion_item_has_expected_defaults() {
        let item = CompletionItem::new("foo", CompletionItemKind::Function);
        assert_eq!(item.label, "foo");
        assert_eq!(item.kind, CompletionItemKind::Function);
        assert!(item.detail.is_none());
        assert!(item.insert_text.is_none());
        assert!(item.expanded_snippet.is_none());
    }

    #[test]
    fn builder_methods_chain() {
        let expanded = ExpandedSnippet {
            text: "expanded".into(),
            tab_stops: vec![],
        };
        let item = CompletionItem::new("label", CompletionItemKind::Snippet)
            .with_detail("detail")
            .with_insert_text("insert")
            .with_expanded_snippet(expanded.clone());
        assert_eq!(item.detail, Some("detail".to_string()));
        assert_eq!(item.insert_text, Some("insert".to_string()));
        assert_eq!(item.expanded_snippet, Some(expanded));
    }

    #[test]
    fn equality_is_structural() {
        let base = CompletionItem::new("foo", CompletionItemKind::Text);
        let with_detail = base.clone().with_detail("x");
        assert_ne!(base, with_detail);

        let same = CompletionItem::new("foo", CompletionItemKind::Text);
        assert_eq!(base, same);
    }
}
