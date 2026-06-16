//! Fuzzy matching scorer.

/// Scorer trait for fuzzy matching.
pub trait Scorer: Send + Sync {
    fn score(&self, query: &str, candidate: &str) -> Option<f64>;
    fn match_indices(&self, query: &str, candidate: &str) -> Option<Vec<usize>>;
}

/// fzf-style scorer with bonus-based scoring.
pub struct FzfScorer;

impl Scorer for FzfScorer {
    fn score(&self, query: &str, candidate: &str) -> Option<f64> {
        let indices = self.match_indices(query, candidate)?;
        let mut score = 0.0;
        let chars: Vec<char> = candidate.chars().collect();
        for (i, &idx) in indices.iter().enumerate() {
            let mut bonus = 1.0;
            if idx == 0 {
                bonus += 3.0;
            } else if idx > 0 {
                let prev = chars[idx - 1];
                if prev == '/'
                    || prev == '\\'
                    || prev == '-'
                    || prev == '_'
                    || prev == '.'
                    || prev == ' '
                {
                    bonus += 2.0;
                }
                if prev.is_lowercase() && chars[idx].is_uppercase() {
                    bonus += 1.5;
                }
            }
            // Consecutive bonus
            if i > 0 && idx == indices[i - 1] + 1 {
                bonus += 1.0;
            }
            score += bonus;
        }
        Some(score)
    }

    fn match_indices(&self, query: &str, candidate: &str) -> Option<Vec<usize>> {
        let q_chars: Vec<char> = query.chars().collect();
        let c_chars: Vec<char> = candidate.chars().collect();
        let mut indices = Vec::new();
        let mut q_idx = 0;
        let mut c_idx = 0;
        while q_idx < q_chars.len() && c_idx < c_chars.len() {
            if q_chars[q_idx].to_lowercase().next() == c_chars[c_idx].to_lowercase().next() {
                indices.push(c_idx);
                q_idx += 1;
            }
            c_idx += 1;
        }
        if q_idx == q_chars.len() {
            Some(indices)
        } else {
            None
        }
    }
}
