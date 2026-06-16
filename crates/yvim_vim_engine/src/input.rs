//! Key-input interpreter / dispatcher for the Vim engine.
//!
//! Translates `yvim_core::KeyEvent` sequences into `VimAction`s.  The
//! dispatcher is implemented as a method on [`VimState`] and supports normal
//! mode, operator-pending mode, visual mode, and the start of insert mode.
//!
//! Operator + motion composition is handled by a pluggable [`MotionResolver`]
//! trait.  The resolver is asked to turn a motion name / text object into a
//! concrete [`MotionResult`] only when an operator is being completed.  This
//! keeps the dispatcher free of buffer and cursor details.

use crate::action::VimAction;
use crate::mode::{Mode, VisualMode};
use crate::operator::{MotionResult, Operator, TextObject};
use crate::state::VimState;
use yvim_core::{KeyCode, KeyEvent, KeyEventKind, KeyModifiers};

/// Resolves a motion or text object into a concrete range.
///
/// Implementors provide the current buffer context and cursor position.
pub trait MotionResolver {
    /// Resolve a motion identified by `motion` with the given `count`.
    ///
    /// Motion names are the same single-character identifiers used by the
    /// dispatcher, e.g. `"h"`, `"w"`, `"f:x"`, `"gg"`.
    fn resolve_motion(&self, motion: &str, count: usize) -> Option<MotionResult>;

    /// Resolve a text object with the given `count`.
    fn resolve_text_object(&self, object: TextObject, count: usize) -> Option<MotionResult>;

    /// Return a linewise range covering the current line.
    fn current_line_range(&self) -> Option<MotionResult>;
}

/// A resolver that always returns the same range.  Useful for unit tests.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct FixedResolver {
    pub range: MotionResult,
}

impl MotionResolver for FixedResolver {
    fn resolve_motion(&self, _motion: &str, _count: usize) -> Option<MotionResult> {
        Some(self.range)
    }

    fn resolve_text_object(&self, _object: TextObject, _count: usize) -> Option<MotionResult> {
        Some(self.range)
    }

    fn current_line_range(&self) -> Option<MotionResult> {
        Some(self.range)
    }
}

#[cfg(test)]
const fn key(c: char) -> KeyEvent {
    KeyEvent::new(KeyCode::Char(c), KeyModifiers::NONE, KeyEventKind::Press)
}

#[cfg(test)]
const fn ctrl(c: char) -> KeyEvent {
    KeyEvent::new(KeyCode::Char(c), KeyModifiers::CONTROL, KeyEventKind::Press)
}

#[cfg(test)]
const fn esc() -> KeyEvent {
    KeyEvent::new(KeyCode::Escape, KeyModifiers::NONE, KeyEventKind::Press)
}

impl VimState {
    /// Process a single key event and return the resulting action.
    ///
    /// Incomplete sequences (e.g. a pending `"` register prefix) return
    /// [`VimAction::None`].  The caller should continue feeding keys until a
    /// concrete action is produced.
    pub fn process_key(&mut self, key: KeyEvent, resolver: &dyn MotionResolver) -> VimAction {
        if key.kind != KeyEventKind::Press {
            return VimAction::None;
        }

        let previous_mode = self.mode;
        let action = match self.mode {
            Mode::Normal => self.process_normal_key(key, resolver),
            Mode::OperatorPending => self.process_operator_pending_key(key, resolver),
            Mode::Visual(_) => self.process_visual_key(key, resolver),
            Mode::Insert | Mode::Replace => self.process_insert_key(key),
            Mode::InsertNormal => self.process_insert_normal_key(key),
            Mode::Terminal | Mode::Ex | Mode::Select(_) => VimAction::None,
            _ => {
                self.reset();
                VimAction::None
            }
        };

        self.update_recording(key, previous_mode, &action);
        action
    }

    // ------------------------------------------------------------------
    // Normal mode
    // ------------------------------------------------------------------

    fn process_normal_key(&mut self, key: KeyEvent, resolver: &dyn MotionResolver) -> VimAction {
        // Resolve pending prefix keys before anything else.
        if !self.key_buffer.is_empty()
            && let Some(action) = self.resolve_normal_prefix(key, resolver)
        {
            return action;
        }

        match (key.code, key.modifiers) {
            // Count digits.  A leading '0' is the `0` motion, not a count.
            (KeyCode::Char(c), m) if m.is_empty() && c.is_ascii_digit() => {
                if c == '0' && self.count.is_none() {
                    self.clear_keys();
                    return VimAction::ExecuteMotion {
                        motion: "0".to_string(),
                        count: 1,
                    };
                }
                self.push_count(c.to_digit(10).unwrap());
                VimAction::None
            }

            // Register prefix.
            (KeyCode::Char('"'), m) if m.is_empty() => {
                self.push_key("\"".to_string());
                VimAction::None
            }

            // Simple motions.
            (KeyCode::Char(c), m)
                if m.is_empty()
                    && matches!(
                        c,
                        'h' | 'j' | 'k' | 'l' | 'w' | 'b' | 'e' | 'W' | 'B' | 'E' | '%'
                    ) =>
            {
                let motion = c.to_string();
                let count = self.take_count();
                self.clear_keys();
                VimAction::ExecuteMotion { motion, count }
            }

            // Line motions.
            (KeyCode::Char('$'), m) if m.is_empty() => self.emit_motion("$"),
            (KeyCode::Char('^'), m) if m.is_empty() => self.emit_motion("^"),
            (KeyCode::Char('_'), m) if m.is_empty() => self.emit_motion("_"),
            (KeyCode::Char('+'), m) if m.is_empty() => self.emit_motion("+"),
            (KeyCode::Char('-'), m) if m.is_empty() => self.emit_motion("-"),
            (KeyCode::Char('|'), m) if m.is_empty() => self.emit_motion("|"),

            // Paragraph / sentence motions.
            (KeyCode::Char('{'), m) if m.is_empty() => self.emit_motion("{"),
            (KeyCode::Char('}'), m) if m.is_empty() => self.emit_motion("}"),
            (KeyCode::Char('('), m) if m.is_empty() => self.emit_motion("("),
            (KeyCode::Char(')'), m) if m.is_empty() => self.emit_motion(")"),

            // Screen motions.
            (KeyCode::Char('H'), m) if m.is_empty() => self.emit_motion("H"),
            (KeyCode::Char('M'), m) if m.is_empty() => self.emit_motion("M"),
            (KeyCode::Char('L'), m) if m.is_empty() => self.emit_motion("L"),

            // Goto line.
            (KeyCode::Char('G'), m) if m.is_empty() => self.emit_motion("G"),

            // Prefix keys that need a second character.
            (KeyCode::Char(c), m) if m.is_empty() && matches!(c, 'f' | 'F' | 't' | 'T') => {
                self.push_key(c.to_string());
                VimAction::None
            }
            (KeyCode::Char('g'), m) if m.is_empty() => {
                self.push_key("g".to_string());
                VimAction::None
            }
            (KeyCode::Char('z'), m) if m.is_empty() => {
                self.push_key("z".to_string());
                VimAction::None
            }
            (KeyCode::Char('m'), m) if m.is_empty() => {
                self.push_key("m".to_string());
                VimAction::None
            }
            (KeyCode::Char('\''), m) if m.is_empty() => {
                self.push_key("'".to_string());
                VimAction::None
            }
            (KeyCode::Char('`'), m) if m.is_empty() => {
                self.push_key("`".to_string());
                VimAction::None
            }
            (KeyCode::Char('q'), m) if m.is_empty() => {
                self.push_key("q".to_string());
                VimAction::None
            }
            (KeyCode::Char('@'), m) if m.is_empty() => {
                self.push_key("@".to_string());
                VimAction::None
            }
            (KeyCode::Char('r'), m) if m.is_empty() => {
                self.push_key("r".to_string());
                VimAction::None
            }

            // Operators.
            (KeyCode::Char('d'), m) if m.is_empty() => self.start_operator_key(Operator::Delete),
            (KeyCode::Char('c'), m) if m.is_empty() => self.start_operator_key(Operator::Change),
            (KeyCode::Char('y'), m) if m.is_empty() => self.start_operator_key(Operator::Yank),
            (KeyCode::Char('>'), m) if m.is_empty() => {
                self.start_operator_key(Operator::ShiftRight)
            }
            (KeyCode::Char('<'), m) if m.is_empty() => self.start_operator_key(Operator::ShiftLeft),
            (KeyCode::Char('='), m) if m.is_empty() => self.start_operator_key(Operator::Indent),

            // Mode switches.
            (KeyCode::Char('i'), m) if m.is_empty() => {
                self.reset();
                self.set_mode(Mode::Insert);
                VimAction::EnterMode(Mode::Insert)
            }
            (KeyCode::Char('I'), m) if m.is_empty() => {
                self.reset();
                self.set_mode(Mode::Insert);
                VimAction::InsertAtLineStart
            }
            (KeyCode::Char('a'), m) if m.is_empty() => {
                self.reset();
                self.set_mode(Mode::Insert);
                VimAction::AppendAtCursor
            }
            (KeyCode::Char('A'), m) if m.is_empty() => {
                self.reset();
                self.set_mode(Mode::Insert);
                VimAction::AppendAtLineEnd
            }
            (KeyCode::Char('o'), m) if m.is_empty() => {
                self.reset();
                self.set_mode(Mode::Insert);
                VimAction::OpenLineBelow
            }
            (KeyCode::Char('O'), m) if m.is_empty() => {
                self.reset();
                self.set_mode(Mode::Insert);
                VimAction::OpenLineAbove
            }

            // Visual mode.
            (KeyCode::Char('v'), m) if m.is_empty() => {
                let (line, col) = self.current_cursor();
                self.enter_visual(VisualMode::Char, line, col);
                VimAction::EnterMode(Mode::Visual(VisualMode::Char))
            }
            (KeyCode::Char('V'), m) if m.is_empty() => {
                let (line, col) = self.current_cursor();
                self.enter_visual(VisualMode::Line, line, col);
                VimAction::EnterMode(Mode::Visual(VisualMode::Line))
            }
            (KeyCode::Char('v'), KeyModifiers::CONTROL) => {
                let (line, col) = self.current_cursor();
                self.enter_visual(VisualMode::Block, line, col);
                VimAction::EnterMode(Mode::Visual(VisualMode::Block))
            }

            // Scrolling.
            (KeyCode::Char('e'), KeyModifiers::CONTROL) => {
                self.reset();
                VimAction::ScrollDown
            }
            (KeyCode::Char('y'), KeyModifiers::CONTROL) => {
                self.reset();
                VimAction::ScrollUp
            }
            (KeyCode::Char('d'), KeyModifiers::CONTROL) => {
                self.reset();
                VimAction::ScrollHalfPageDown
            }
            (KeyCode::Char('u'), KeyModifiers::CONTROL) => {
                self.reset();
                VimAction::ScrollHalfPageUp
            }
            (KeyCode::Char('f'), KeyModifiers::CONTROL) => {
                self.reset();
                VimAction::ScrollPageDown
            }
            (KeyCode::Char('b'), KeyModifiers::CONTROL) => {
                self.reset();
                VimAction::ScrollPageUp
            }

            // Command line / search.
            (KeyCode::Char(':'), m) if m.is_empty() => {
                self.reset();
                VimAction::ShowCommandLine
            }
            (KeyCode::Char('/'), m) if m.is_empty() => {
                self.reset();
                VimAction::ShowSearchForward
            }
            (KeyCode::Char('?'), m) if m.is_empty() => {
                self.reset();
                VimAction::ShowSearchBackward
            }

            // Common editing commands.
            (KeyCode::Char('u'), m) if m.is_empty() => {
                self.reset();
                VimAction::Undo
            }
            (KeyCode::Char('r'), KeyModifiers::CONTROL) => {
                self.reset();
                VimAction::Redo
            }
            (KeyCode::Char('.'), m) if m.is_empty() => {
                self.reset();
                VimAction::Repeat
            }
            (KeyCode::Char('p'), m) if m.is_empty() => {
                let register = self.take_register();
                self.reset();
                VimAction::Put {
                    register,
                    after: true,
                }
            }
            (KeyCode::Char('P'), m) if m.is_empty() => {
                let register = self.take_register();
                self.reset();
                VimAction::Put {
                    register,
                    after: false,
                }
            }
            (KeyCode::Char('x'), m) if m.is_empty() => {
                let register = self.take_register();
                self.reset();
                VimAction::DeleteChar { register }
            }
            (KeyCode::Char('X'), m) if m.is_empty() => {
                self.reset();
                VimAction::DeleteCharBefore
            }
            (KeyCode::Char('~'), m) if m.is_empty() => {
                self.reset();
                VimAction::ToggleCase
            }
            (KeyCode::Char('a'), KeyModifiers::CONTROL) => {
                self.reset();
                VimAction::IncrementNumber
            }
            (KeyCode::Char('x'), KeyModifiers::CONTROL) => {
                self.reset();
                VimAction::DecrementNumber
            }

            // Cancel.
            (KeyCode::Escape, _) => {
                self.reset();
                VimAction::None
            }

            _ => VimAction::None,
        }
    }

    fn resolve_normal_prefix(
        &mut self,
        key: KeyEvent,
        _resolver: &dyn MotionResolver,
    ) -> Option<VimAction> {
        let prefix = self.key_buffer.back()?.clone();

        match prefix.as_str() {
            "\"" => {
                if let KeyCode::Char(c) = key.code {
                    self.set_register(c);
                    self.clear_keys();
                } else {
                    self.reset();
                }
                Some(VimAction::None)
            }
            "f" | "F" | "t" | "T" => {
                if let KeyCode::Char(c) = key.code {
                    self.key_buffer.pop_back();
                    let motion = format!("{}:{}", prefix, c);
                    let count = self.take_count();
                    self.clear_keys();
                    Some(VimAction::ExecuteMotion { motion, count })
                } else {
                    self.reset();
                    Some(VimAction::None)
                }
            }
            "m" => {
                if let KeyCode::Char(c) = key.code {
                    self.clear_keys();
                    Some(VimAction::SetMark(c))
                } else {
                    self.reset();
                    Some(VimAction::None)
                }
            }
            "\'" => {
                if let KeyCode::Char(c) = key.code {
                    self.clear_keys();
                    Some(VimAction::JumpToMark {
                        name: c,
                        exact: false,
                    })
                } else {
                    self.reset();
                    Some(VimAction::None)
                }
            }
            "`" => {
                if let KeyCode::Char(c) = key.code {
                    self.clear_keys();
                    Some(VimAction::JumpToMark {
                        name: c,
                        exact: true,
                    })
                } else {
                    self.reset();
                    Some(VimAction::None)
                }
            }
            "q" => {
                if let KeyCode::Char(c) = key.code {
                    self.clear_keys();
                    Some(VimAction::RecordMacro(c))
                } else {
                    self.reset();
                    Some(VimAction::None)
                }
            }
            "@" => {
                if let KeyCode::Char(c) = key.code {
                    self.clear_keys();
                    Some(VimAction::PlayMacro(c))
                } else {
                    self.reset();
                    Some(VimAction::None)
                }
            }
            "r" => {
                if let KeyCode::Char(c) = key.code {
                    self.clear_keys();
                    Some(VimAction::ReplaceChar(c))
                } else {
                    self.reset();
                    Some(VimAction::None)
                }
            }
            "g" => self.resolve_g_prefix(key),
            "z" => self.resolve_z_prefix(key),
            _ => {
                // Unknown prefix: drop it and let the caller reprocess the key
                // by returning None.
                self.key_buffer.pop_back();
                None
            }
        }
    }

    fn resolve_g_prefix(&mut self, key: KeyEvent) -> Option<VimAction> {
        self.key_buffer.pop_back();
        if key.modifiers.is_empty()
            && let KeyCode::Char(c) = key.code
        {
            match c {
                'g' => return Some(self.emit_motion("gg")),
                'e' => return Some(self.emit_motion("ge")),
                'E' => return Some(self.emit_motion("gE")),
                '_' => return Some(self.emit_motion("g_")),
                '0' => return Some(self.emit_motion("g0")),
                '^' => return Some(self.emit_motion("g^")),
                '$' => return Some(self.emit_motion("g$")),
                'm' => return Some(self.emit_motion("gm")),
                'f' => return Some(VimAction::SwitchToAlternateFile),
                'J' => return Some(VimAction::JoinLines),
                _ => {}
            }
        }
        self.reset();
        Some(VimAction::None)
    }

    fn resolve_z_prefix(&mut self, key: KeyEvent) -> Option<VimAction> {
        self.key_buffer.pop_back();
        if key.modifiers.is_empty()
            && let KeyCode::Char(c) = key.code
        {
            match c {
                't' => return Some(VimAction::ScrollTop),
                'z' | '.' => return Some(VimAction::ScrollMiddle),
                'b' | '-' => return Some(VimAction::ScrollBottom),
                _ => {}
            }
        }
        self.reset();
        Some(VimAction::None)
    }

    // ------------------------------------------------------------------
    // Operator-pending mode
    // ------------------------------------------------------------------

    fn process_operator_pending_key(
        &mut self,
        key: KeyEvent,
        resolver: &dyn MotionResolver,
    ) -> VimAction {
        // Resolve pending prefix keys first.
        if !self.key_buffer.is_empty()
            && let Some(action) = self.resolve_operator_prefix(key, resolver)
        {
            return action;
        }

        match (key.code, key.modifiers) {
            (KeyCode::Char(c), m) if m.is_empty() && c.is_ascii_digit() => {
                self.push_count(c.to_digit(10).unwrap());
                VimAction::None
            }

            // Text-object prefix.
            (KeyCode::Char(c), m) if m.is_empty() && matches!(c, 'i' | 'a') => {
                self.push_key(c.to_string());
                VimAction::None
            }

            // Repeat operator means "current line" (e.g. `dd`, `cc`, `yy`).
            (KeyCode::Char('d'), m) if m.is_empty() && self.has_operator(Operator::Delete) => {
                self.complete_operator_current_line(resolver)
            }
            (KeyCode::Char('c'), m) if m.is_empty() && self.has_operator(Operator::Change) => {
                self.complete_operator_current_line(resolver)
            }
            (KeyCode::Char('y'), m) if m.is_empty() && self.has_operator(Operator::Yank) => {
                self.complete_operator_current_line(resolver)
            }
            (KeyCode::Char('>'), m) if m.is_empty() && self.has_operator(Operator::ShiftRight) => {
                self.complete_operator_current_line(resolver)
            }
            (KeyCode::Char('<'), m) if m.is_empty() && self.has_operator(Operator::ShiftLeft) => {
                self.complete_operator_current_line(resolver)
            }
            (KeyCode::Char('='), m) if m.is_empty() && self.has_operator(Operator::Indent) => {
                self.complete_operator_current_line(resolver)
            }

            // Simple motions.
            (KeyCode::Char(c), m)
                if m.is_empty()
                    && matches!(
                        c,
                        'h' | 'j' | 'k' | 'l' | 'w' | 'b' | 'e' | 'W' | 'B' | 'E' | '%'
                    ) =>
            {
                self.complete_operator_motion(&c.to_string(), resolver)
            }

            // Line motions.
            (KeyCode::Char('0'), m) if m.is_empty() => self.complete_operator_motion("0", resolver),
            (KeyCode::Char('$'), m) if m.is_empty() => self.complete_operator_motion("$", resolver),
            (KeyCode::Char('^'), m) if m.is_empty() => self.complete_operator_motion("^", resolver),
            (KeyCode::Char('_'), m) if m.is_empty() => self.complete_operator_motion("_", resolver),
            (KeyCode::Char('+'), m) if m.is_empty() => self.complete_operator_motion("+", resolver),
            (KeyCode::Char('-'), m) if m.is_empty() => self.complete_operator_motion("-", resolver),
            (KeyCode::Char('|'), m) if m.is_empty() => self.complete_operator_motion("|", resolver),

            // Paragraph / sentence motions.
            (KeyCode::Char('{'), m) if m.is_empty() => self.complete_operator_motion("{", resolver),
            (KeyCode::Char('}'), m) if m.is_empty() => self.complete_operator_motion("}", resolver),
            (KeyCode::Char('('), m) if m.is_empty() => self.complete_operator_motion("(", resolver),
            (KeyCode::Char(')'), m) if m.is_empty() => self.complete_operator_motion(")", resolver),

            // Screen motions.
            (KeyCode::Char('H'), m) if m.is_empty() => self.complete_operator_motion("H", resolver),
            (KeyCode::Char('M'), m) if m.is_empty() => self.complete_operator_motion("M", resolver),
            (KeyCode::Char('L'), m) if m.is_empty() => self.complete_operator_motion("L", resolver),

            // Goto line.
            (KeyCode::Char('G'), m) if m.is_empty() => self.complete_operator_motion("G", resolver),

            // Prefix keys.
            (KeyCode::Char(c), m) if m.is_empty() && matches!(c, 'f' | 'F' | 't' | 'T') => {
                self.push_key(c.to_string());
                VimAction::None
            }
            (KeyCode::Char('g'), m) if m.is_empty() => {
                self.push_key("g".to_string());
                VimAction::None
            }

            // Cancel.
            (KeyCode::Escape, _) => {
                self.reset();
                VimAction::None
            }

            _ => {
                self.reset();
                VimAction::None
            }
        }
    }

    fn resolve_operator_prefix(
        &mut self,
        key: KeyEvent,
        resolver: &dyn MotionResolver,
    ) -> Option<VimAction> {
        let prefix = self.key_buffer.back()?.clone();

        match prefix.as_str() {
            "f" | "F" | "t" | "T" => {
                if let KeyCode::Char(c) = key.code {
                    self.key_buffer.pop_back();
                    let motion = format!("{}:{}", prefix, c);
                    Some(self.complete_operator_motion(&motion, resolver))
                } else {
                    self.reset();
                    Some(VimAction::None)
                }
            }
            "g" => {
                self.key_buffer.pop_back();
                if key.modifiers.is_empty()
                    && let KeyCode::Char('g') = key.code
                {
                    return Some(self.complete_operator_motion("gg", resolver));
                }
                self.reset();
                Some(VimAction::None)
            }
            "i" | "a" => {
                if let KeyCode::Char(c) = key.code {
                    let inner = prefix == "i";
                    self.key_buffer.pop_back();
                    if let Some(object) = text_object_from_char(c, inner) {
                        return Some(self.complete_operator_text_object(object, resolver));
                    }
                }
                self.reset();
                Some(VimAction::None)
            }
            _ => {
                self.key_buffer.pop_back();
                None
            }
        }
    }

    fn complete_operator_motion(
        &mut self,
        motion: &str,
        resolver: &dyn MotionResolver,
    ) -> VimAction {
        let op_state = match self.operator_pending.take() {
            Some(s) => s,
            None => {
                self.reset();
                return VimAction::None;
            }
        };
        let motion_count = self.count.unwrap_or(1);
        let count = op_state.count.saturating_mul(motion_count);
        let register = op_state.register;
        let range = resolver.resolve_motion(motion, count);
        self.reset();
        match range {
            Some(range) => operator_action(op_state.operator, range, register),
            None => VimAction::None,
        }
    }

    fn complete_operator_text_object(
        &mut self,
        object: TextObject,
        resolver: &dyn MotionResolver,
    ) -> VimAction {
        let op_state = match self.operator_pending.take() {
            Some(s) => s,
            None => {
                self.reset();
                return VimAction::None;
            }
        };
        let motion_count = self.count.unwrap_or(1);
        let count = op_state.count.saturating_mul(motion_count);
        let register = op_state.register;
        let range = resolver.resolve_text_object(object, count);
        self.reset();
        match range {
            Some(range) => operator_action(op_state.operator, range, register),
            None => VimAction::None,
        }
    }

    fn complete_operator_current_line(&mut self, resolver: &dyn MotionResolver) -> VimAction {
        let op_state = match self.operator_pending.take() {
            Some(s) => s,
            None => {
                self.reset();
                return VimAction::None;
            }
        };
        let register = op_state.register;
        let range = resolver.current_line_range();
        self.reset();
        match range {
            Some(range) => operator_action(op_state.operator, range, register),
            None => VimAction::None,
        }
    }

    // ------------------------------------------------------------------
    // Visual mode
    // ------------------------------------------------------------------

    fn process_visual_key(&mut self, key: KeyEvent, _resolver: &dyn MotionResolver) -> VimAction {
        match (key.code, key.modifiers) {
            (KeyCode::Escape, _) | (KeyCode::Char('c'), KeyModifiers::CONTROL) => {
                self.exit_visual();
                VimAction::EnterMode(Mode::Normal)
            }
            (KeyCode::Char('v'), m) if m.is_empty() => {
                if matches!(self.mode, Mode::Visual(VisualMode::Char)) {
                    self.exit_visual();
                    VimAction::EnterMode(Mode::Normal)
                } else {
                    self.set_mode(Mode::Visual(VisualMode::Char));
                    VimAction::EnterMode(Mode::Visual(VisualMode::Char))
                }
            }
            (KeyCode::Char('V'), m) if m.is_empty() => {
                self.set_mode(Mode::Visual(VisualMode::Line));
                VimAction::EnterMode(Mode::Visual(VisualMode::Line))
            }
            (KeyCode::Char('y'), m) if m.is_empty() => {
                let range = self.visual_selection_range();
                self.exit_visual();
                VimAction::Yank {
                    range,
                    register: self.take_register(),
                }
            }
            (KeyCode::Char('d'), m) if m.is_empty() => {
                let range = self.visual_selection_range();
                self.exit_visual();
                VimAction::Delete {
                    range,
                    register: self.take_register(),
                }
            }
            (KeyCode::Char('c'), m) if m.is_empty() => {
                let range = self.visual_selection_range();
                self.exit_visual();
                VimAction::Change {
                    range,
                    register: self.take_register(),
                }
            }
            (KeyCode::Char('>'), m) if m.is_empty() => {
                let range = self.visual_selection_range();
                self.exit_visual();
                VimAction::Indent { range }
            }
            (KeyCode::Char('<'), m) if m.is_empty() => {
                let range = self.visual_selection_range();
                self.exit_visual();
                VimAction::Unindent { range }
            }
            _ => VimAction::None,
        }
    }

    // ------------------------------------------------------------------
    // Insert / replace mode
    // ------------------------------------------------------------------

    fn process_insert_key(&mut self, key: KeyEvent) -> VimAction {
        match (key.code, key.modifiers) {
            (KeyCode::Escape, _) | (KeyCode::Char('c'), KeyModifiers::CONTROL) => {
                self.set_mode(Mode::Normal);
                VimAction::EnterMode(Mode::Normal)
            }
            (KeyCode::Char('o'), KeyModifiers::CONTROL) => {
                self.set_mode(Mode::InsertNormal);
                VimAction::EnterMode(Mode::InsertNormal)
            }
            (KeyCode::Char(c), m) if m.is_empty() => VimAction::InsertChar(c),
            _ => VimAction::None,
        }
    }

    fn process_insert_normal_key(&mut self, key: KeyEvent) -> VimAction {
        match (key.code, key.modifiers) {
            (KeyCode::Escape, _) | (KeyCode::Char('c'), KeyModifiers::CONTROL) => {
                self.set_mode(Mode::Insert);
                VimAction::EnterMode(Mode::Insert)
            }
            _ => {
                // Single normal-mode command, then back to insert.
                let action = self.process_normal_key(
                    key,
                    &FixedResolver {
                        range: MotionResult {
                            start_line: 0,
                            start_col: 0,
                            end_line: 0,
                            end_col: 0,
                            inclusive: false,
                            linewise: false,
                        },
                    },
                );
                if !matches!(action, VimAction::None) {
                    self.set_mode(Mode::Insert);
                }
                action
            }
        }
    }

    // ------------------------------------------------------------------
    // Helpers
    // ------------------------------------------------------------------

    fn emit_motion(&mut self, motion: &str) -> VimAction {
        let count = self.take_count();
        self.clear_keys();
        VimAction::ExecuteMotion {
            motion: motion.to_string(),
            count,
        }
    }

    fn start_operator_key(&mut self, op: Operator) -> VimAction {
        let count = self.count.take();
        let register = self.register.take();
        self.start_operator(op, count, register);
        VimAction::None
    }

    /// Return a default cursor position.  The dispatcher does not store cursor
    /// state; this is only used when entering visual mode without an external
    /// resolver.
    fn current_cursor(&self) -> (usize, usize) {
        self.visual_selection
            .as_ref()
            .map(|s| (s.cursor_line, s.cursor_col))
            .unwrap_or((0, 0))
    }

    /// Build a [`MotionResult`] from the current visual selection.
    fn visual_selection_range(&self) -> MotionResult {
        self.visual_selection
            .as_ref()
            .map(|sel| {
                let (sl, el, sc, ec) = sel.normalized();
                MotionResult {
                    start_line: sl,
                    start_col: sc,
                    end_line: el,
                    end_col: ec,
                    inclusive: true,
                    linewise: matches!(sel.mode, VisualMode::Line),
                }
            })
            .unwrap_or(MotionResult {
                start_line: 0,
                start_col: 0,
                end_line: 0,
                end_col: 0,
                inclusive: false,
                linewise: false,
            })
    }
}

impl VimState {
    /// Update dot-repeat recording based on the key that was just processed.
    fn update_recording(&mut self, key: KeyEvent, previous_mode: Mode, action: &VimAction) {
        if self.recording_change {
            self.change_keys.push(key);

            if is_change_action(action) {
                self.finish_change();
            } else if previous_mode.is_inserting()
                && matches!(action, VimAction::EnterMode(Mode::Normal))
            {
                // Leaving insert/replace mode completes the current change.
                self.finish_change();
            } else if matches!(action, VimAction::None)
                && self.mode == Mode::Normal
                && self.operator_pending.is_none()
                && self.key_buffer.is_empty()
            {
                // An operator or prefix was cancelled.
                self.abort_recording();
            } else if self.should_abort_recording(action) {
                self.abort_recording();
            }
        } else if self.should_start_recording(action) {
            self.recording_change = true;
            self.change_keys.push(key);
            if is_change_action(action) {
                self.finish_change();
            }
        }
    }

    fn should_start_recording(&self, action: &VimAction) -> bool {
        if is_insert_entry_action(action) {
            return true;
        }
        if is_change_action(action) {
            return true;
        }
        // Operator start (e.g. `d`, `c`, `>`). Yank starts recording too but is
        // discarded when the operation completes.
        if self.mode == Mode::OperatorPending && matches!(action, VimAction::None) {
            return true;
        }
        // `r` replace-char prefix starts a two-key change.
        if self.key_buffer.back().map(|s| s.as_str()) == Some("r")
            && matches!(action, VimAction::None)
        {
            return true;
        }
        false
    }

    fn should_abort_recording(&self, action: &VimAction) -> bool {
        if matches!(action, VimAction::None) {
            return false;
        }
        if is_change_action(action) || is_insert_entry_action(action) {
            return false;
        }
        // Stable normal-mode non-change action (scroll, yank, search, etc.).
        self.mode == Mode::Normal && self.operator_pending.is_none() && self.key_buffer.is_empty()
    }
}

/// Returns true for actions that mutate buffer text.
fn is_change_action(action: &VimAction) -> bool {
    match action {
        VimAction::Delete { .. }
        | VimAction::Change { .. }
        | VimAction::Put { .. }
        | VimAction::DeleteChar { .. }
        | VimAction::DeleteCharBefore
        | VimAction::ReplaceChar(_)
        | VimAction::ToggleCase
        | VimAction::SwapCase { .. }
        | VimAction::MakeUpperCase { .. }
        | VimAction::MakeLowerCase { .. }
        | VimAction::Indent { .. }
        | VimAction::Unindent { .. }
        | VimAction::JoinLines
        | VimAction::FormatLine
        | VimAction::IncrementNumber
        | VimAction::DecrementNumber
        | VimAction::Substitute { .. } => true,
        VimAction::ExecuteOperator { operator, .. } => !matches!(operator, Operator::Yank),
        _ => false,
    }
}

/// Returns true for actions that enter insert/replace mode and therefore keep
/// recording until the mode returns to normal.
fn is_insert_entry_action(action: &VimAction) -> bool {
    matches!(
        action,
        VimAction::EnterMode(Mode::Insert)
            | VimAction::InsertAtCursor
            | VimAction::InsertAtLineStart
            | VimAction::AppendAtCursor
            | VimAction::AppendAtLineEnd
            | VimAction::OpenLineAbove
            | VimAction::OpenLineBelow
    )
}

/// Map an operator and range to the most specific [`VimAction`].
fn operator_action(operator: Operator, range: MotionResult, register: Option<char>) -> VimAction {
    match operator {
        Operator::Delete => VimAction::Delete { range, register },
        Operator::Change => VimAction::Change { range, register },
        Operator::Yank => VimAction::Yank { range, register },
        Operator::ShiftRight => VimAction::Indent { range },
        Operator::ShiftLeft => VimAction::Unindent { range },
        Operator::Indent => VimAction::Indent { range },
        Operator::UpperCase => VimAction::MakeUpperCase { range },
        Operator::LowerCase => VimAction::MakeLowerCase { range },
        Operator::SwapCase => VimAction::SwapCase { range },
        _ => VimAction::ExecuteOperator { operator, range },
    }
}

/// Parse a text-object character pair (`iw`, `a"`, etc.).
fn text_object_from_char(c: char, inner: bool) -> Option<TextObject> {
    match c {
        'w' => Some(TextObject::Word { inner }),
        'W' => Some(TextObject::BigWord { inner }),
        's' => Some(TextObject::Sentence { inner }),
        'p' => Some(TextObject::Paragraph { inner }),
        '"' => Some(TextObject::Quote { quote: '"', inner }),
        '\'' => Some(TextObject::Quote { quote: '\'', inner }),
        '`' => Some(TextObject::Quote { quote: '`', inner }),
        '(' | ')' | 'b' => Some(TextObject::Bracket {
            open: '(',
            close: ')',
            inner,
        }),
        '{' | '}' | 'B' => Some(TextObject::Bracket {
            open: '{',
            close: '}',
            inner,
        }),
        '[' | ']' => Some(TextObject::Bracket {
            open: '[',
            close: ']',
            inner,
        }),
        '<' | '>' => Some(TextObject::Bracket {
            open: '<',
            close: '>',
            inner,
        }),
        't' => Some(TextObject::Tag { inner }),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn fixed_range() -> MotionResult {
        MotionResult {
            start_line: 1,
            start_col: 2,
            end_line: 3,
            end_col: 4,
            inclusive: true,
            linewise: false,
        }
    }

    fn resolver() -> FixedResolver {
        FixedResolver {
            range: fixed_range(),
        }
    }

    #[test]
    fn simple_motion_emits_action() {
        let mut s = VimState::new();
        assert_eq!(
            s.process_key(key('h'), &resolver()),
            VimAction::ExecuteMotion {
                motion: "h".to_string(),
                count: 1
            }
        );
        assert!(s.mode.is_normal());
    }

    #[test]
    fn motion_with_count() {
        let mut s = VimState::new();
        s.process_key(key('5'), &resolver());
        assert_eq!(
            s.process_key(key('j'), &resolver()),
            VimAction::ExecuteMotion {
                motion: "j".to_string(),
                count: 5
            }
        );
    }

    #[test]
    fn zero_is_motion_when_no_count() {
        let mut s = VimState::new();
        assert_eq!(
            s.process_key(key('0'), &resolver()),
            VimAction::ExecuteMotion {
                motion: "0".to_string(),
                count: 1
            }
        );
    }

    #[test]
    fn zero_is_digit_when_count_started() {
        let mut s = VimState::new();
        s.process_key(key('1'), &resolver());
        s.process_key(key('0'), &resolver());
        assert_eq!(
            s.process_key(key('l'), &resolver()),
            VimAction::ExecuteMotion {
                motion: "l".to_string(),
                count: 10
            }
        );
    }

    #[test]
    fn register_prefix_sets_register() {
        let mut s = VimState::new();
        assert_eq!(s.process_key(key('"'), &resolver()), VimAction::None);
        assert_eq!(s.process_key(key('a'), &resolver()), VimAction::None);
        s.process_key(key('y'), &resolver());
        s.process_key(key('w'), &resolver());
        assert_eq!(s.register, None);
    }

    #[test]
    fn delete_operator_pending_then_motion() {
        let mut s = VimState::new();
        assert_eq!(s.process_key(key('d'), &resolver()), VimAction::None);
        assert_eq!(s.mode, Mode::OperatorPending);
        assert_eq!(
            s.process_key(key('w'), &resolver()),
            VimAction::Delete {
                range: fixed_range(),
                register: None
            }
        );
        assert!(s.mode.is_normal());
    }

    #[test]
    fn change_operator_with_count_and_register() {
        let mut s = VimState::new();
        s.process_key(key('"'), &resolver());
        s.process_key(key('b'), &resolver());
        s.process_key(key('2'), &resolver());
        s.process_key(key('c'), &resolver());
        s.process_key(key('3'), &resolver());
        assert_eq!(
            s.process_key(key('l'), &resolver()),
            VimAction::Change {
                range: fixed_range(),
                register: Some('b')
            }
        );
    }

    #[test]
    fn yank_current_line() {
        let mut s = VimState::new();
        s.process_key(key('y'), &resolver());
        assert_eq!(
            s.process_key(key('y'), &resolver()),
            VimAction::Yank {
                range: fixed_range(),
                register: None
            }
        );
    }

    #[test]
    fn shift_right_operator() {
        let mut s = VimState::new();
        s.process_key(key('>'), &resolver());
        assert_eq!(
            s.process_key(key('>'), &resolver()),
            VimAction::Indent {
                range: fixed_range()
            }
        );
    }

    #[test]
    fn find_motion() {
        let mut s = VimState::new();
        s.process_key(key('f'), &resolver());
        assert_eq!(
            s.process_key(key('x'), &resolver()),
            VimAction::ExecuteMotion {
                motion: "f:x".to_string(),
                count: 1
            }
        );
    }

    #[test]
    fn text_object_delete_inner_word() {
        let mut s = VimState::new();
        s.process_key(key('d'), &resolver());
        s.process_key(key('i'), &resolver());
        assert_eq!(
            s.process_key(key('w'), &resolver()),
            VimAction::Delete {
                range: fixed_range(),
                register: None
            }
        );
    }

    #[test]
    fn text_object_change_around_quote() {
        let mut s = VimState::new();
        s.process_key(key('c'), &resolver());
        s.process_key(key('a'), &resolver());
        assert_eq!(
            s.process_key(key('"'), &resolver()),
            VimAction::Change {
                range: fixed_range(),
                register: None
            }
        );
    }

    #[test]
    fn gg_motion() {
        let mut s = VimState::new();
        s.process_key(key('g'), &resolver());
        assert_eq!(
            s.process_key(key('g'), &resolver()),
            VimAction::ExecuteMotion {
                motion: "gg".to_string(),
                count: 1
            }
        );
    }

    #[test]
    fn g_motion() {
        let mut s = VimState::new();
        assert_eq!(
            s.process_key(key('G'), &resolver()),
            VimAction::ExecuteMotion {
                motion: "G".to_string(),
                count: 1
            }
        );
    }

    #[test]
    fn scroll_commands() {
        let mut s = VimState::new();
        assert_eq!(s.process_key(ctrl('e'), &resolver()), VimAction::ScrollDown);
        assert_eq!(s.process_key(ctrl('y'), &resolver()), VimAction::ScrollUp);
        assert_eq!(
            s.process_key(ctrl('d'), &resolver()),
            VimAction::ScrollHalfPageDown
        );
        assert_eq!(
            s.process_key(ctrl('u'), &resolver()),
            VimAction::ScrollHalfPageUp
        );
    }

    #[test]
    fn mode_switches() {
        let mut s = VimState::new();
        assert_eq!(
            s.process_key(key('i'), &resolver()),
            VimAction::EnterMode(Mode::Insert)
        );
        s.set_mode(Mode::Normal);
        assert_eq!(
            s.process_key(key('I'), &resolver()),
            VimAction::InsertAtLineStart
        );
        s.set_mode(Mode::Normal);
        assert_eq!(
            s.process_key(key('a'), &resolver()),
            VimAction::AppendAtCursor
        );
        s.set_mode(Mode::Normal);
        assert_eq!(
            s.process_key(key('A'), &resolver()),
            VimAction::AppendAtLineEnd
        );
        s.set_mode(Mode::Normal);
        assert_eq!(
            s.process_key(key('o'), &resolver()),
            VimAction::OpenLineBelow
        );
        s.set_mode(Mode::Normal);
        assert_eq!(
            s.process_key(key('O'), &resolver()),
            VimAction::OpenLineAbove
        );
    }

    #[test]
    fn command_line_and_search() {
        let mut s = VimState::new();
        assert_eq!(
            s.process_key(key(':'), &resolver()),
            VimAction::ShowCommandLine
        );
        assert_eq!(
            s.process_key(key('/'), &resolver()),
            VimAction::ShowSearchForward
        );
        assert_eq!(
            s.process_key(key('?'), &resolver()),
            VimAction::ShowSearchBackward
        );
    }

    #[test]
    fn marks_and_macros() {
        let mut s = VimState::new();
        s.process_key(key('m'), &resolver());
        assert_eq!(
            s.process_key(key('a'), &resolver()),
            VimAction::SetMark('a')
        );

        s.process_key(key('\''), &resolver());
        assert_eq!(
            s.process_key(key('a'), &resolver()),
            VimAction::JumpToMark {
                name: 'a',
                exact: false
            }
        );

        s.process_key(key('q'), &resolver());
        assert_eq!(
            s.process_key(key('b'), &resolver()),
            VimAction::RecordMacro('b')
        );

        s.process_key(key('@'), &resolver());
        assert_eq!(
            s.process_key(key('c'), &resolver()),
            VimAction::PlayMacro('c')
        );
    }

    #[test]
    fn replace_char() {
        let mut s = VimState::new();
        s.process_key(key('r'), &resolver());
        assert_eq!(
            s.process_key(key('x'), &resolver()),
            VimAction::ReplaceChar('x')
        );
    }

    #[test]
    fn escape_clears_pending_operator() {
        let mut s = VimState::new();
        s.process_key(key('d'), &resolver());
        assert_eq!(s.mode, Mode::OperatorPending);
        assert_eq!(
            s.process_key(
                KeyEvent::new(KeyCode::Escape, KeyModifiers::NONE, KeyEventKind::Press),
                &resolver()
            ),
            VimAction::None
        );
        assert!(s.mode.is_normal());
        assert!(s.operator_pending.is_none());
    }

    #[test]
    fn visual_yank() {
        let mut s = VimState::new();
        s.enter_visual(VisualMode::Char, 0, 0);
        s.update_visual_cursor(0, 5);
        assert_eq!(
            s.process_key(key('y'), &resolver()),
            VimAction::Yank {
                range: MotionResult {
                    start_line: 0,
                    start_col: 0,
                    end_line: 0,
                    end_col: 5,
                    inclusive: true,
                    linewise: false,
                },
                register: None,
            }
        );
        assert!(s.mode.is_normal());
    }

    #[test]
    fn insert_escape_returns_to_normal() {
        let mut s = VimState::new();
        s.set_mode(Mode::Insert);
        assert_eq!(
            s.process_key(
                KeyEvent::new(KeyCode::Escape, KeyModifiers::NONE, KeyEventKind::Press),
                &resolver()
            ),
            VimAction::EnterMode(Mode::Normal)
        );
    }

    #[test]
    fn insert_char() {
        let mut s = VimState::new();
        s.set_mode(Mode::Insert);
        assert_eq!(
            s.process_key(key('x'), &resolver()),
            VimAction::InsertChar('x')
        );
    }

    #[test]
    fn dot_repeat_records_operator_motion() {
        let mut s = VimState::new();
        s.process_key(key('d'), &resolver());
        s.process_key(key('w'), &resolver());
        let keys = s.replay_last_change(1);
        assert_eq!(keys.len(), 2);
        assert_eq!(keys[0].code, KeyCode::Char('d'));
        assert_eq!(keys[1].code, KeyCode::Char('w'));
    }

    #[test]
    fn dot_repeat_records_insert_text() {
        let mut s = VimState::new();
        s.process_key(key('i'), &resolver());
        s.process_key(key('h'), &resolver());
        s.process_key(key('i'), &resolver());
        s.process_key(esc(), &resolver());
        let keys = s.replay_last_change(1);
        assert_eq!(keys.len(), 4);
        assert_eq!(keys[0].code, KeyCode::Char('i'));
        assert_eq!(keys[3].code, KeyCode::Escape);
    }

    #[test]
    fn dot_repeat_with_count() {
        let mut s = VimState::new();
        s.process_key(key('d'), &resolver());
        s.process_key(key('w'), &resolver());
        let keys = s.replay_last_change(3);
        assert_eq!(keys.len(), 3);
        assert_eq!(keys[0].code, KeyCode::Char('3'));
        assert_eq!(keys[1].code, KeyCode::Char('d'));
        assert_eq!(keys[2].code, KeyCode::Char('w'));
    }

    #[test]
    fn dot_repeat_original_count_not_recorded() {
        let mut s = VimState::new();
        s.process_key(key('2'), &resolver());
        s.process_key(key('d'), &resolver());
        s.process_key(key('w'), &resolver());
        let keys = s.replay_last_change(1);
        assert!(!keys.iter().any(|k| k.code == KeyCode::Char('2')));
    }

    #[test]
    fn dot_repeat_yank_not_recorded() {
        let mut s = VimState::new();
        s.process_key(key('y'), &resolver());
        s.process_key(key('w'), &resolver());
        assert!(s.last_change_keys.is_empty());
    }

    #[test]
    fn dot_repeat_single_key_change() {
        let mut s = VimState::new();
        s.process_key(key('x'), &resolver());
        let keys = s.replay_last_change(1);
        assert_eq!(keys.len(), 1);
        assert_eq!(keys[0].code, KeyCode::Char('x'));
    }

    #[test]
    fn dot_repeat_replace_char() {
        let mut s = VimState::new();
        s.process_key(key('r'), &resolver());
        s.process_key(key('z'), &resolver());
        let keys = s.replay_last_change(1);
        assert_eq!(keys.len(), 2);
        assert_eq!(keys[0].code, KeyCode::Char('r'));
        assert_eq!(keys[1].code, KeyCode::Char('z'));
    }

    #[test]
    fn dot_repeat_aborts_on_non_change() {
        let mut s = VimState::new();
        s.process_key(key('d'), &resolver());
        s.process_key(
            KeyEvent::new(KeyCode::Escape, KeyModifiers::NONE, KeyEventKind::Press),
            &resolver(),
        );
        assert!(s.last_change_keys.is_empty());
        assert!(!s.recording_change);
    }

    #[test]
    fn non_press_key_is_ignored() {
        let mut s = VimState::new();
        let release = KeyEvent::new(
            KeyCode::Char('i'),
            KeyModifiers::NONE,
            KeyEventKind::Release,
        );
        assert_eq!(s.process_key(release, &resolver()), VimAction::None);
        assert!(s.mode.is_normal());
    }

    #[test]
    fn all_operator_pending_motions_complete() {
        let cases = [
            (
                Operator::Delete,
                VimAction::Delete {
                    range: fixed_range(),
                    register: None,
                },
            ),
            (
                Operator::Change,
                VimAction::Change {
                    range: fixed_range(),
                    register: None,
                },
            ),
            (
                Operator::Yank,
                VimAction::Yank {
                    range: fixed_range(),
                    register: None,
                },
            ),
        ];
        for (op, expected) in cases {
            let mut s = VimState::new();
            s.process_key(key(op.name().chars().next().unwrap()), &resolver());
            assert_eq!(s.mode, Mode::OperatorPending);
            assert_eq!(
                s.process_key(key('w'), &resolver()),
                expected,
                "operator {:?}",
                op
            );
        }
    }

    #[test]
    fn operator_pending_current_line_for_all() {
        for op in [
            Operator::Delete,
            Operator::Change,
            Operator::Yank,
            Operator::ShiftRight,
            Operator::ShiftLeft,
            Operator::Indent,
        ] {
            let mut s = VimState::new();
            let first = op.name().chars().next().unwrap();
            s.process_key(key(first), &resolver());
            let action = s.process_key(key(first), &resolver());
            let expected = match op {
                Operator::Delete => VimAction::Delete {
                    range: fixed_range(),
                    register: None,
                },
                Operator::Change => VimAction::Change {
                    range: fixed_range(),
                    register: None,
                },
                Operator::Yank => VimAction::Yank {
                    range: fixed_range(),
                    register: None,
                },
                Operator::ShiftRight => VimAction::Indent {
                    range: fixed_range(),
                },
                Operator::ShiftLeft => VimAction::Unindent {
                    range: fixed_range(),
                },
                Operator::Indent => VimAction::Indent {
                    range: fixed_range(),
                },
                _ => unreachable!(),
            };
            assert_eq!(action, expected, "operator {:?}", op);
        }
    }

    #[test]
    fn operator_pending_unknown_motion_cancels() {
        let mut s = VimState::new();
        s.process_key(key('d'), &resolver());
        assert_eq!(s.mode, Mode::OperatorPending);
        assert_eq!(s.process_key(key('q'), &resolver()), VimAction::None);
        assert!(s.mode.is_normal());
        assert!(s.operator_pending.is_none());
    }

    #[test]
    fn operator_pending_with_count_and_register() {
        let mut s = VimState::new();
        s.process_key(key('"'), &resolver());
        s.process_key(key('b'), &resolver());
        s.process_key(key('2'), &resolver());
        s.process_key(key('d'), &resolver());
        s.process_key(key('3'), &resolver());
        assert_eq!(
            s.process_key(key('w'), &resolver()),
            VimAction::Delete {
                range: fixed_range(),
                register: Some('b'),
            }
        );
    }

    #[test]
    fn operator_pending_find_motion() {
        let mut s = VimState::new();
        s.process_key(key('d'), &resolver());
        s.process_key(key('f'), &resolver());
        assert_eq!(
            s.process_key(key('x'), &resolver()),
            VimAction::Delete {
                range: fixed_range(),
                register: None,
            }
        );
    }

    #[test]
    fn operator_pending_text_object_unknown_cancels() {
        let mut s = VimState::new();
        s.process_key(key('d'), &resolver());
        s.process_key(key('i'), &resolver());
        assert_eq!(s.process_key(key('z'), &resolver()), VimAction::None);
        assert!(s.mode.is_normal());
    }

    #[test]
    fn g_prefix_motions_and_actions() {
        let cases = [
            (
                "gg",
                VimAction::ExecuteMotion {
                    motion: "gg".to_string(),
                    count: 1,
                },
            ),
            (
                "ge",
                VimAction::ExecuteMotion {
                    motion: "ge".to_string(),
                    count: 1,
                },
            ),
            (
                "gE",
                VimAction::ExecuteMotion {
                    motion: "gE".to_string(),
                    count: 1,
                },
            ),
            (
                "g_",
                VimAction::ExecuteMotion {
                    motion: "g_".to_string(),
                    count: 1,
                },
            ),
            (
                "g0",
                VimAction::ExecuteMotion {
                    motion: "g0".to_string(),
                    count: 1,
                },
            ),
            (
                "g^",
                VimAction::ExecuteMotion {
                    motion: "g^".to_string(),
                    count: 1,
                },
            ),
            (
                "g$",
                VimAction::ExecuteMotion {
                    motion: "g$".to_string(),
                    count: 1,
                },
            ),
            (
                "gm",
                VimAction::ExecuteMotion {
                    motion: "gm".to_string(),
                    count: 1,
                },
            ),
        ];
        for (keys, expected) in cases {
            let mut s = VimState::new();
            for k in keys.chars() {
                s.process_key(key(k), &resolver());
            }
            // The last key produces the action; collect it directly.
            let mut action = VimAction::None;
            for k in keys.chars() {
                action = s.process_key(key(k), &resolver());
            }
            assert_eq!(action, expected, "keys: {}", keys);
        }
    }

    #[test]
    fn g_prefix_special_actions() {
        let mut s = VimState::new();
        s.process_key(key('g'), &resolver());
        assert_eq!(
            s.process_key(key('f'), &resolver()),
            VimAction::SwitchToAlternateFile
        );

        let mut s = VimState::new();
        s.process_key(key('g'), &resolver());
        assert_eq!(s.process_key(key('J'), &resolver()), VimAction::JoinLines);
    }

    #[test]
    fn g_prefix_unknown_cancels() {
        let mut s = VimState::new();
        s.process_key(key('g'), &resolver());
        assert_eq!(s.process_key(key('z'), &resolver()), VimAction::None);
        assert!(s.mode.is_normal());
        assert!(s.key_buffer.is_empty());
    }

    #[test]
    fn z_prefix_scroll_commands() {
        let cases = [
            ("zt", VimAction::ScrollTop),
            ("zz", VimAction::ScrollMiddle),
            ("z.", VimAction::ScrollMiddle),
            ("zb", VimAction::ScrollBottom),
            ("z-", VimAction::ScrollBottom),
        ];
        for (keys, expected) in cases {
            let mut s = VimState::new();
            s.process_key(key('z'), &resolver());
            assert_eq!(
                s.process_key(key(keys.chars().last().unwrap()), &resolver()),
                expected
            );
        }
    }

    #[test]
    fn z_prefix_unknown_cancels() {
        let mut s = VimState::new();
        s.process_key(key('z'), &resolver());
        assert_eq!(s.process_key(key('x'), &resolver()), VimAction::None);
        assert!(s.mode.is_normal());
    }

    #[test]
    fn register_prefix_invalid_key_cancels() {
        let mut s = VimState::new();
        s.process_key(key('"'), &resolver());
        assert_eq!(
            s.process_key(
                KeyEvent::new(KeyCode::Escape, KeyModifiers::NONE, KeyEventKind::Press),
                &resolver()
            ),
            VimAction::None
        );
        assert!(s.register.is_none());
        assert!(s.key_buffer.is_empty());
    }

    #[test]
    fn put_respects_register_prefix() {
        let mut s = VimState::new();
        s.process_key(key('"'), &resolver());
        s.process_key(key('a'), &resolver());
        assert_eq!(
            s.process_key(key('p'), &resolver()),
            VimAction::Put {
                register: Some('a'),
                after: true,
            }
        );
        assert_eq!(
            s.process_key(key('P'), &resolver()),
            VimAction::Put {
                register: None,
                after: false,
            }
        );
    }

    #[test]
    fn delete_char_respects_register_prefix() {
        let mut s = VimState::new();
        s.process_key(key('"'), &resolver());
        s.process_key(key('a'), &resolver());
        assert_eq!(
            s.process_key(key('x'), &resolver()),
            VimAction::DeleteChar {
                register: Some('a')
            }
        );
    }

    #[test]
    fn delete_char_before() {
        let mut s = VimState::new();
        assert_eq!(
            s.process_key(key('X'), &resolver()),
            VimAction::DeleteCharBefore
        );
    }

    #[test]
    fn toggle_case_and_number_commands() {
        let mut s = VimState::new();
        assert_eq!(s.process_key(key('~'), &resolver()), VimAction::ToggleCase);
        assert_eq!(
            s.process_key(ctrl('a'), &resolver()),
            VimAction::IncrementNumber
        );
        assert_eq!(
            s.process_key(ctrl('x'), &resolver()),
            VimAction::DecrementNumber
        );
    }

    #[test]
    fn visual_mode_toggles() {
        let mut s = VimState::new();
        assert_eq!(
            s.process_key(key('v'), &resolver()),
            VimAction::EnterMode(Mode::Visual(VisualMode::Char))
        );
        assert_eq!(
            s.process_key(key('v'), &resolver()),
            VimAction::EnterMode(Mode::Normal)
        );

        let mut s = VimState::new();
        s.process_key(key('v'), &resolver());
        assert_eq!(
            s.process_key(key('V'), &resolver()),
            VimAction::EnterMode(Mode::Visual(VisualMode::Line))
        );

        let mut s = VimState::new();
        assert_eq!(
            s.process_key(
                KeyEvent::new(
                    KeyCode::Char('v'),
                    KeyModifiers::CONTROL,
                    KeyEventKind::Press
                ),
                &resolver()
            ),
            VimAction::EnterMode(Mode::Visual(VisualMode::Block))
        );
    }

    #[test]
    fn visual_operators() {
        let mut s = VimState::new();
        s.enter_visual(VisualMode::Char, 0, 0);
        s.update_visual_cursor(0, 3);

        assert!(matches!(
            s.process_key(key('y'), &resolver()),
            VimAction::Yank { .. }
        ));

        s.enter_visual(VisualMode::Char, 0, 0);
        s.update_visual_cursor(0, 3);
        assert!(matches!(
            s.process_key(key('d'), &resolver()),
            VimAction::Delete { .. }
        ));

        s.enter_visual(VisualMode::Char, 0, 0);
        s.update_visual_cursor(0, 3);
        assert!(matches!(
            s.process_key(key('c'), &resolver()),
            VimAction::Change { .. }
        ));

        s.enter_visual(VisualMode::Char, 0, 0);
        s.update_visual_cursor(0, 3);
        assert!(matches!(
            s.process_key(key('>'), &resolver()),
            VimAction::Indent { .. }
        ));

        s.enter_visual(VisualMode::Char, 0, 0);
        s.update_visual_cursor(0, 3);
        assert!(matches!(
            s.process_key(key('<'), &resolver()),
            VimAction::Unindent { .. }
        ));
    }

    #[test]
    fn visual_escape_returns_to_normal() {
        let mut s = VimState::new();
        s.enter_visual(VisualMode::Char, 0, 0);
        assert_eq!(
            s.process_key(
                KeyEvent::new(KeyCode::Escape, KeyModifiers::NONE, KeyEventKind::Press),
                &resolver()
            ),
            VimAction::EnterMode(Mode::Normal)
        );
    }

    #[test]
    fn insert_ctrl_o_enters_insert_normal() {
        let mut s = VimState::new();
        s.set_mode(Mode::Insert);
        assert_eq!(
            s.process_key(ctrl('o'), &resolver()),
            VimAction::EnterMode(Mode::InsertNormal)
        );
    }

    #[test]
    fn insert_normal_executes_one_normal_command() {
        let mut s = VimState::new();
        s.set_mode(Mode::InsertNormal);
        assert_eq!(
            s.process_key(key('h'), &resolver()),
            VimAction::ExecuteMotion {
                motion: "h".to_string(),
                count: 1,
            }
        );
        assert!(s.mode.is_inserting());
    }

    #[test]
    fn insert_char_with_modifier_is_ignored() {
        let mut s = VimState::new();
        s.set_mode(Mode::Insert);
        assert_eq!(
            s.process_key(
                KeyEvent::new(KeyCode::Char('x'), KeyModifiers::SHIFT, KeyEventKind::Press),
                &resolver()
            ),
            VimAction::None
        );
    }

    #[test]
    fn mark_backtick_exact() {
        let mut s = VimState::new();
        s.process_key(key('`'), &resolver());
        assert_eq!(
            s.process_key(key('a'), &resolver()),
            VimAction::JumpToMark {
                name: 'a',
                exact: true
            }
        );
    }

    #[test]
    fn macro_play() {
        let mut s = VimState::new();
        s.process_key(key('@'), &resolver());
        assert_eq!(
            s.process_key(key('a'), &resolver()),
            VimAction::PlayMacro('a')
        );
    }

    #[test]
    fn find_motion_with_count() {
        let mut s = VimState::new();
        s.process_key(key('5'), &resolver());
        s.process_key(key('f'), &resolver());
        assert_eq!(
            s.process_key(key('x'), &resolver()),
            VimAction::ExecuteMotion {
                motion: "f:x".to_string(),
                count: 5,
            }
        );
    }

    #[test]
    fn unknown_prefix_key_is_dropped_and_reprocessed() {
        let mut s = VimState::new();
        // Push an unknown prefix manually, then send a normal motion.
        s.key_buffer.push_back("~".to_string());
        assert_eq!(
            s.process_key(key('h'), &resolver()),
            VimAction::ExecuteMotion {
                motion: "h".to_string(),
                count: 1,
            }
        );
    }

    #[test]
    fn unhandled_mode_clears_pending_state() {
        let mut s = VimState::new();
        s.set_mode(Mode::CommandLine);
        s.count = Some(5);
        s.key_buffer.push_back("g".to_string());
        assert_eq!(s.process_key(key('h'), &resolver()), VimAction::None);
        // The dispatcher clears pending state but does not switch arbitrary modes.
        assert_eq!(s.mode, Mode::CommandLine);
        assert!(s.count.is_none());
        assert!(s.key_buffer.is_empty());
    }

    #[test]
    fn terminal_mode_passes_keys_through() {
        let mut s = VimState::new();
        s.set_mode(Mode::Terminal);
        s.count = Some(5);
        s.key_buffer.push_back("g".to_string());
        assert_eq!(s.process_key(key('h'), &resolver()), VimAction::None);
        // Terminal mode consumes keys without resetting Vim state; the terminal
        // handler receives them instead.
        assert_eq!(s.mode, Mode::Terminal);
        assert_eq!(s.count, Some(5));
        assert_eq!(s.key_buffer.len(), 1);
        assert_eq!(s.key_buffer.front().map(String::as_str), Some("g"));
    }

    #[test]
    fn command_line_mode_sets_initial() {
        let mut s = VimState::new();
        assert_eq!(
            s.process_key(key(':'), &resolver()),
            VimAction::ShowCommandLine
        );
        assert_eq!(s.command_line_buffer, "");
    }

    quickcheck::quickcheck! {
        fn digit_sequence_then_motion_produces_count(digits: Vec<u8>) -> bool {
            let mut s = VimState::new();
            let mut expected: usize = 0;
            let mut started = false;
            for d in digits {
                let digit = (d % 10) as u32;
                if digit == 0 && !started {
                    continue;
                }
                started = true;
                s.process_key(key(std::char::from_digit(digit, 10).unwrap()), &resolver());
                expected = expected.saturating_mul(10).saturating_add(digit as usize);
            }
            let count = if expected == 0 { 1 } else { expected };
            s.process_key(key('h'), &resolver())
                == VimAction::ExecuteMotion { motion: "h".to_string(), count }
        }
    }
}
