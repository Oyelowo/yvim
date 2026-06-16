use regex::Regex;
use std::sync::Arc;
use yvim_colors::HighlightGroup;

/// A single syntax matching pattern.
#[derive(Clone, Debug)]
pub struct SyntaxPattern {
    /// Compiled regular expression.
    pub regex: Arc<Regex>,
    /// Highlight group to apply on match.
    pub group: HighlightGroup,
    /// Priority for overlapping matches (higher wins).
    pub priority: i32,
    /// Optional region start marker.
    pub region_start: Option<String>,
    /// Optional region end marker.
    pub region_end: Option<String>,
}

impl SyntaxPattern {
    /// Create a new syntax pattern.
    ///
    /// # Errors
    ///
    /// Returns a [`regex::Error`] if the pattern is invalid.
    pub fn new(regex: &str, group: HighlightGroup, priority: i32) -> Result<Self, regex::Error> {
        Ok(Self {
            regex: Arc::new(Regex::new(regex)?),
            group,
            priority,
            region_start: None,
            region_end: None,
        })
    }

    /// Create a new multiline region pattern.
    ///
    /// The highlighter scans for `start` and `end` markers across lines and
    /// highlights everything between them (inclusive) with `group`.
    ///
    /// # Errors
    ///
    /// Returns a [`regex::Error`] if either marker is invalid.
    pub fn new_region(
        start: &str,
        end: &str,
        group: HighlightGroup,
        priority: i32,
    ) -> Result<Self, regex::Error> {
        Ok(Self {
            // Region patterns never match inline; the regex is only required
            // because the field is non-optional.
            regex: Arc::new(Regex::new(r"a^")?),
            group,
            priority,
            region_start: Some(start.into()),
            region_end: Some(end.into()),
        })
    }

    /// Set a region start marker.
    #[must_use]
    pub fn with_region_start(mut self, start: impl Into<String>) -> Self {
        self.region_start = Some(start.into());
        self
    }

    /// Set a region end marker.
    #[must_use]
    pub fn with_region_end(mut self, end: impl Into<String>) -> Self {
        self.region_end = Some(end.into());
        self
    }

    /// Returns `true` if this pattern defines a multiline region.
    #[must_use]
    pub fn is_region(&self) -> bool {
        self.region_start.is_some() && self.region_end.is_some()
    }
}
