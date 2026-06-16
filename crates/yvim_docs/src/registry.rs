//! Help topic registry and search.

use crate::{HelpTopic, format};
use std::collections::HashMap;

/// Registry of all help topics.
pub struct HelpRegistry {
    topics: HashMap<String, HelpTopic>,
}

impl HelpRegistry {
    /// Create a new empty registry.
    pub fn new() -> Self {
        Self {
            topics: HashMap::new(),
        }
    }

    /// Register a help topic.
    ///
    /// If a topic with the same name already exists it is replaced.
    pub fn register(&mut self, topic: HelpTopic) {
        self.topics.insert(topic.name.clone(), topic);
    }

    /// Look up a topic by exact name.
    pub fn get(&self, name: &str) -> Option<&HelpTopic> {
        self.topics.get(name)
    }

    /// Search topics by a query string.
    ///
    /// Returns topics where the query matches the name, title, content, or tags.
    pub fn search(&self, query: &str) -> Vec<&HelpTopic> {
        self.topics.values().filter(|t| t.matches(query)).collect()
    }

    /// Search topics whose names start with `prefix` (case-insensitive).
    pub fn search_prefix(&self, prefix: &str) -> Vec<&HelpTopic> {
        let p = prefix.to_lowercase();
        self.topics
            .values()
            .filter(|t| t.name.to_lowercase().starts_with(&p))
            .collect()
    }

    /// Fuzzy search topic names.
    ///
    /// Returns topics whose lowercase name contains every character of `query`
    /// in order. Results are sorted so that shorter matches and matches that
    /// start earlier rank higher.
    pub fn search_fuzzy(&self, query: &str) -> Vec<&HelpTopic> {
        let q = query.to_lowercase();
        let mut scored: Vec<(i32, &HelpTopic)> = self
            .topics
            .values()
            .filter_map(|t| fuzzy_score(&t.name, &q).map(|s| (s, t)))
            .collect();
        scored.sort_by_key(|(score, _)| *score);
        scored.into_iter().map(|(_, t)| t).collect()
    }

    /// Search topics that have a specific tag.
    pub fn search_by_tag(&self, tag: &str) -> Vec<&HelpTopic> {
        self.topics.values().filter(|t| t.has_tag(tag)).collect()
    }

    /// Return all registered topic names.
    pub fn names(&self) -> Vec<&str> {
        self.topics.keys().map(|s| s.as_str()).collect()
    }

    /// Return the number of registered topics.
    pub fn len(&self) -> usize {
        self.topics.len()
    }

    /// Check if the registry is empty.
    pub fn is_empty(&self) -> bool {
        self.topics.is_empty()
    }

    /// Remove a topic by name.
    pub fn remove(&mut self, name: &str) -> Option<HelpTopic> {
        self.topics.remove(name)
    }

    /// Format a topic for display, rendering markdown-like syntax.
    pub fn format_topic(&self, name: &str, width: usize) -> Option<String> {
        self.get(name).map(|t| format::render(&t.content, width))
    }
}

impl Default for HelpRegistry {
    fn default() -> Self {
        Self::new()
    }
}

/// Score a fuzzy match of `query` against `target`.
///
/// Returns `Some(score)` if every character of `query` appears in `target` in
/// order. Lower scores are better. Returns `None` if the query cannot match.
fn fuzzy_score(target: &str, query: &str) -> Option<i32> {
    if query.is_empty() {
        return Some(0);
    }

    let target_lower = target.to_lowercase();
    let mut t_chars = target_lower.chars().enumerate();
    let mut score = 0i32;
    let mut prev_was_match = false;

    for q_char in query.chars() {
        let mut found = false;
        for (idx, t_char) in t_chars.by_ref() {
            if t_char == q_char {
                score += idx as i32;
                if idx > 0 && prev_was_match {
                    // Slight bonus for consecutive matches.
                    score -= 1;
                }
                found = true;
                prev_was_match = true;
                break;
            }
            prev_was_match = false;
        }
        if !found {
            return None;
        }
    }

    // Penalise length to prefer shorter names.
    Some(score + target.len() as i32)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_register_and_get() {
        let mut reg = HelpRegistry::new();
        let topic = HelpTopic::new("dd", "Delete line", "Delete the current line.");
        reg.register(topic);
        assert_eq!(reg.len(), 1);
        assert!(reg.get("dd").is_some());
        assert!(reg.get("yy").is_none());
    }

    #[test]
    fn test_search_by_name() {
        let mut reg = HelpRegistry::new();
        reg.register(HelpTopic::new("dw", "Delete word", "Delete a word."));
        reg.register(HelpTopic::new("cw", "Change word", "Change a word."));

        let results = reg.search("delete");
        assert_eq!(results.len(), 1);
        assert_eq!(results[0].name, "dw");
    }

    #[test]
    fn test_search_by_tag() {
        let mut reg = HelpRegistry::new();
        reg.register(HelpTopic::new("j", "Down", "Move down one line").with_tag("motion"));
        reg.register(HelpTopic::new("k", "Up", "Move up one line").with_tag("motion"));
        reg.register(HelpTopic::new("i", "Insert", "Enter insert mode").with_tag("mode"));

        let motions = reg.search_by_tag("motion");
        assert_eq!(motions.len(), 2);
    }

    #[test]
    fn test_remove() {
        let mut reg = HelpRegistry::new();
        reg.register(HelpTopic::new("x", "Delete char", ""));
        assert!(reg.remove("x").is_some());
        assert!(reg.is_empty());
    }

    #[test]
    fn test_format_topic() {
        let mut reg = HelpRegistry::new();
        reg.register(HelpTopic::new("title", "Title", "# Heading\nBody text."));
        let formatted = reg.format_topic("title", 80).unwrap();
        assert!(formatted.contains("Heading"));
        assert!(formatted.contains("Body text"));
    }

    #[test]
    fn test_search_prefix() {
        let mut reg = HelpRegistry::new();
        reg.register(HelpTopic::new("motion_w", "Word motion", ""));
        reg.register(HelpTopic::new("motion_b", "Backward word", ""));
        reg.register(HelpTopic::new("operator_d", "Delete", ""));

        let results = reg.search_prefix("motion");
        assert_eq!(results.len(), 2);
        assert!(results.iter().all(|t| t.name.starts_with("motion")));

        assert!(reg.search_prefix("MOTION").len() >= 2);
    }

    #[test]
    fn test_search_fuzzy() {
        let mut reg = HelpRegistry::new();
        reg.register(HelpTopic::new("motion_w", "Word motion", ""));
        reg.register(HelpTopic::new("motion_b", "Backward word", ""));
        reg.register(HelpTopic::new("mode_insert", "Insert mode", ""));

        let results = reg.search_fuzzy("mtnw");
        assert_eq!(results.first().map(|t| t.name.as_str()), Some("motion_w"));

        let results = reg.search_fuzzy("mdinst");
        assert_eq!(
            results.first().map(|t| t.name.as_str()),
            Some("mode_insert")
        );
    }

    #[test]
    fn test_fuzzy_score_basic() {
        assert!(fuzzy_score("motion_w", "mtnw").is_some());
        assert!(fuzzy_score("motion_w", "xyz").is_none());
        // A closer prefix match should score better (lower) than a scattered one.
        let prefix = fuzzy_score("motion_w", "moti").unwrap();
        let scattered = fuzzy_score("motion_w", "mtnw").unwrap();
        assert!(prefix < scattered);
    }
}
