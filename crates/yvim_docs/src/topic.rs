//! Help topic data structures.

use serde::{Deserialize, Serialize};

/// A single help topic.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct HelpTopic {
    /// Unique name of the topic (e.g. `:help` or `motion_w`).
    pub name: String,
    /// Human-readable title.
    pub title: String,
    /// Help content in markdown-like format.
    pub content: String,
    /// Searchable tags.
    pub tags: Vec<String>,
    /// Related topic names.
    pub see_also: Vec<String>,
}

impl HelpTopic {
    /// Create a new help topic.
    pub fn new(
        name: impl Into<String>,
        title: impl Into<String>,
        content: impl Into<String>,
    ) -> Self {
        Self {
            name: name.into(),
            title: title.into(),
            content: content.into(),
            tags: Vec::new(),
            see_also: Vec::new(),
        }
    }

    /// Add a tag to the topic.
    pub fn with_tag(mut self, tag: impl Into<String>) -> Self {
        self.tags.push(tag.into());
        self
    }

    /// Add a related topic.
    pub fn with_see_also(mut self, topic: impl Into<String>) -> Self {
        self.see_also.push(topic.into());
        self
    }

    /// Check if the topic matches a query string.
    ///
    /// Matches against name, title, content, and tags (case-insensitive).
    pub fn matches(&self, query: &str) -> bool {
        let q = query.to_lowercase();
        self.name.to_lowercase().contains(&q)
            || self.title.to_lowercase().contains(&q)
            || self.content.to_lowercase().contains(&q)
            || self.tags.iter().any(|t| t.to_lowercase().contains(&q))
    }

    /// Check if the topic has a specific tag.
    pub fn has_tag(&self, tag: &str) -> bool {
        self.tags.iter().any(|t| t.eq_ignore_ascii_case(tag))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_topic_matches_name() {
        let topic = HelpTopic::new("motion_w", "Word motion", "Move forward by word");
        assert!(topic.matches("motion_w"));
        assert!(topic.matches("word"));
        assert!(!topic.matches("paragraph"));
    }

    #[test]
    fn test_topic_matches_tag() {
        let topic = HelpTopic::new("dd", "Delete line", "Delete current line")
            .with_tag("deletion")
            .with_tag("normal-mode");
        assert!(topic.matches("deletion"));
        assert!(topic.has_tag("deletion"));
        assert!(!topic.has_tag("insert"));
    }

    #[test]
    fn test_topic_builder() {
        let topic = HelpTopic::new("gg", "Go to top", "Go to first line")
            .with_tag("motion")
            .with_see_also("G");
        assert_eq!(topic.tags, vec!["motion"]);
        assert_eq!(topic.see_also, vec!["G"]);
    }

    #[test]
    fn test_case_insensitive_match() {
        let topic = HelpTopic::new("ZZ", "Save and quit", "Write and exit");
        assert!(topic.matches("save"));
        assert!(topic.matches("SAVE"));
        assert!(topic.matches("Quit"));
    }
}
