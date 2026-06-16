use crate::mode::*;
use crate::operator::*;
use crate::selection::*;
use std::collections::VecDeque;
use yvim_core::KeyEvent;
/// Central Vim state machine.
pub struct VimState {
    pub mode: Mode,
    pub previous_mode: Mode,
    pub visual_selection: Option<VisualSelection>,
    pub operator_pending: Option<OperatorPendingState>,
    pub count: Option<usize>,
    pub register: Option<char>,
    /// Buffer for incomplete key sequences (e.g., "g", "z" prefixes).
    pub key_buffer: VecDeque<String>,
    pub last_change: Option<String>,
    pub last_insert: Option<String>,
    pub last_search: Option<String>,
    pub last_substitute: Option<String>,
    pub command_line_buffer: String,
    pub command_line_cursor: usize,
    pub recording_macro: Option<char>,
    pub playing_macro: bool,
    pub showcmd: String,
    /// Keys recorded for the current change (dot-repeat).
    pub change_keys: Vec<KeyEvent>,
    /// Keys of the last completed change. Used by `.` to replay.
    pub last_change_keys: Vec<KeyEvent>,
    /// Whether the engine is currently recording keys for dot-repeat.
    pub recording_change: bool,
}

impl Default for VimState {
    fn default() -> Self {
        Self::new()
    }
}

impl VimState {
    pub fn new() -> Self {
        Self {
            mode: Mode::Normal,
            previous_mode: Mode::Normal,
            visual_selection: None,
            operator_pending: None,
            count: None,
            register: None,
            key_buffer: VecDeque::new(),
            last_change: None,
            last_insert: None,
            last_search: None,
            last_substitute: None,
            command_line_buffer: String::new(),
            command_line_cursor: 0,
            recording_macro: None,
            playing_macro: false,
            showcmd: String::new(),
            change_keys: Vec::new(),
            last_change_keys: Vec::new(),
            recording_change: false,
        }
    }

    /// Set mode, preserving previous mode.
    pub fn set_mode(&mut self, mode: Mode) {
        self.previous_mode = self.mode;
        self.mode = mode;
        if !mode.is_visual() {
            self.visual_selection = None;
        }
    }

    /// Enter insert mode from normal.
    pub fn enter_insert(&mut self) {
        self.set_mode(Mode::Insert);
    }

    /// Enter visual mode.
    pub fn enter_visual(&mut self, vmode: VisualMode, line: usize, col: usize) {
        self.set_mode(Mode::Visual(vmode));
        self.visual_selection = Some(VisualSelection::new(line, col, vmode));
    }

    /// Exit visual mode back to normal.
    pub fn exit_visual(&mut self) {
        self.set_mode(Mode::Normal);
    }

    /// Enter command line mode.
    pub fn enter_command_line(&mut self, initial: &str) {
        self.set_mode(Mode::CommandLine);
        self.command_line_buffer = initial.to_string();
        self.command_line_cursor = initial.len();
    }

    /// Exit command line mode.
    pub fn exit_command_line(&mut self) {
        self.set_mode(Mode::Normal);
        self.command_line_buffer.clear();
        self.command_line_cursor = 0;
    }

    /// Start operator pending.
    pub fn start_operator(&mut self, op: Operator, count: Option<usize>, register: Option<char>) {
        self.operator_pending = Some(OperatorPendingState {
            operator: op,
            count: count.unwrap_or(1),
            register,
        });
        self.set_mode(Mode::OperatorPending);
    }

    /// Clear operator pending state.
    pub fn clear_operator(&mut self) {
        self.operator_pending = None;
        if self.mode == Mode::OperatorPending {
            self.set_mode(Mode::Normal);
        }
    }

    /// Push a count digit, saturating at `usize::MAX` to avoid overflow panics.
    pub fn push_count(&mut self, digit: u32) {
        let current = self.count.unwrap_or(0);
        let new_count = current.saturating_mul(10).saturating_add(digit as usize);
        self.count = Some(new_count);
    }

    /// Take and clear the current count.
    pub fn take_count(&mut self) -> usize {
        self.count.take().unwrap_or(1)
    }

    /// Set register for next operation.
    pub fn set_register(&mut self, reg: char) {
        self.register = Some(reg);
    }

    /// Take and clear the current register.
    pub fn take_register(&mut self) -> Option<char> {
        self.register.take()
    }

    /// Push a key to the pending buffer.
    pub fn push_key(&mut self, key: String) {
        self.key_buffer.push_back(key);
        self.update_showcmd();
    }

    /// Clear key buffer.
    pub fn clear_keys(&mut self) {
        self.key_buffer.clear();
        self.showcmd.clear();
    }

    fn update_showcmd(&mut self) {
        self.showcmd = self.key_buffer.iter().cloned().collect::<Vec<_>>().join("");
        if let Some(count) = self.count {
            self.showcmd = format!("{}{}", count, self.showcmd);
        }
    }

    /// Update visual selection cursor.
    pub fn update_visual_cursor(&mut self, line: usize, col: usize) {
        if let Some(sel) = &mut self.visual_selection {
            sel.update_cursor(line, col);
        }
    }

    /// Get the effective count (combining operator count with motion count).
    pub fn effective_count(&self) -> usize {
        let op_count = self
            .operator_pending
            .as_ref()
            .map(|op| op.count)
            .unwrap_or(1);
        let motion_count = self.count.unwrap_or(1);
        op_count.saturating_mul(motion_count)
    }

    /// Reset state to normal (used after completing an operation).
    pub fn reset(&mut self) {
        self.operator_pending = None;
        self.count = None;
        self.register = None;
        self.key_buffer.clear();
        self.showcmd.clear();
        if self.mode == Mode::OperatorPending {
            self.mode = Mode::Normal;
        }
    }

    /// Abort the current dot-repeat recording without saving it.
    pub fn abort_recording(&mut self) {
        self.recording_change = false;
        self.change_keys.clear();
    }

    /// Save the currently recorded keys as the last change.
    pub fn finish_change(&mut self) {
        if !self.change_keys.is_empty() {
            self.last_change_keys = std::mem::take(&mut self.change_keys);
        }
        self.recording_change = false;
    }

    /// Return the recorded keys for the last change, prepended with `count`.
    #[must_use]
    pub fn replay_last_change(&self, count: usize) -> Vec<KeyEvent> {
        let mut keys = Vec::new();
        if count > 1 {
            for c in count.to_string().chars() {
                keys.push(KeyEvent::new(
                    yvim_core::KeyCode::Char(c),
                    yvim_core::KeyModifiers::NONE,
                    yvim_core::KeyEventKind::Press,
                ));
            }
        }
        keys.extend(self.last_change_keys.iter().copied());
        keys
    }

    /// Check if in operator-pending with a specific operator.
    pub fn has_operator(&self, op: Operator) -> bool {
        self.operator_pending
            .as_ref()
            .map(|p| p.operator == op)
            .unwrap_or(false)
    }

    /// Start recording macro.
    pub fn start_recording(&mut self, reg: char) {
        self.recording_macro = Some(reg);
    }

    /// Stop recording macro.
    pub fn stop_recording(&mut self) {
        self.recording_macro = None;
    }

    pub fn is_recording(&self) -> bool {
        self.recording_macro.is_some()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn default_same_as_new() {
        let a = VimState::new();
        let b = VimState::default();
        assert_eq!(a.mode, b.mode);
        assert_eq!(a.previous_mode, b.previous_mode);
        assert_eq!(a.count, b.count);
        assert_eq!(a.register, b.register);
        assert_eq!(a.operator_pending, b.operator_pending);
        assert_eq!(a.visual_selection, b.visual_selection);
    }

    #[test]
    fn new_starts_in_normal_mode() {
        let s = VimState::new();
        assert!(s.mode.is_normal());
        assert!(s.previous_mode.is_normal());
    }

    #[test]
    fn set_mode_preserves_previous() {
        let mut s = VimState::new();
        s.set_mode(Mode::Insert);
        assert_eq!(s.mode, Mode::Insert);
        assert_eq!(s.previous_mode, Mode::Normal);
        s.set_mode(Mode::Visual(VisualMode::Char));
        assert_eq!(s.mode, Mode::Visual(VisualMode::Char));
        assert_eq!(s.previous_mode, Mode::Insert);
    }

    #[test]
    fn set_mode_clears_visual_when_leaving_visual() {
        let mut s = VimState::new();
        s.enter_visual(VisualMode::Char, 0, 0);
        s.update_visual_cursor(2, 5);
        assert!(s.visual_selection.is_some());
        s.set_mode(Mode::Normal);
        assert!(s.visual_selection.is_none());
    }

    #[test]
    fn set_mode_keeps_visual_within_visual() {
        let mut s = VimState::new();
        s.enter_visual(VisualMode::Char, 0, 0);
        s.set_mode(Mode::Visual(VisualMode::Line));
        assert!(s.visual_selection.is_some());
    }

    #[test]
    fn enter_insert_sets_mode() {
        let mut s = VimState::new();
        s.enter_insert();
        assert!(s.mode.is_inserting());
    }

    #[test]
    fn enter_visual_creates_selection() {
        let mut s = VimState::new();
        s.enter_visual(VisualMode::Char, 5, 3);
        assert_eq!(s.mode, Mode::Visual(VisualMode::Char));
        let sel = s.visual_selection.unwrap();
        assert_eq!(sel.anchor_line, 5);
        assert_eq!(sel.cursor_line, 5);
        assert_eq!(sel.anchor_col, 3);
        assert_eq!(sel.cursor_col, 3);
    }

    #[test]
    fn enter_visual_clears_previous_selection() {
        let mut s = VimState::new();
        s.enter_visual(VisualMode::Char, 0, 0);
        s.update_visual_cursor(2, 5);
        s.enter_visual(VisualMode::Line, 10, 0);
        let sel = s.visual_selection.unwrap();
        assert_eq!(sel.anchor_line, 10);
        assert_eq!(sel.cursor_line, 10);
        assert_eq!(sel.mode, VisualMode::Line);
    }

    #[test]
    fn exit_visual_returns_to_normal() {
        let mut s = VimState::new();
        s.enter_visual(VisualMode::Char, 0, 0);
        s.exit_visual();
        assert!(s.mode.is_normal());
        assert!(s.visual_selection.is_none());
    }

    #[test]
    fn enter_command_line_sets_buffer_and_cursor() {
        let mut s = VimState::new();
        s.enter_command_line("w");
        assert_eq!(s.mode, Mode::CommandLine);
        assert_eq!(s.command_line_buffer, "w");
        assert_eq!(s.command_line_cursor, 1);
    }

    #[test]
    fn exit_command_line_clears_buffer() {
        let mut s = VimState::new();
        s.enter_command_line("%s/foo/bar");
        s.exit_command_line();
        assert!(s.mode.is_normal());
        assert!(s.command_line_buffer.is_empty());
        assert_eq!(s.command_line_cursor, 0);
    }

    #[test]
    fn start_operator_pending() {
        let mut s = VimState::new();
        s.start_operator(Operator::Delete, Some(3), Some('a'));
        assert_eq!(s.mode, Mode::OperatorPending);
        let op = s.operator_pending.as_ref().unwrap();
        assert_eq!(op.operator, Operator::Delete);
        assert_eq!(op.count, 3);
        assert_eq!(op.register, Some('a'));
    }

    #[test]
    fn start_operator_defaults_count_to_one() {
        let mut s = VimState::new();
        s.start_operator(Operator::Yank, None, None);
        assert_eq!(s.operator_pending.as_ref().unwrap().count, 1);
    }

    #[test]
    fn clear_operator_returns_to_normal() {
        let mut s = VimState::new();
        s.start_operator(Operator::Change, None, None);
        s.clear_operator();
        assert!(s.mode.is_normal());
        assert!(s.operator_pending.is_none());
    }

    #[test]
    fn clear_operator_does_not_change_non_pending_mode() {
        let mut s = VimState::new();
        s.set_mode(Mode::Insert);
        s.operator_pending = Some(OperatorPendingState {
            operator: Operator::Delete,
            count: 1,
            register: None,
        });
        s.clear_operator();
        assert_eq!(s.mode, Mode::Insert);
    }

    #[test]
    fn push_count_accumulates_digits() {
        let mut s = VimState::new();
        s.push_count(1);
        s.push_count(2);
        s.push_count(3);
        assert_eq!(s.take_count(), 123);
    }

    #[test]
    fn take_count_defaults_to_one() {
        let mut s = VimState::new();
        assert_eq!(s.take_count(), 1);
    }

    #[test]
    fn push_count_saturates() {
        let mut s = VimState::new();
        for _ in 0..100 {
            s.push_count(9);
        }
        assert_eq!(s.take_count(), usize::MAX);
    }

    #[test]
    fn push_count_leading_zero_collapses() {
        let mut s = VimState::new();
        s.push_count(0);
        s.push_count(5);
        assert_eq!(s.take_count(), 5);
    }

    #[test]
    fn register_round_trip() {
        let mut s = VimState::new();
        s.set_register('z');
        assert_eq!(s.take_register(), Some('z'));
        assert_eq!(s.take_register(), None);
    }

    #[test]
    fn push_key_updates_showcmd() {
        let mut s = VimState::new();
        s.push_key("g".to_string());
        s.push_key("g".to_string());
        assert_eq!(s.showcmd, "gg");
    }

    #[test]
    fn push_key_with_count_updates_showcmd() {
        let mut s = VimState::new();
        s.push_count(4);
        s.push_key("d".to_string());
        s.push_key("w".to_string());
        assert_eq!(s.showcmd, "4dw");
    }

    #[test]
    fn clear_keys_clears_showcmd() {
        let mut s = VimState::new();
        s.push_key("g".to_string());
        s.clear_keys();
        assert!(s.key_buffer.is_empty());
        assert!(s.showcmd.is_empty());
    }

    #[test]
    fn update_visual_cursor_changes_selection() {
        let mut s = VimState::new();
        s.enter_visual(VisualMode::Char, 1, 2);
        s.update_visual_cursor(3, 4);
        let sel = s.visual_selection.unwrap();
        assert_eq!(sel.cursor_line, 3);
        assert_eq!(sel.cursor_col, 4);
    }

    #[test]
    fn update_visual_cursor_is_noop_without_selection() {
        let mut s = VimState::new();
        s.update_visual_cursor(5, 5);
        assert!(s.visual_selection.is_none());
    }

    #[test]
    fn effective_count_without_operator() {
        let mut s = VimState::new();
        assert_eq!(s.effective_count(), 1);
        s.push_count(7);
        assert_eq!(s.effective_count(), 7);
    }

    #[test]
    fn effective_count_with_operator() {
        let mut s = VimState::new();
        s.start_operator(Operator::Delete, Some(3), None);
        s.push_count(4);
        assert_eq!(s.effective_count(), 12);
    }

    #[test]
    fn effective_count_saturates() {
        let mut s = VimState::new();
        s.start_operator(Operator::Yank, Some(usize::MAX), None);
        s.push_count(usize::MAX as u32);
        assert_eq!(s.effective_count(), usize::MAX);
    }

    #[test]
    fn reset_clears_pending_state() {
        let mut s = VimState::new();
        s.start_operator(Operator::Delete, Some(2), Some('a'));
        s.push_count(5);
        s.push_key("g".to_string());
        s.reset();
        assert!(s.operator_pending.is_none());
        assert!(s.count.is_none());
        assert!(s.register.is_none());
        assert!(s.key_buffer.is_empty());
        assert!(s.showcmd.is_empty());
    }

    #[test]
    fn reset_returns_operator_pending_to_normal() {
        let mut s = VimState::new();
        s.start_operator(Operator::Delete, None, None);
        s.reset();
        assert!(s.mode.is_normal());
    }

    #[test]
    fn reset_preserves_visual_selection() {
        let mut s = VimState::new();
        s.enter_visual(VisualMode::Char, 0, 0);
        s.update_visual_cursor(2, 5);
        s.reset();
        assert!(s.visual_selection.is_some());
    }

    #[test]
    fn abort_recording_drops_keys() {
        let mut s = VimState::new();
        s.recording_change = true;
        s.change_keys.push(KeyEvent::new(
            yvim_core::KeyCode::Char('i'),
            yvim_core::KeyModifiers::NONE,
            yvim_core::KeyEventKind::Press,
        ));
        s.abort_recording();
        assert!(!s.recording_change);
        assert!(s.change_keys.is_empty());
    }

    #[test]
    fn finish_change_saves_keys() {
        let mut s = VimState::new();
        let k = KeyEvent::new(
            yvim_core::KeyCode::Char('x'),
            yvim_core::KeyModifiers::NONE,
            yvim_core::KeyEventKind::Press,
        );
        s.recording_change = true;
        s.change_keys.push(k);
        s.finish_change();
        assert!(!s.recording_change);
        assert_eq!(s.last_change_keys.len(), 1);
        assert_eq!(s.last_change_keys[0], k);
        assert!(s.change_keys.is_empty());
    }

    #[test]
    fn finish_change_empty_does_not_overwrite_last() {
        let mut s = VimState::new();
        let k = KeyEvent::new(
            yvim_core::KeyCode::Char('x'),
            yvim_core::KeyModifiers::NONE,
            yvim_core::KeyEventKind::Press,
        );
        s.last_change_keys.push(k);
        s.finish_change();
        assert_eq!(s.last_change_keys.len(), 1);
    }

    #[test]
    fn replay_last_change_without_count() {
        let mut s = VimState::new();
        let k = KeyEvent::new(
            yvim_core::KeyCode::Char('x'),
            yvim_core::KeyModifiers::NONE,
            yvim_core::KeyEventKind::Press,
        );
        s.last_change_keys.push(k);
        let keys = s.replay_last_change(1);
        assert_eq!(keys.len(), 1);
        assert_eq!(keys[0], k);
    }

    #[test]
    fn replay_last_change_with_count() {
        let mut s = VimState::new();
        let k = KeyEvent::new(
            yvim_core::KeyCode::Char('x'),
            yvim_core::KeyModifiers::NONE,
            yvim_core::KeyEventKind::Press,
        );
        s.last_change_keys.push(k);
        let keys = s.replay_last_change(42);
        assert_eq!(keys.len(), 3);
        assert_eq!(keys[0].code, yvim_core::KeyCode::Char('4'));
        assert_eq!(keys[1].code, yvim_core::KeyCode::Char('2'));
        assert_eq!(keys[2], k);
    }

    #[test]
    fn replay_last_change_with_zero_count_omits_prefix() {
        let mut s = VimState::new();
        let k = KeyEvent::new(
            yvim_core::KeyCode::Char('x'),
            yvim_core::KeyModifiers::NONE,
            yvim_core::KeyEventKind::Press,
        );
        s.last_change_keys.push(k);
        let keys = s.replay_last_change(0);
        assert_eq!(keys.len(), 1);
        assert_eq!(keys[0], k);
    }

    #[test]
    fn has_operator_matches() {
        let mut s = VimState::new();
        assert!(!s.has_operator(Operator::Delete));
        s.start_operator(Operator::Delete, None, None);
        assert!(s.has_operator(Operator::Delete));
        assert!(!s.has_operator(Operator::Yank));
    }

    #[test]
    fn macro_recording_lifecycle() {
        let mut s = VimState::new();
        assert!(!s.is_recording());
        s.start_recording('q');
        assert!(s.is_recording());
        assert_eq!(s.recording_macro, Some('q'));
        s.stop_recording();
        assert!(!s.is_recording());
    }

    quickcheck::quickcheck! {
        fn push_count_matches_digit_sequence(digits: Vec<u8>) -> bool {
            let mut s = VimState::new();
            let mut expected: usize = 0;
            let mut first = true;
            for d in digits {
                let digit = (d % 10) as u32;
                // Simulate the dispatcher's leading-zero handling:
                // a leading 0 is the "0" motion, not a count digit.
                if first && digit == 0 {
                    continue;
                }
                first = false;
                s.push_count(digit);
                expected = expected.saturating_mul(10).saturating_add(digit as usize);
            }
            s.take_count() == expected.max(1)
        }

        fn effective_count_is_saturating_product(op_count: usize, motion_count: usize) -> bool {
            let mut s = VimState::new();
            s.start_operator(Operator::Delete, Some(op_count), None);
            s.count = Some(motion_count);
            let expected = op_count.saturating_mul(motion_count);
            s.effective_count() == expected
        }

        fn replay_last_change_length(count: usize) -> bool {
            let mut s = VimState::new();
            let k = KeyEvent::new(
                yvim_core::KeyCode::Char('a'),
                yvim_core::KeyModifiers::NONE,
                yvim_core::KeyEventKind::Press,
            );
            s.last_change_keys.push(k);
            let keys = s.replay_last_change(count);
            let prefix_len = if count > 1 { count.to_string().len() } else { 0 };
            keys.len() == prefix_len + 1
        }
    }
}
