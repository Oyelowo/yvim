//! Mutable search state: history, navigation, and highlighting.

use regex::Regex;

use crate::pattern::{SearchDirection, SearchMatch, SearchOffset, SearchPattern, byte_to_char};

pub struct SearchState {
    pub pattern: SearchPattern,
    pub offset: SearchOffset,
    pub wrapscan: bool,
    pub incsearch: bool,
    pub hlsearch: bool,
    pub smartcase: bool,
    pub ignorecase: bool,
    pub history: Vec<SearchPattern>,
    pub history_index: Option<usize>,
    pub current_matches: Vec<SearchMatch>,
    pub active_match: Option<usize>,
    pub cached_regex: Option<Regex>,
}

impl Default for SearchState {
    fn default() -> Self {
        Self::new()
    }
}

impl SearchState {
    pub fn new() -> Self {
        Self {
            pattern: SearchPattern::default(),
            offset: SearchOffset::None,
            wrapscan: true,
            incsearch: true,
            hlsearch: true,
            smartcase: true,
            ignorecase: true,
            history: Vec::new(),
            history_index: None,
            current_matches: Vec::new(),
            active_match: None,
            cached_regex: None,
        }
    }

    pub fn set_pattern(&mut self, pattern: SearchPattern) {
        if !pattern.pattern.is_empty()
            && self.history.last().map(|p| &p.pattern) != Some(&pattern.pattern)
        {
            self.history.push(pattern.clone());
            if self.history.len() > 100 {
                self.history.remove(0);
            }
        }
        self.pattern = pattern;
        self.cached_regex = self.pattern.to_regex().ok();
        self.active_match = None;
        self.history_index = None;
        self.current_matches.clear();
    }

    pub fn search_forward(&self, text: &str, from: usize) -> Option<SearchMatch> {
        let re = self.cached_regex.as_ref()?;
        let start = text
            .char_indices()
            .nth(from)
            .map(|(i, _)| i)
            .unwrap_or(text.len());
        re.find_at(text, start).map(|m| SearchMatch {
            start: byte_to_char(text, m.start()),
            end: byte_to_char(text, m.end()),
        })
    }

    pub fn search_backward(&self, text: &str, from: usize) -> Option<SearchMatch> {
        let re = self.cached_regex.as_ref()?;
        let mut last = None;
        let byte_pos = text
            .char_indices()
            .nth(from)
            .map(|(i, _)| i)
            .unwrap_or(text.len());
        for m in re.find_iter(text) {
            if m.start() >= byte_pos {
                break;
            }
            last = Some(m);
        }
        last.map(|m| SearchMatch {
            start: byte_to_char(text, m.start()),
            end: byte_to_char(text, m.end()),
        })
    }

    pub fn find_all(&self, text: &str) -> Vec<SearchMatch> {
        let re = match self.cached_regex.as_ref() {
            Some(r) => r,
            None => return Vec::new(),
        };
        re.find_iter(text)
            .map(|m| SearchMatch {
                start: byte_to_char(text, m.start()),
                end: byte_to_char(text, m.end()),
            })
            .collect()
    }

    pub fn next(&self, text: &str, from: usize) -> Option<SearchMatch> {
        match self.pattern.direction {
            SearchDirection::Forward => {
                let m = self.search_forward(text, from + 1);
                if m.is_some() || !self.wrapscan {
                    return m;
                }
                self.search_forward(text, 0)
            }
            SearchDirection::Backward => {
                let m = self.search_backward(text, from);
                if m.is_some() || !self.wrapscan {
                    return m;
                }
                self.search_backward(text, text.chars().count())
            }
        }
    }

    pub fn prev(&self, text: &str, from: usize) -> Option<SearchMatch> {
        match self.pattern.direction {
            SearchDirection::Forward => {
                let m = self.search_backward(text, from);
                if m.is_some() || !self.wrapscan {
                    return m;
                }
                self.search_backward(text, text.chars().count())
            }
            SearchDirection::Backward => {
                let m = self.search_forward(text, from + 1);
                if m.is_some() || !self.wrapscan {
                    return m;
                }
                self.search_forward(text, 0)
            }
        }
    }

    pub fn set_word_search_no_boundary(&mut self, word: &str) {
        let mut pat = SearchPattern::new(word);
        pat.regex = false;
        pat.whole_word = false;
        pat.case_sensitive = search_case_sensitive(self, word);
        self.set_pattern(pat);
    }

    pub fn word_under_cursor(&self, text: &str, word: &str) -> Vec<SearchMatch> {
        let pat = SearchPattern {
            pattern: regex::escape(word),
            direction: SearchDirection::Forward,
            case_sensitive: search_case_sensitive(self, word),
            regex: true,
            whole_word: true,
        };
        let re = match pat.to_regex() {
            Ok(r) => r,
            Err(_) => return Vec::new(),
        };
        re.find_iter(text)
            .map(|m| SearchMatch {
                start: byte_to_char(text, m.start()),
                end: byte_to_char(text, m.end()),
            })
            .collect()
    }

    pub fn clear_highlight(&mut self) {
        self.current_matches.clear();
        self.active_match = None;
    }

    pub fn history_prev(&mut self) -> Option<&SearchPattern> {
        if self.history.is_empty() {
            return None;
        }
        let idx = match self.history_index {
            Some(i) if i > 0 => i - 1,
            Some(_) => 0,
            None => self.history.len() - 1,
        };
        self.history_index = Some(idx);
        self.history.get(idx)
    }

    pub fn history_next(&mut self) -> Option<&SearchPattern> {
        let idx = self.history_index?;
        if idx + 1 < self.history.len() {
            self.history_index = Some(idx + 1);
            self.history.get(idx + 1)
        } else {
            self.history_index = None;
            None
        }
    }

    pub fn set_word_search(&mut self, word: &str, whole_word: bool) {
        let mut pat = SearchPattern::new(word);
        pat.regex = false;
        pat.whole_word = whole_word;
        pat.case_sensitive = search_case_sensitive(self, word);
        self.set_pattern(pat);
    }
}

fn search_case_sensitive(state: &SearchState, word: &str) -> bool {
    let has_uppercase = word.chars().any(|c| c.is_uppercase());
    !state.ignorecase || (state.smartcase && has_uppercase)
}
