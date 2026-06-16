//! Vim `:s` substitution state.

use regex::Regex;

bitflags::bitflags! {
    #[derive(Clone, Copy, Debug, PartialEq, Eq)]
    pub struct SubstituteFlags: u8 {
        const GLOBAL = 1 << 0;
        const CONFIRM = 1 << 1;
        const IGNORE_CASE = 1 << 2;
        const PRINT = 1 << 3;
    }
}

pub struct SubstituteState {
    pub pattern: String,
    pub replacement: String,
    pub flags: SubstituteFlags,
    pub count: Option<usize>,
}

impl SubstituteState {
    pub fn new(pattern: String, replacement: String) -> Self {
        Self {
            pattern,
            replacement,
            flags: SubstituteFlags::empty(),
            count: None,
        }
    }

    pub fn parse(command: &str) -> Option<Self> {
        let rest = command.strip_prefix("s")?;
        let rest = rest.strip_prefix("ubstitute").unwrap_or(rest).trim_start();
        let delim = rest.chars().next()?;
        let parts: Vec<&str> = rest[1..].split(delim).collect();
        if parts.len() < 2 {
            return None;
        }
        let mut state = Self::new(parts[0].to_string(), parts[1].to_string());
        if parts.len() >= 3 {
            for c in parts[2].chars() {
                match c {
                    'g' => state.flags |= SubstituteFlags::GLOBAL,
                    'c' => state.flags |= SubstituteFlags::CONFIRM,
                    'i' => state.flags |= SubstituteFlags::IGNORE_CASE,
                    'p' => state.flags |= SubstituteFlags::PRINT,
                    _ => {}
                }
            }
        }
        Some(state)
    }

    pub fn substitute(&self, text: &str) -> (String, usize) {
        let opts = if self.flags.contains(SubstituteFlags::IGNORE_CASE) {
            "i"
        } else {
            ""
        };
        let pattern = if opts.is_empty() {
            self.pattern.clone()
        } else {
            format!("(?{}){}", opts, self.pattern)
        };
        let re = match Regex::new(&pattern) {
            Ok(r) => r,
            Err(_) => return (text.to_string(), 0),
        };
        if self.flags.contains(SubstituteFlags::GLOBAL) {
            let result = re.replace_all(text, &self.replacement);
            let count = re.find_iter(text).count();
            (result.into_owned(), count)
        } else {
            let result = re.replace(text, &self.replacement);
            let count = if re.is_match(text) { 1 } else { 0 };
            (result.into_owned(), count)
        }
    }
}
