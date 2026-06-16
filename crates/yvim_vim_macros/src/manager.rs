//! Macro recording and playback manager.

use std::collections::HashMap;

use crate::{Macro, MacroError};

const DEFAULT_MAX_DEPTH: usize = 100;

/// Macro manager.
pub struct MacroManager {
    macros: HashMap<char, Macro>,
    recording: Option<char>,
    recording_buffer: Vec<String>,
    playing_back: bool,
    last_played: Option<char>,
    playback_stack: Vec<char>,
    max_depth: usize,
}

impl Default for MacroManager {
    fn default() -> Self {
        Self::new()
    }
}

impl MacroManager {
    /// Create a new empty macro manager.
    pub fn new() -> Self {
        Self {
            macros: HashMap::new(),
            recording: None,
            recording_buffer: Vec::new(),
            playing_back: false,
            last_played: None,
            playback_stack: Vec::new(),
            max_depth: DEFAULT_MAX_DEPTH,
        }
    }

    /// Set the maximum macro recursion depth.
    #[must_use]
    pub fn with_max_depth(mut self, max_depth: usize) -> Self {
        self.max_depth = max_depth.max(1);
        self
    }

    /// Start recording a macro into register `name`.
    ///
    /// # Errors
    ///
    /// Returns [`MacroError::AlreadyRecording`] if a recording is already in progress.
    /// Returns [`MacroError::InvalidRegister`] if `name` is not a valid register character.
    pub fn start_recording(&mut self, name: char) -> Result<(), MacroError> {
        if self.recording.is_some() {
            return Err(MacroError::AlreadyRecording);
        }
        if !name.is_ascii_lowercase() && !name.is_ascii_uppercase() && !name.is_ascii_digit() {
            return Err(MacroError::InvalidRegister(name));
        }
        self.recording = Some(name);
        self.recording_buffer.clear();
        Ok(())
    }

    /// Stop recording and save the macro.
    pub fn stop_recording(&mut self) -> Option<Macro> {
        let name = self.recording.take()?;
        let keys = std::mem::take(&mut self.recording_buffer);
        let mac = Macro {
            name,
            keys: keys.clone(),
        };
        self.macros.insert(name, mac.clone());
        Some(mac)
    }

    /// Record a key event during macro recording.
    pub fn record_key(&mut self, key: &str) {
        if self.recording.is_some() && !self.playing_back {
            self.recording_buffer.push(key.to_string());
        }
    }

    /// Is a macro currently being recorded?
    pub fn is_recording(&self) -> bool {
        self.recording.is_some()
    }

    /// Get the register name being recorded into.
    pub fn recording_register(&self) -> Option<char> {
        self.recording
    }

    /// Get a recorded macro by register name.
    pub fn get(&self, name: char) -> Option<&Macro> {
        self.macros.get(&name)
    }

    /// Play back a macro, returning the keys to replay.
    ///
    /// # Errors
    ///
    /// Returns [`MacroError::RecursiveMacro`] if `name` is already on the
    /// playback stack, or [`MacroError::RecursionLimit`] if the stack would
    /// exceed the configured maximum depth.
    pub fn playback(&mut self, name: char) -> Result<Vec<String>, MacroError> {
        if self.playback_stack.contains(&name) {
            return Err(MacroError::RecursiveMacro(name));
        }
        if self.playback_stack.len() >= self.max_depth {
            return Err(MacroError::RecursionLimit(self.max_depth));
        }
        let mac = self
            .macros
            .get(&name)
            .cloned()
            .ok_or(MacroError::InvalidRegister(name))?;
        self.playback_stack.push(name);
        self.last_played = Some(name);
        Ok(mac.keys)
    }

    /// Play back the last played macro (`@@`).
    pub fn playback_last(&mut self) -> Result<Vec<String>, MacroError> {
        let name = self.last_played.ok_or(MacroError::NotRecording)?;
        self.playback(name)
    }

    /// Notify the manager that the current macro playback has finished.
    ///
    /// The caller must call this once for every successful [`Self::playback`]
    /// call so that recursion tracking and the playing-back flag stay correct.
    pub fn finish_playback(&mut self) {
        self.playback_stack.pop();
        self.playing_back = !self.playback_stack.is_empty();
    }

    /// Return the current playback stack depth.
    pub fn playback_depth(&self) -> usize {
        self.playback_stack.len()
    }

    /// Set the playing-back state (called by the executor).
    ///
    /// Prefer [`Self::finish_playback`] for normal lifecycle management.
    pub fn set_playing_back(&mut self, playing: bool) {
        self.playing_back = playing;
    }

    /// Is a macro currently being played back?
    pub fn is_playing_back(&self) -> bool {
        self.playing_back
    }

    /// Delete a recorded macro.
    pub fn delete(&mut self, name: char) -> Option<Macro> {
        self.macros.remove(&name)
    }

    /// List all recorded macros, sorted by register name.
    pub fn list(&self) -> Vec<&Macro> {
        let mut v: Vec<_> = self.macros.values().collect();
        v.sort_by_key(|m| m.name);
        v
    }

    /// Clear all macros and reset state.
    pub fn clear(&mut self) {
        self.macros.clear();
        self.recording = None;
        self.recording_buffer.clear();
        self.last_played = None;
        self.playback_stack.clear();
        self.playing_back = false;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_record_playback() {
        let mut mm = MacroManager::new();
        mm.start_recording('a').unwrap();
        mm.record_key("i");
        mm.record_key("hello");
        mm.record_key("<Esc>");
        mm.stop_recording();

        let keys = mm.playback('a').unwrap();
        assert_eq!(keys, vec!["i", "hello", "<Esc>"]);
    }

    #[test]
    fn test_last_played() {
        let mut mm = MacroManager::new();
        mm.start_recording('b').unwrap();
        mm.record_key("x");
        mm.stop_recording();

        let _ = mm.playback('b');
        mm.finish_playback();
        let keys = mm.playback_last().unwrap();
        assert_eq!(keys, vec!["x"]);
    }

    #[test]
    fn test_no_nested_recording() {
        let mut mm = MacroManager::new();
        mm.start_recording('a').unwrap();
        assert!(matches!(
            mm.start_recording('b'),
            Err(MacroError::AlreadyRecording)
        ));
    }

    #[test]
    fn test_invalid_register() {
        let mut mm = MacroManager::new();
        assert!(matches!(
            mm.start_recording('@'),
            Err(MacroError::InvalidRegister('@'))
        ));
        assert!(matches!(
            mm.start_recording(' '),
            Err(MacroError::InvalidRegister(' '))
        ));
    }

    #[test]
    fn test_playback_prevents_recording() {
        let mut mm = MacroManager::new();
        mm.start_recording('a').unwrap();
        mm.record_key("x");
        mm.stop_recording();

        mm.set_playing_back(true);
        mm.record_key("y"); // should not be recorded during playback
        assert!(!mm.recording_buffer.contains(&"y".to_string()));
    }

    #[test]
    fn test_delete_macro() {
        let mut mm = MacroManager::new();
        mm.start_recording('a').unwrap();
        mm.record_key("x");
        mm.stop_recording();

        assert!(mm.get('a').is_some());
        mm.delete('a');
        assert!(mm.get('a').is_none());
    }

    #[test]
    fn test_list_macros() {
        let mut mm = MacroManager::new();
        mm.start_recording('z').unwrap();
        mm.record_key("z");
        mm.stop_recording();
        mm.start_recording('a').unwrap();
        mm.record_key("a");
        mm.stop_recording();

        let list = mm.list();
        assert_eq!(list.len(), 2);
        assert_eq!(list[0].name, 'a');
        assert_eq!(list[1].name, 'z');
    }

    #[test]
    fn test_clear() {
        let mut mm = MacroManager::new();
        mm.start_recording('a').unwrap();
        mm.record_key("x");
        mm.stop_recording();
        mm.playback('a').unwrap();

        mm.clear();
        assert!(mm.get('a').is_none());
        assert!(!mm.is_recording());
        assert!(mm.playback_last().is_err());
    }

    #[test]
    fn test_recording_register() {
        let mut mm = MacroManager::new();
        assert_eq!(mm.recording_register(), None);
        mm.start_recording('q').unwrap();
        assert_eq!(mm.recording_register(), Some('q'));
        mm.stop_recording();
        assert_eq!(mm.recording_register(), None);
    }

    #[test]
    fn test_playback_while_playing_back() {
        let mut mm = MacroManager::new();
        mm.start_recording('a').unwrap();
        mm.record_key("x");
        mm.stop_recording();

        mm.set_playing_back(true);
        assert!(mm.playback('a').is_ok()); // recursion guard, not a playback-in-progress flag
        mm.finish_playback();
    }

    #[test]
    fn test_multiple_macros() {
        let mut mm = MacroManager::new();

        mm.start_recording('a').unwrap();
        mm.record_key("gg");
        mm.stop_recording();

        mm.start_recording('b').unwrap();
        mm.record_key("G");
        mm.stop_recording();

        assert_eq!(mm.get('a').unwrap().keys, vec!["gg"]);
        assert_eq!(mm.get('b').unwrap().keys, vec!["G"]);
    }

    #[test]
    fn test_macro_get_clone_independent() {
        let mut mm = MacroManager::new();
        mm.start_recording('a').unwrap();
        mm.record_key("x");
        mm.stop_recording();

        let mac = mm.get('a').unwrap().clone();
        assert_eq!(mac.name, 'a');
        assert_eq!(mac.keys, vec!["x"]);
    }

    #[test]
    fn test_playback_missing_returns_error() {
        let mut mm = MacroManager::new();
        assert!(matches!(
            mm.playback('z'),
            Err(MacroError::InvalidRegister('z'))
        ));
    }

    #[test]
    fn test_record_digit_register() {
        let mut mm = MacroManager::new();
        mm.start_recording('1').unwrap();
        mm.record_key("i");
        mm.stop_recording();
        assert_eq!(mm.get('1').unwrap().keys, vec!["i"]);
    }

    #[test]
    fn test_playback_sets_last_played() {
        let mut mm = MacroManager::new();
        mm.start_recording('q').unwrap();
        mm.record_key("j");
        mm.stop_recording();
        mm.playback('q').unwrap();
        mm.finish_playback();
        assert_eq!(mm.playback_last().unwrap(), vec!["j"]);
    }

    #[test]
    fn test_clear_while_recording() {
        let mut mm = MacroManager::new();
        mm.start_recording('a').unwrap();
        mm.record_key("x");
        mm.clear();
        assert!(!mm.is_recording());
        assert!(mm.get('a').is_none());
    }

    #[test]
    fn test_playback_while_recording_does_not_record_keys() {
        let mut mm = MacroManager::new();
        mm.start_recording('a').unwrap();
        mm.record_key("x");
        mm.stop_recording();

        mm.start_recording('b').unwrap();
        mm.record_key("y");
        mm.playback('a').unwrap(); // playback returns keys but does not affect recording
        mm.record_key("z");
        mm.stop_recording();
        assert_eq!(mm.get('b').unwrap().keys, vec!["y", "z"]);
    }

    #[test]
    fn test_recursive_macro_detected() {
        let mut mm = MacroManager::new();
        mm.start_recording('a').unwrap();
        mm.record_key("@a");
        mm.stop_recording();

        mm.playback('a').unwrap();
        assert!(matches!(
            mm.playback('a'),
            Err(MacroError::RecursiveMacro('a'))
        ));
    }

    #[test]
    fn test_max_depth_enforced() {
        let mut mm = MacroManager::new().with_max_depth(3);
        mm.start_recording('a').unwrap();
        mm.record_key("@b");
        mm.stop_recording();
        mm.start_recording('b').unwrap();
        mm.record_key("@c");
        mm.stop_recording();
        mm.start_recording('c').unwrap();
        mm.record_key("@d");
        mm.stop_recording();

        mm.playback('a').unwrap();
        mm.playback('b').unwrap();
        mm.playback('c').unwrap();
        assert!(matches!(
            mm.playback('d'),
            Err(MacroError::RecursionLimit(3))
        ));
    }

    #[test]
    fn test_finish_playback_pops_stack() {
        let mut mm = MacroManager::new();
        mm.start_recording('a').unwrap();
        mm.record_key("x");
        mm.stop_recording();

        mm.playback('a').unwrap();
        assert_eq!(mm.playback_depth(), 1);
        mm.finish_playback();
        assert_eq!(mm.playback_depth(), 0);
        assert!(!mm.is_playing_back());
    }

    #[test]
    fn test_default_impl() {
        let mm = MacroManager::default();
        assert!(!mm.is_recording());
        assert!(!mm.is_playing_back());
        assert_eq!(mm.playback_depth(), 0);
        assert!(mm.list().is_empty());
    }

    #[test]
    fn test_with_max_depth_clamps_zero() {
        let mm = MacroManager::new().with_max_depth(0);
        assert_eq!(mm.max_depth, 1);
    }

    #[test]
    fn test_with_max_depth_preserves_nonzero() {
        let mm = MacroManager::new().with_max_depth(42);
        assert_eq!(mm.max_depth, 42);
    }

    #[test]
    fn test_empty_macro() {
        let mut mm = MacroManager::new();
        mm.start_recording('a').unwrap();
        let mac = mm.stop_recording().unwrap();
        assert!(mac.keys.is_empty());
        assert_eq!(mm.get('a').unwrap().keys, Vec::<String>::new());
    }

    #[test]
    fn test_uppercase_register() {
        let mut mm = MacroManager::new();
        mm.start_recording('A').unwrap();
        mm.record_key("x");
        mm.stop_recording();
        assert_eq!(mm.get('A').unwrap().keys, vec!["x"]);
        assert!(mm.get('a').is_none());
    }

    #[test]
    fn test_unicode_register_invalid() {
        let mut mm = MacroManager::new();
        assert!(matches!(
            mm.start_recording('ä'),
            Err(MacroError::InvalidRegister('ä'))
        ));
        assert!(matches!(
            mm.start_recording('🎉'),
            Err(MacroError::InvalidRegister('🎉'))
        ));
    }

    #[test]
    fn test_all_digit_registers() {
        let mut mm = MacroManager::new();
        for digit in '0'..='9' {
            mm.start_recording(digit).unwrap();
            mm.record_key(&format!("key-{}", digit));
            mm.stop_recording();
        }
        for digit in '0'..='9' {
            assert_eq!(mm.get(digit).unwrap().keys, vec![format!("key-{}", digit)]);
        }
    }

    #[test]
    fn test_stop_recording_when_not_recording() {
        let mut mm = MacroManager::new();
        assert!(mm.stop_recording().is_none());
    }

    #[test]
    fn test_record_key_when_not_recording() {
        let mut mm = MacroManager::new();
        mm.record_key("x");
        assert!(mm.get('a').is_none());
        assert!(!mm.is_recording());
    }

    #[test]
    fn test_delete_missing_macro() {
        let mut mm = MacroManager::new();
        assert!(mm.delete('z').is_none());
    }

    #[test]
    fn test_playback_depth_tracking_nested() {
        let mut mm = MacroManager::new();
        mm.start_recording('a').unwrap();
        mm.record_key("x");
        mm.stop_recording();
        mm.start_recording('b').unwrap();
        mm.record_key("y");
        mm.stop_recording();

        mm.playback('a').unwrap();
        assert_eq!(mm.playback_depth(), 1);
        mm.playback('b').unwrap();
        assert_eq!(mm.playback_depth(), 2);
        mm.finish_playback();
        assert_eq!(mm.playback_depth(), 1);
        mm.finish_playback();
        assert_eq!(mm.playback_depth(), 0);
    }

    #[test]
    fn test_finish_playback_when_stack_empty() {
        let mut mm = MacroManager::new();
        mm.set_playing_back(true);
        mm.finish_playback();
        assert_eq!(mm.playback_depth(), 0);
        assert!(!mm.is_playing_back());
    }

    #[test]
    fn test_playback_last_without_last_played() {
        let mut mm = MacroManager::new();
        assert!(matches!(mm.playback_last(), Err(MacroError::NotRecording)));
    }

    #[test]
    fn test_set_playing_back_overrides_state() {
        let mut mm = MacroManager::new();
        assert!(!mm.is_playing_back());
        mm.set_playing_back(true);
        assert!(mm.is_playing_back());
        mm.set_playing_back(false);
        assert!(!mm.is_playing_back());
    }

    #[test]
    fn test_is_playing_back_during_nested_playbacks() {
        let mut mm = MacroManager::new();
        mm.start_recording('a').unwrap();
        mm.record_key("x");
        mm.stop_recording();

        mm.playback('a').unwrap();
        // playback() does not set the flag; caller/executor must.
        assert!(!mm.is_playing_back());
        mm.set_playing_back(true);
        assert!(mm.is_playing_back());
        mm.finish_playback();
        assert!(!mm.is_playing_back());
    }

    #[test]
    fn test_macro_overwrite() {
        let mut mm = MacroManager::new();
        mm.start_recording('a').unwrap();
        mm.record_key("x");
        mm.stop_recording();
        mm.start_recording('a').unwrap();
        mm.record_key("y");
        mm.stop_recording();
        assert_eq!(mm.get('a').unwrap().keys, vec!["y"]);
    }

    #[test]
    fn test_get_returns_reference() {
        let mut mm = MacroManager::new();
        mm.start_recording('a').unwrap();
        mm.record_key("x");
        mm.stop_recording();
        let keys = &mm.get('a').unwrap().keys;
        assert_eq!(keys, &vec!["x".to_string()]);
    }

    #[test]
    fn test_list_empty_manager() {
        let mm = MacroManager::new();
        assert!(mm.list().is_empty());
    }

    #[test]
    fn test_clear_resets_playing_back() {
        let mut mm = MacroManager::new();
        mm.set_playing_back(true);
        mm.clear();
        assert!(!mm.is_playing_back());
    }

    #[test]
    fn test_record_key_during_playback_while_recording() {
        let mut mm = MacroManager::new();
        mm.start_recording('a').unwrap();
        mm.record_key("x");
        mm.stop_recording();

        mm.start_recording('b').unwrap();
        mm.record_key("y");
        mm.set_playing_back(true);
        mm.record_key("should-not-appear");
        mm.set_playing_back(false);
        mm.record_key("z");
        mm.stop_recording();

        assert_eq!(mm.get('b').unwrap().keys, vec!["y", "z"]);
    }

    #[test]
    fn test_playback_does_not_set_playing_back() {
        let mut mm = MacroManager::new();
        mm.start_recording('a').unwrap();
        mm.record_key("x");
        mm.stop_recording();
        mm.playback('a').unwrap();
        assert!(!mm.is_playing_back());
        mm.finish_playback();
    }

    #[test]
    fn test_playback_stack_ordering() {
        let mut mm = MacroManager::new();
        mm.start_recording('a').unwrap();
        mm.record_key("x");
        mm.stop_recording();
        mm.start_recording('b').unwrap();
        mm.record_key("y");
        mm.stop_recording();

        mm.playback('a').unwrap();
        mm.playback('b').unwrap();
        assert_eq!(mm.playback_depth(), 2);
        mm.finish_playback();
        assert_eq!(mm.playback_depth(), 1);
        mm.finish_playback();
        assert_eq!(mm.playback_depth(), 0);
    }

    #[test]
    fn test_depth_limit_exact_boundary() {
        let mut mm = MacroManager::new().with_max_depth(2);
        for name in ['a', 'b', 'c'] {
            mm.start_recording(name).unwrap();
            mm.record_key("x");
            mm.stop_recording();
        }

        mm.playback('a').unwrap();
        assert_eq!(mm.playback_depth(), 1);
        mm.playback('b').unwrap();
        assert_eq!(mm.playback_depth(), 2);
        // 'c' is not on the stack, but the stack is already at max depth.
        assert!(matches!(
            mm.playback('c'),
            Err(MacroError::RecursionLimit(2))
        ));
    }

    #[test]
    fn test_record_key_empty_string() {
        let mut mm = MacroManager::new();
        mm.start_recording('a').unwrap();
        mm.record_key("");
        mm.record_key("x");
        mm.stop_recording();
        assert_eq!(mm.get('a').unwrap().keys, vec!["", "x"]);
    }

    #[test]
    fn test_last_played_updated_on_each_playback() {
        let mut mm = MacroManager::new();
        mm.start_recording('a').unwrap();
        mm.record_key("x");
        mm.stop_recording();
        mm.start_recording('b').unwrap();
        mm.record_key("y");
        mm.stop_recording();

        mm.playback('a').unwrap();
        mm.finish_playback();
        assert_eq!(mm.playback_last().unwrap(), vec!["x"]);
        mm.finish_playback();

        mm.playback('b').unwrap();
        mm.finish_playback();
        assert_eq!(mm.playback_last().unwrap(), vec!["y"]);
    }

    #[test]
    fn test_playback_last_after_clear() {
        let mut mm = MacroManager::new();
        mm.start_recording('a').unwrap();
        mm.record_key("x");
        mm.stop_recording();
        mm.playback('a').unwrap();
        mm.finish_playback();
        mm.clear();
        assert!(mm.playback_last().is_err());
    }

    #[test]
    fn test_start_recording_after_stop_recording_without_start() {
        let mut mm = MacroManager::new();
        assert!(mm.stop_recording().is_none());
        mm.start_recording('a').unwrap();
        mm.record_key("x");
        mm.stop_recording();
        assert_eq!(mm.get('a').unwrap().keys, vec!["x"]);
    }

    // Property tests

    #[test]
    fn prop_record_playback_roundtrip() {
        fn prop(keys: Vec<String>) -> bool {
            let mut mm = MacroManager::new();
            mm.start_recording('a').unwrap();
            for key in &keys {
                mm.record_key(key);
            }
            mm.stop_recording();
            mm.playback('a').unwrap() == keys
        }
        quickcheck::quickcheck(prop as fn(Vec<String>) -> bool);
    }

    #[test]
    fn prop_list_sorted_by_register() {
        fn prop(entries: Vec<(char, Vec<String>)>) -> bool {
            let mut mm = MacroManager::new();
            for (name, keys) in entries {
                let valid =
                    name.is_ascii_lowercase() || name.is_ascii_uppercase() || name.is_ascii_digit();
                if !valid {
                    continue;
                }
                mm.start_recording(name).unwrap();
                for key in keys {
                    mm.record_key(&key);
                }
                mm.stop_recording();
            }
            let list = mm.list();
            list.windows(2).all(|w| w[0].name <= w[1].name)
        }
        quickcheck::quickcheck(prop as fn(Vec<(char, Vec<String>)>) -> bool);
    }

    #[test]
    fn prop_max_depth_enforced() {
        fn prop(max_depth: u8) -> bool {
            let max_depth = max_depth.max(1) as usize;
            // Cap at 10 to keep the test fast and avoid overflow of 'a' + n.
            let max_depth = max_depth.min(10);
            let mut mm = MacroManager::new().with_max_depth(max_depth);
            // Create max_depth distinct macros.
            for i in 0..max_depth {
                let name = char::from(b'a' + i as u8);
                mm.start_recording(name).unwrap();
                mm.record_key("x");
                mm.stop_recording();
                mm.playback(name).unwrap();
            }
            // The next playback should hit the recursion limit.
            let next_name = char::from(b'a' + max_depth as u8);
            matches!(
                mm.playback(next_name),
                Err(MacroError::RecursionLimit(limit)) if limit == max_depth
            )
        }
        quickcheck::quickcheck(prop as fn(u8) -> bool);
    }

    #[test]
    fn prop_recursive_macro_detected() {
        fn prop(name: char) -> bool {
            if !name.is_ascii_lowercase() {
                return true;
            }
            let mut mm = MacroManager::new();
            mm.start_recording(name).unwrap();
            mm.record_key(&format!("@{}", name));
            mm.stop_recording();
            mm.playback(name).unwrap();
            matches!(
                mm.playback(name),
                Err(MacroError::RecursiveMacro(n)) if n == name
            )
        }
        quickcheck::quickcheck(prop as fn(char) -> bool);
    }

    #[test]
    fn prop_playback_returns_independent_clone() {
        fn prop(keys: Vec<String>) -> bool {
            let mut mm = MacroManager::new();
            mm.start_recording('a').unwrap();
            for key in &keys {
                mm.record_key(key);
            }
            mm.stop_recording();
            let mut played = mm.playback('a').unwrap();
            played.push("mutated".to_string());
            mm.get('a').unwrap().keys == keys
        }
        quickcheck::quickcheck(prop as fn(Vec<String>) -> bool);
    }

    #[test]
    fn prop_register_validation() {
        fn prop(c: char) -> bool {
            let mut mm = MacroManager::new();
            let valid = c.is_ascii_lowercase() || c.is_ascii_uppercase() || c.is_ascii_digit();
            let result = mm.start_recording(c);
            if valid {
                result.is_ok()
            } else {
                matches!(result, Err(MacroError::InvalidRegister(r)) if r == c)
            }
        }
        quickcheck::quickcheck(prop as fn(char) -> bool);
    }
}
