use crate::rope::Rope;

impl Rope {
    /// Find the first occurrence of `pat` in the rope, returning the char index.
    pub fn find(&self, pat: &str) -> Option<usize> {
        let text = self.to_string();
        text.find(pat)
            .map(|byte_idx| text[..byte_idx].chars().count())
    }

    /// Find the last occurrence of `pat` in the rope, returning the char index.
    pub fn rfind(&self, pat: &str) -> Option<usize> {
        let text = self.to_string();
        text.rfind(pat)
            .map(|byte_idx| text[..byte_idx].chars().count())
    }

    /// Check if the rope contains `pat`.
    pub fn contains(&self, pat: &str) -> bool {
        self.to_string().contains(pat)
    }
}
