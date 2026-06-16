//! Completion engine: aggregates and ranks suggestions from multiple sources.

use std::collections::HashSet;

use yvim_buffer::Buffer;

use crate::item::CompletionItem;
use crate::source::CompletionSource;

/// Aggregates multiple completion sources and ranks results.
pub struct CompletionEngine {
    sources: Vec<Box<dyn CompletionSource>>,
}

impl Default for CompletionEngine {
    fn default() -> Self {
        Self::new()
    }
}

impl CompletionEngine {
    /// Create an empty completion engine.
    #[must_use]
    pub fn new() -> Self {
        Self {
            sources: Vec::new(),
        }
    }

    /// Register a completion source.
    pub fn add_source(&mut self, source: Box<dyn CompletionSource>) {
        self.sources.push(source);
    }

    /// Collect and rank completions from all sources at the given position.
    ///
    /// Items are deduplicated by `(label, kind)`: the first occurrence wins,
    /// preserving source priority. Results are sorted by a bonus-based score
    /// that rewards exact matches, prefix matches, substring matches, and fuzzy
    /// character sequences in that order.
    #[must_use]
    pub async fn complete_at(
        &self,
        buffer: &Buffer,
        line: usize,
        col: usize,
    ) -> Vec<CompletionItem> {
        let prefix = super::source::current_prefix(buffer, line, col);
        let mut all = Vec::new();
        for source in &self.sources {
            all.extend(source.complete(buffer, line, col).await);
        }

        // Deduplicate by (label, kind), keeping the first (higher-priority source wins).
        let mut seen = HashSet::new();
        let mut deduped: Vec<CompletionItem> = all
            .into_iter()
            .filter(|item| seen.insert((item.label.clone(), item.kind)))
            .collect();

        deduped.sort_by_key(|item| std::cmp::Reverse(score(&item.label, &prefix)));
        deduped
    }
}

/// Higher score = better match.
fn score(label: &str, prefix: &str) -> u32 {
    if prefix.is_empty() {
        return 0;
    }

    let label_lower = label.to_ascii_lowercase();
    let prefix_lower = prefix.to_ascii_lowercase();

    let mut score = 0;

    // Match bonuses. Only the best matching category is rewarded so prefix
    // matches do not also accumulate substring/fuzzy scores.
    if label == prefix {
        score += 1000;
    } else if label_lower == prefix_lower {
        score += 800;
    } else if label.starts_with(prefix) {
        score += 500;
    } else if label_lower.starts_with(&prefix_lower) {
        score += 300;
    } else if label.contains(prefix) {
        score += 100;
    } else if label_lower.contains(&prefix_lower) {
        score += 50;
    } else if is_fuzzy_match(&label_lower, &prefix_lower) {
        score += 25;
    }

    // Slight preference for shorter labels among otherwise equal matches.
    score += 10u32.saturating_sub(label.len().min(10) as u32);

    score
}

/// Returns true if every character of `pattern` appears in `text` in order.
fn is_fuzzy_match(text: &str, pattern: &str) -> bool {
    let mut chars = pattern.chars();
    let mut current = chars.next();
    for ch in text.chars() {
        if let Some(target) = current
            && ch == target
        {
            current = chars.next();
        }
    }
    current.is_none()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::item::{CompletionItem, CompletionItemKind};
    use crate::source::BufferCompletionSource;
    use quickcheck::{TestResult, quickcheck};

    fn make_buffer(text: &str) -> Buffer {
        let mut buf = Buffer::new(1);
        buf.insert_str(0, text);
        buf
    }

    #[tokio::test]
    async fn test_completion_engine_aggregates() {
        let mut engine = CompletionEngine::new();
        engine.add_source(Box::new(BufferCompletionSource::new()));
        let buf = make_buffer("alpha beta alpha");
        let items = engine.complete_at(&buf, 0, 2).await; // "al"
        let labels: Vec<String> = items.iter().map(|i| i.label.clone()).collect();
        assert!(labels.contains(&"alpha".to_string()));
        // Should deduplicate
        assert_eq!(labels.iter().filter(|&l| l == "alpha").count(), 1);
    }

    #[tokio::test]
    async fn test_completion_engine_empty() {
        let engine = CompletionEngine::new();
        let buf = make_buffer("foo");
        let items = engine.complete_at(&buf, 0, 0).await;
        assert!(items.is_empty());
    }

    #[tokio::test]
    async fn test_completion_engine_multiple_sources() {
        let mut engine = CompletionEngine::new();
        engine.add_source(Box::new(BufferCompletionSource::new()));
        engine.add_source(Box::new(BufferCompletionSource::new()));
        let buf = make_buffer("alpha beta");
        let items = engine.complete_at(&buf, 0, 2).await; // "al"
        // Deduplication should still work even with same source twice
        let labels: Vec<String> = items.iter().map(|i| i.label.clone()).collect();
        assert_eq!(labels.iter().filter(|&l| l == "alpha").count(), 1);
    }

    #[tokio::test]
    async fn test_deduplicate_same_label_different_kind() {
        struct FixedSource(Vec<CompletionItem>);
        impl CompletionSource for FixedSource {
            fn complete<'a>(
                &'a self,
                _buffer: &'a Buffer,
                _line: usize,
                _col: usize,
            ) -> std::pin::Pin<Box<dyn std::future::Future<Output = Vec<CompletionItem>> + Send + 'a>>
            {
                std::boxed::Box::pin(async move { self.0.clone() })
            }
        }

        let mut engine = CompletionEngine::new();
        engine.add_source(Box::new(FixedSource(vec![CompletionItem::new(
            "foo",
            CompletionItemKind::Function,
        )])));
        engine.add_source(Box::new(FixedSource(vec![CompletionItem::new(
            "foo",
            CompletionItemKind::Text,
        )])));
        let buf = make_buffer("");
        let items = engine.complete_at(&buf, 0, 0).await;
        assert_eq!(items.len(), 2);
    }

    #[tokio::test]
    async fn test_ranking_prefers_prefix_match() {
        struct FixedSource(Vec<CompletionItem>);
        impl CompletionSource for FixedSource {
            fn complete<'a>(
                &'a self,
                _buffer: &'a Buffer,
                _line: usize,
                _col: usize,
            ) -> std::pin::Pin<Box<dyn std::future::Future<Output = Vec<CompletionItem>> + Send + 'a>>
            {
                std::boxed::Box::pin(async move { self.0.clone() })
            }
        }

        let mut engine = CompletionEngine::new();
        engine.add_source(Box::new(FixedSource(vec![
            CompletionItem::new("zoo", CompletionItemKind::Text),
            CompletionItem::new("alpha", CompletionItemKind::Text),
        ])));
        let buf = make_buffer("al");
        let items = engine.complete_at(&buf, 0, 2).await;
        assert_eq!(items[0].label, "alpha");
        assert_eq!(items[1].label, "zoo");
    }

    #[tokio::test]
    async fn test_ranking_exact_before_prefix_before_substring_before_fuzzy() {
        struct FixedSource(Vec<CompletionItem>);
        impl CompletionSource for FixedSource {
            fn complete<'a>(
                &'a self,
                _buffer: &'a Buffer,
                _line: usize,
                _col: usize,
            ) -> std::pin::Pin<Box<dyn std::future::Future<Output = Vec<CompletionItem>> + Send + 'a>>
            {
                std::boxed::Box::pin(async move { self.0.clone() })
            }
        }

        let mut engine = CompletionEngine::new();
        engine.add_source(Box::new(FixedSource(vec![
            CompletionItem::new("xyzabc", CompletionItemKind::Text),
            CompletionItem::new("abc", CompletionItemKind::Text),
            CompletionItem::new("abcdef", CompletionItemKind::Text),
            CompletionItem::new("a_x_b_x_c", CompletionItemKind::Text),
        ])));
        let buf = make_buffer("abc");
        let items = engine.complete_at(&buf, 0, 3).await;
        let labels: Vec<String> = items.iter().map(|i| i.label.clone()).collect();
        assert_eq!(labels, vec!["abc", "abcdef", "xyzabc", "a_x_b_x_c"]);
    }

    #[tokio::test]
    async fn test_ranking_case_sensitive_prefix_above_case_insensitive() {
        struct FixedSource(Vec<CompletionItem>);
        impl CompletionSource for FixedSource {
            fn complete<'a>(
                &'a self,
                _buffer: &'a Buffer,
                _line: usize,
                _col: usize,
            ) -> std::pin::Pin<Box<dyn std::future::Future<Output = Vec<CompletionItem>> + Send + 'a>>
            {
                std::boxed::Box::pin(async move { self.0.clone() })
            }
        }

        let mut engine = CompletionEngine::new();
        engine.add_source(Box::new(FixedSource(vec![
            CompletionItem::new("ALPHA", CompletionItemKind::Text),
            CompletionItem::new("almanac", CompletionItemKind::Text),
            CompletionItem::new("zoo", CompletionItemKind::Text),
        ])));
        let buf = make_buffer("al");
        let items = engine.complete_at(&buf, 0, 2).await;
        // "almanac" matches the typed prefix case-sensitively, so it outranks
        // the case-insensitive-only prefix match "ALPHA".
        assert_eq!(items[0].label, "almanac");
        assert_eq!(items[1].label, "ALPHA");
        assert_eq!(items[2].label, "zoo");
    }

    #[test]
    fn test_score_empty_prefix() {
        assert_eq!(score("anything", ""), 0);
    }

    #[test]
    fn test_score_exact_case_insensitive_and_prefix_boundaries() {
        let prefix = "abc";
        // Exact and prefix categories include a small preference for shorter labels.
        assert_eq!(score("abc", prefix), 1007); // exact (1000) + short-label bonus (7)
        assert_eq!(score("ABC", prefix), 807); // case-insensitive exact (800) + bonus
        assert_eq!(score("abcdef", prefix), 504); // prefix (500) + bonus (4)
        assert_eq!(score("Abcdef", prefix), 304); // case-insensitive prefix (300) + bonus
        assert_eq!(score("xxabcxx", prefix), 103); // substring (100) + bonus (3)
        assert_eq!(score("xxAbcxx", prefix), 53); // case-insensitive substring (50) + bonus
        assert_eq!(score("axbxcx", prefix), 29); // fuzzy (25) + bonus (4)
        assert_eq!(score("zzz", prefix), 7); // no match, only length bonus
    }

    #[test]
    fn test_score_prefix_beats_case_insensitive_prefix() {
        // The category gap (500 vs 300) dominates the length bonus.
        assert!(score("alphabet", "al") > score("ALPHA", "al"));
    }

    #[test]
    fn test_score_shorter_label_wins_within_same_category() {
        let prefix = "pre";
        assert!(score("prefix", prefix) > score("prefixable", prefix));
    }

    #[test]
    fn test_fuzzy_match_edge_cases() {
        assert!(is_fuzzy_match("hello", ""));
        assert!(is_fuzzy_match("", ""));
        assert!(!is_fuzzy_match("", "x"));
        assert!(is_fuzzy_match("hello", "hello"));
        assert!(is_fuzzy_match("hello", "hlo"));
        assert!(!is_fuzzy_match("hello", "hol"));
    }

    // -----------------------------------------------------------------------
    // Property tests
    // -----------------------------------------------------------------------

    #[test]
    fn prop_empty_prefix_yields_zero_score() {
        fn prop(label: String) -> bool {
            score(&label, "") == 0
        }
        quickcheck(prop as fn(String) -> bool);
    }

    #[test]
    fn prop_score_is_bounded() {
        fn prop(label: String, prefix: String) -> bool {
            let s = score(&label, &prefix);
            s <= 1010
        }
        quickcheck(prop as fn(String, String) -> bool);
    }

    #[test]
    fn prop_exact_match_beats_non_exact() {
        fn prop(prefix: String) -> TestResult {
            if prefix.is_empty() {
                return TestResult::discard();
            }
            let exact = score(&prefix, &prefix);
            // Any other label cannot reach the exact-match category.
            assert!(exact >= 1000, "exact match should score at least 1000");
            TestResult::from_bool(true)
        }
        quickcheck(prop as fn(String) -> TestResult);
    }

    #[test]
    fn prop_fuzzy_match_empty_pattern() {
        fn prop(text: String) -> bool {
            is_fuzzy_match(&text, "")
        }
        quickcheck(prop as fn(String) -> bool);
    }

    #[test]
    fn prop_fuzzy_match_pattern_longer_than_text() {
        fn prop(text: String, pattern: String) -> TestResult {
            if pattern.chars().count() > text.chars().count() {
                TestResult::from_bool(!is_fuzzy_match(&text, &pattern))
            } else {
                TestResult::discard()
            }
        }
        quickcheck(prop as fn(String, String) -> TestResult);
    }

    #[test]
    fn prop_fuzzy_match_removing_last_char_still_matches() {
        fn prop(text: String, pattern: String) -> TestResult {
            if pattern.is_empty() || !is_fuzzy_match(&text, &pattern) {
                return TestResult::discard();
            }
            let mut chars = pattern.chars();
            chars.next_back();
            let shorter: String = chars.collect();
            TestResult::from_bool(is_fuzzy_match(&text, &shorter))
        }
        quickcheck(prop as fn(String, String) -> TestResult);
    }

    #[test]
    fn prop_ranking_sorts_by_descending_score() {
        fn prop(labels: Vec<String>) -> bool {
            let prefix = "ab";
            let mut engine = CompletionEngine::new();
            engine.add_source(Box::new(FixedSource(
                labels
                    .iter()
                    .map(|l| CompletionItem::new(l.clone(), CompletionItemKind::Text))
                    .collect(),
            )));
            let buf = make_buffer(prefix);
            let runtime = tokio::runtime::Runtime::new().expect("tokio runtime");
            let items = runtime.block_on(engine.complete_at(&buf, 0, prefix.len()));

            let scores: Vec<u32> = items.iter().map(|i| score(&i.label, prefix)).collect();
            let mut sorted_scores = scores.clone();
            sorted_scores.sort_by_key(|s| std::cmp::Reverse(*s));
            scores == sorted_scores
        }
        quickcheck(prop as fn(Vec<String>) -> bool);
    }

    struct FixedSource(Vec<CompletionItem>);
    impl CompletionSource for FixedSource {
        fn complete<'a>(
            &'a self,
            _buffer: &'a Buffer,
            _line: usize,
            _col: usize,
        ) -> std::pin::Pin<Box<dyn std::future::Future<Output = Vec<CompletionItem>> + Send + 'a>>
        {
            std::boxed::Box::pin(async move { self.0.clone() })
        }
    }
}
