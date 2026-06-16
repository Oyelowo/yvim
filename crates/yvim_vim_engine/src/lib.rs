//! yvim_vim_engine — Core Vim modal state machine.
//!
//! Handles mode transitions, operator pending state, counts, registers,
//! and coordinates motions, operators, and text objects.

pub mod action;
pub mod input;
pub mod mode;
pub mod operator;
pub mod selection;
pub mod state;

pub use action::*;
pub use input::*;
pub use mode::*;
pub use operator::*;
pub use selection::*;
pub use state::*;

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_mode_transitions() {
        let mut s = VimState::new();
        assert!(s.mode.is_normal());
        s.enter_insert();
        assert!(s.mode.is_inserting());
        s.set_mode(Mode::Normal);
        assert!(s.mode.is_normal());
    }

    #[test]
    fn test_visual_selection() {
        let mut s = VimState::new();
        s.enter_visual(VisualMode::Char, 10, 5);
        s.update_visual_cursor(12, 20);
        let sel = s.visual_selection.as_ref().unwrap();
        let (sl, el, sc, ec) = sel.normalized();
        assert_eq!(sl, 10);
        assert_eq!(el, 12);
        assert_eq!(sc, 5);
        assert_eq!(ec, 20);
    }

    #[test]
    fn test_count() {
        let mut s = VimState::new();
        s.push_count(3);
        s.push_count(0);
        assert_eq!(s.take_count(), 30);
        assert_eq!(s.take_count(), 1);
    }

    #[test]
    fn test_operator_pending() {
        let mut s = VimState::new();
        s.start_operator(Operator::Delete, Some(2), Some('a'));
        assert!(s.mode == Mode::OperatorPending);
        assert_eq!(s.effective_count(), 2);
        s.clear_operator();
        assert!(s.mode.is_normal());
    }

    #[test]
    fn test_showcmd() {
        let mut s = VimState::new();
        s.push_count(1);
        s.push_count(0);
        s.push_key("g".to_string());
        s.push_key("g".to_string());
        assert_eq!(s.showcmd, "10gg");
    }

    #[test]
    fn test_count_no_overflow() {
        let mut s = VimState::new();
        for _ in 0..100 {
            s.push_count(9);
        }
        assert_eq!(s.take_count(), usize::MAX);
    }

    #[test]
    fn test_reset_clears_operator() {
        let mut s = VimState::new();
        s.start_operator(Operator::Delete, Some(2), Some('a'));
        s.reset();
        assert!(s.operator_pending.is_none());
        assert!(s.count.is_none());
        assert!(s.register.is_none());
        assert!(s.key_buffer.is_empty());
    }

    #[test]
    fn test_enter_visual_clears_previous_selection() {
        let mut s = VimState::new();
        s.enter_visual(VisualMode::Char, 0, 0);
        s.update_visual_cursor(2, 5);
        s.enter_visual(VisualMode::Line, 10, 0);
        let sel = s.visual_selection.unwrap();
        assert_eq!(sel.anchor_line, 10);
        assert_eq!(sel.cursor_line, 10);
    }
}
