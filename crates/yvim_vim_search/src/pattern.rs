//! Search pattern, direction, and match types.

use regex::Regex;

/// Search direction.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SearchDirection {
    Forward,
    Backward,
}

impl SearchDirection {
    pub fn reverse(self) -> Self {
        match self {
            SearchDirection::Forward => SearchDirection::Backward,
            SearchDirection::Backward => SearchDirection::Forward,
        }
    }
}

/// Search pattern with options.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SearchPattern {
    pub pattern: String,
    pub direction: SearchDirection,
    pub case_sensitive: bool,
    pub regex: bool,
    pub whole_word: bool,
}

impl Default for SearchPattern {
    fn default() -> Self {
        Self {
            pattern: String::new(),
            direction: SearchDirection::Forward,
            case_sensitive: false,
            regex: true,
            whole_word: false,
        }
    }
}

impl SearchPattern {
    pub fn new(pattern: impl Into<String>) -> Self {
        Self {
            pattern: pattern.into(),
            ..Default::default()
        }
    }

    pub fn to_regex(&self) -> Result<Regex, regex::Error> {
        let mut pat = self.pattern.clone();
        if !self.regex {
            pat = regex::escape(&pat);
        }
        if self.whole_word {
            pat = format!(r"\b{}\b", pat);
        }
        let opts = if !self.case_sensitive { "i" } else { "" };
        if opts.is_empty() {
            Regex::new(&pat)
        } else {
            Regex::new(&format!("(?{}){}", opts, pat))
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SearchMatch {
    pub start: usize,
    pub end: usize,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SearchOffset {
    None,
    Lines(isize),
    Start,
    End,
    StartChars(isize),
    EndChars(isize),
}

pub(crate) fn byte_to_char(text: &str, byte_pos: usize) -> usize {
    text[..byte_pos.min(text.len())].chars().count()
}
