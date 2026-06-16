//! Ex command history with up/down navigation.

/// Stores executed Ex commands and supports recall with up/down arrows.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct CommandHistory {
    entries: Vec<String>,
    /// None means the user is at a new prompt; Some(index) points into entries.
    position: Option<usize>,
}

impl CommandHistory {
    /// Create an empty history.
    pub fn new() -> Self {
        Self::default()
    }

    /// Add a command to the history, avoiding consecutive duplicates.
    pub fn add(&mut self, command: String) {
        if command.trim().is_empty() {
            return;
        }
        if self.entries.last().map(|s| s.as_str()) != Some(command.trim()) {
            self.entries.push(command.trim().to_string());
        }
        self.position = None;
    }

    /// Move one entry back (up arrow) and return the command at that position.
    pub fn previous_entry(&mut self) -> Option<&str> {
        if self.entries.is_empty() {
            return None;
        }
        let idx = match self.position {
            Some(p) => p.saturating_sub(1),
            None => self.entries.len() - 1,
        };
        self.position = Some(idx);
        self.entries.get(idx).map(|s| s.as_str())
    }

    /// Move one entry forward (down arrow) and return the command at that position.
    pub fn next_entry(&mut self) -> Option<&str> {
        let idx = match self.position {
            Some(p) => p + 1,
            None => return None,
        };
        if idx >= self.entries.len() {
            self.position = None;
            return None;
        }
        self.position = Some(idx);
        self.entries.get(idx).map(|s| s.as_str())
    }

    /// Reset the recall position so the next arrow starts from the latest entry.
    pub fn reset_position(&mut self) {
        self.position = None;
    }

    /// Search history for the most recent command containing `prefix`.
    pub fn search_prefix(&self, prefix: &str) -> Option<&str> {
        self.entries
            .iter()
            .rev()
            .find(|cmd| cmd.starts_with(prefix))
            .map(|s| s.as_str())
    }

    /// Return the number of stored commands.
    pub fn len(&self) -> usize {
        self.entries.len()
    }

    /// Whether the history is empty.
    pub fn is_empty(&self) -> bool {
        self.entries.is_empty()
    }

    /// Return all entries in chronological order.
    pub fn entries(&self) -> &[String] {
        &self.entries
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_add_and_recall() {
        let mut h = CommandHistory::new();
        h.add("w".to_string());
        h.add("q".to_string());
        assert_eq!(h.previous_entry(), Some("q"));
        assert_eq!(h.previous_entry(), Some("w"));
        assert_eq!(h.previous_entry(), Some("w"));
    }

    #[test]
    fn test_next_returns_to_prompt() {
        let mut h = CommandHistory::new();
        h.add("a".to_string());
        h.add("b".to_string());
        h.previous_entry();
        h.previous_entry();
        assert_eq!(h.next_entry(), Some("b"));
        assert_eq!(h.next_entry(), None);
        assert_eq!(h.next_entry(), None);
    }

    #[test]
    fn test_empty_history() {
        let mut h = CommandHistory::new();
        assert!(h.previous_entry().is_none());
        assert!(h.next_entry().is_none());
    }

    #[test]
    fn test_add_ignores_consecutive_duplicates() {
        let mut h = CommandHistory::new();
        h.add("w".to_string());
        h.add("w".to_string());
        h.add("w".to_string());
        assert_eq!(h.len(), 1);
    }

    #[test]
    fn test_add_ignores_whitespace() {
        let mut h = CommandHistory::new();
        h.add("   ".to_string());
        assert!(h.is_empty());
    }

    #[test]
    fn test_search_prefix() {
        let mut h = CommandHistory::new();
        h.add("e foo.txt".to_string());
        h.add("w".to_string());
        h.add("e bar.txt".to_string());
        assert_eq!(h.search_prefix("e "), Some("e bar.txt"));
        assert_eq!(h.search_prefix("x"), None);
    }

    #[test]
    fn test_previous_does_not_underflow() {
        let mut h = CommandHistory::new();
        h.add("only".to_string());
        assert_eq!(h.previous_entry(), Some("only"));
        assert_eq!(h.previous_entry(), Some("only"));
        assert_eq!(h.previous_entry(), Some("only"));
    }

    #[test]
    fn test_reset_position() {
        let mut h = CommandHistory::new();
        h.add("a".to_string());
        h.add("b".to_string());
        h.previous_entry();
        h.reset_position();
        assert_eq!(h.next_entry(), None);
    }

    #[test]
    fn test_add_trims_whitespace() {
        let mut h = CommandHistory::new();
        h.add("  spaced  ".to_string());
        assert_eq!(h.entries(), &["spaced".to_string()]);
    }

    #[test]
    fn test_non_consecutive_duplicates_allowed() {
        let mut h = CommandHistory::new();
        h.add("w".to_string());
        h.add("q".to_string());
        h.add("w".to_string());
        assert_eq!(h.len(), 3);
    }
}

#[cfg(test)]
mod prop_tests {
    use super::CommandHistory;
    use quickcheck::{TestResult, quickcheck};

    #[test]
    fn prop_empty_or_whitespace_input_is_ignored() {
        fn prop(s: String) -> bool {
            let mut h = CommandHistory::new();
            h.add(s.clone());
            if s.trim().is_empty() {
                h.is_empty()
            } else {
                !h.is_empty()
            }
        }
        quickcheck(prop as fn(String) -> bool);
    }

    #[test]
    fn prop_consecutive_duplicates_collapse() {
        fn prop(cmd: String) -> TestResult {
            if cmd.trim().is_empty() {
                return TestResult::discard();
            }
            let mut h = CommandHistory::new();
            h.add(cmd.clone());
            h.add(cmd.clone());
            h.add(cmd.clone());
            TestResult::from_bool(h.len() == 1)
        }
        quickcheck(prop as fn(String) -> TestResult);
    }

    #[test]
    fn prop_previous_next_symmetry() {
        fn prop(commands: Vec<String>) -> TestResult {
            if commands.is_empty() {
                return TestResult::discard();
            }
            let mut h = CommandHistory::new();
            for c in &commands {
                h.add(c.clone());
            }
            if h.is_empty() {
                return TestResult::discard();
            }

            let mut up_entries = Vec::new();
            for _ in 0..h.len() {
                if let Some(e) = h.previous_entry() {
                    up_entries.push(e.to_string());
                }
            }
            let expected: Vec<String> = h.entries().iter().rev().cloned().collect();

            // Return to the prompt from the oldest entry.
            let mut down_count = 0usize;
            while h.next_entry().is_some() {
                down_count += 1;
            }

            TestResult::from_bool(
                up_entries == expected
                    && down_count == h.len().saturating_sub(1)
                    && h.position.is_none(),
            )
        }
        quickcheck(prop as fn(Vec<String>) -> TestResult);
    }

    #[test]
    fn prop_position_is_valid_or_none() {
        fn prop(commands: Vec<String>, previous_clicks: u8, next_clicks: u8) -> TestResult {
            let mut h = CommandHistory::new();
            for c in &commands {
                h.add(c.clone());
            }
            for _ in 0..previous_clicks {
                h.previous_entry();
            }
            for _ in 0..next_clicks {
                h.next_entry();
            }
            TestResult::from_bool(h.position.map_or(true, |p| p < h.len()))
        }
        quickcheck(prop as fn(Vec<String>, u8, u8) -> TestResult);
    }
}
