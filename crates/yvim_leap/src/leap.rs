//! Leap motion engine.

use yvim_vim_motions::MotionContext;

use crate::search::find_bigram;
use crate::state::{LeapDirection, LeapResult, LeapState};

/// Leap motion engine.
#[derive(Clone, Debug, Default)]
pub struct Leap {
    state: LeapState,
    direction: LeapDirection,
}

impl Leap {
    /// Start a new leap sequence in the given direction.
    pub fn start(direction: LeapDirection) -> Self {
        Self {
            state: LeapState::AwaitingFirst,
            direction,
        }
    }

    /// Current state of the leap engine.
    pub fn state(&self) -> &LeapState {
        &self.state
    }

    /// Whether the engine is currently idle.
    pub fn is_idle(&self) -> bool {
        matches!(self.state, LeapState::Idle)
    }

    /// Reset to idle.
    pub fn reset(&mut self) {
        self.state = LeapState::Idle;
    }

    /// Feed a character into the leap engine.
    ///
    /// `ctx` describes the buffer and cursor position where the search starts.
    pub fn feed(&mut self, ch: char, ctx: &MotionContext<'_>) -> LeapResult {
        match &self.state {
            LeapState::Idle => LeapResult::Pending(LeapState::Idle),
            LeapState::AwaitingFirst => {
                self.state = LeapState::AwaitingSecond { first: ch };
                LeapResult::Pending(self.state.clone())
            }
            LeapState::AwaitingSecond { first } => {
                let target = format!("{}{}", first, ch);
                let range = find_bigram(ctx, &target, self.direction);
                self.state = LeapState::Idle;
                LeapResult::Complete(range)
            }
        }
    }

    /// Cancel the current leap sequence.
    pub fn cancel(&mut self) -> LeapResult {
        self.state = LeapState::Idle;
        LeapResult::Cancelled
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use yvim_vim_motions::MotionContext;

    struct Ctx {
        owned: Vec<String>,
    }

    impl Ctx {
        fn new(lines: &[&str]) -> Self {
            Self {
                owned: lines.iter().map(|s| s.to_string()).collect(),
            }
        }

        fn motion(&self, line: usize, col: usize) -> MotionContext<'_> {
            MotionContext {
                lines: &self.owned,
                current_line: line,
                current_col: col,
                count: 1,
                line_count: self.owned.len(),
                screen_height: None,
                top_line: None,
            }
        }
    }

    #[test]
    fn test_leap_state_machine() {
        let ctx = Ctx::new(&["hello world"]);
        let c = ctx.motion(0, 0);
        let mut leap = Leap::start(LeapDirection::Forward);
        assert!(matches!(
            leap.feed('o', &c),
            LeapResult::Pending(LeapState::AwaitingSecond { first: 'o' })
        ));
        let result = leap.feed('r', &c);
        assert!(matches!(result, LeapResult::Complete(_)));
        if let LeapResult::Complete(range) = result {
            assert_eq!(range.end_col, 7); // "or" in "world"
        }
    }

    #[test]
    fn test_leap_cancel() {
        let mut leap = Leap::start(LeapDirection::Forward);
        assert!(!leap.is_idle());
        assert!(matches!(leap.cancel(), LeapResult::Cancelled));
        assert!(leap.is_idle());
    }

    #[test]
    fn test_leap_idle_feed() {
        let ctx = Ctx::new(&["hello"]);
        let c = ctx.motion(0, 0);
        let mut leap = Leap::default();
        assert!(leap.is_idle());
        let result = leap.feed('x', &c);
        assert!(matches!(result, LeapResult::Pending(LeapState::Idle)));
    }

    #[test]
    fn test_leap_reset() {
        let mut leap = Leap::start(LeapDirection::Forward);
        assert!(!leap.is_idle());
        leap.reset();
        assert!(leap.is_idle());
        assert!(matches!(leap.state(), LeapState::Idle));
    }

    #[test]
    fn test_leap_direction_default() {
        assert_eq!(LeapDirection::default(), LeapDirection::Forward);
    }

    #[test]
    fn test_leap_result_equality() {
        let r1 = LeapResult::Cancelled;
        let r2 = LeapResult::Cancelled;
        assert_eq!(r1, r2);
    }

    #[test]
    fn test_leap_clone() {
        let leap = Leap::start(LeapDirection::Forward);
        let cloned = leap.clone();
        assert_eq!(leap.state, cloned.state);
        assert_eq!(leap.direction, cloned.direction);
    }

    #[test]
    fn test_leap_backward_state_machine() {
        let ctx = Ctx::new(&["hello world", "foo bar"]);
        let c = ctx.motion(1, 7); // end of second line
        let mut leap = Leap::start(LeapDirection::Backward);
        assert!(matches!(
            leap.feed('o', &c),
            LeapResult::Pending(LeapState::AwaitingSecond { first: 'o' })
        ));
        let result = leap.feed('o', &c);
        assert!(matches!(result, LeapResult::Complete(_)));
        if let LeapResult::Complete(range) = result {
            assert_eq!(range.end_line, 1);
            assert_eq!(range.end_col, 1); // "oo" in "foo"
        }
    }

    #[test]
    fn test_leap_complete_resets_to_idle() {
        let ctx = Ctx::new(&["hello world"]);
        let c = ctx.motion(0, 0);
        let mut leap = Leap::start(LeapDirection::Forward);
        leap.feed('o', &c);
        let _ = leap.feed('r', &c);
        assert!(leap.is_idle());
        // Feeding again while idle should stay idle.
        assert!(matches!(
            leap.feed('x', &c),
            LeapResult::Pending(LeapState::Idle)
        ));
    }

    #[test]
    fn test_leap_cancel_in_awaiting_second() {
        let ctx = Ctx::new(&["hello"]);
        let c = ctx.motion(0, 0);
        let mut leap = Leap::start(LeapDirection::Forward);
        leap.feed('h', &c);
        assert!(!leap.is_idle());
        assert!(matches!(leap.cancel(), LeapResult::Cancelled));
        assert!(leap.is_idle());
    }

    #[test]
    fn test_leap_full_state_transition_table() {
        let ctx = Ctx::new(&["hello"]);
        let c = ctx.motion(0, 0);

        // Idle + feed -> Idle
        let mut leap = Leap::default();
        assert!(matches!(
            leap.feed('a', &c),
            LeapResult::Pending(LeapState::Idle)
        ));
        assert!(leap.is_idle());

        // AwaitingFirst + feed -> AwaitingSecond
        let mut leap = Leap::start(LeapDirection::Forward);
        assert!(matches!(
            leap.feed('a', &c),
            LeapResult::Pending(LeapState::AwaitingSecond { first: 'a' })
        ));

        // AwaitingSecond + feed -> Complete
        assert!(matches!(leap.feed('b', &c), LeapResult::Complete(_)));
        assert!(leap.is_idle());
    }

    #[test]
    fn test_leap_default_is_idle() {
        let leap = Leap::default();
        assert!(leap.is_idle());
        assert_eq!(*leap.state(), LeapState::Idle);
    }

    #[test]
    fn test_leap_multibyte() {
        let ctx = Ctx::new(&["日本語"]);
        let c = ctx.motion(0, 0);
        let mut leap = Leap::start(LeapDirection::Forward);
        leap.feed('日', &c);
        let result = leap.feed('本', &c);
        assert!(matches!(result, LeapResult::Complete(_)));
        if let LeapResult::Complete(range) = result {
            assert_eq!(range.end_col, 0);
        }
    }

    #[test]
    fn test_leap_no_match_returns_current_position() {
        let ctx = Ctx::new(&["hello"]);
        let c = ctx.motion(0, 2);
        let mut leap = Leap::start(LeapDirection::Forward);
        leap.feed('z', &c);
        let result = leap.feed('z', &c);
        assert!(matches!(result, LeapResult::Complete(_)));
        if let LeapResult::Complete(range) = result {
            assert_eq!(range.end_line, 0);
            assert_eq!(range.end_col, 2);
        }
        assert!(leap.is_idle());
    }

    #[test]
    fn test_leap_start_returns_fresh_sequence() {
        let ctx = Ctx::new(&["hello"]);
        let c = ctx.motion(0, 0);
        let mut leap = Leap::start(LeapDirection::Forward);
        leap.feed('a', &c);
        leap.feed('b', &c);
        assert!(leap.is_idle());

        // Starting a new sequence should return a fresh engine in AwaitingFirst.
        let mut leap = Leap::start(LeapDirection::Backward);
        assert!(!leap.is_idle());
        assert_eq!(*leap.state(), LeapState::AwaitingFirst);
        let result = leap.feed('l', &c);
        assert!(matches!(
            result,
            LeapResult::Pending(LeapState::AwaitingSecond { first: 'l' })
        ));
    }

    #[test]
    fn test_leap_cancel_when_idle() {
        let mut leap = Leap::default();
        assert!(leap.is_idle());
        assert!(matches!(leap.cancel(), LeapResult::Cancelled));
        assert!(leap.is_idle());
    }

    #[test]
    fn test_leap_reset_in_awaiting_second() {
        let ctx = Ctx::new(&["hello"]);
        let c = ctx.motion(0, 0);
        let mut leap = Leap::start(LeapDirection::Forward);
        leap.feed('a', &c);
        leap.reset();
        assert!(leap.is_idle());
        assert!(matches!(
            leap.feed('x', &c),
            LeapResult::Pending(LeapState::Idle)
        ));
    }

    #[test]
    fn test_leap_debug_and_clone() {
        let leap = Leap::start(LeapDirection::Forward);
        let cloned = leap.clone();
        let debug = format!("{:?}", cloned);
        assert!(debug.contains("Leap"));
        assert_eq!(leap.state, cloned.state);
        assert_eq!(leap.direction, cloned.direction);
    }

    // --- Property tests ---

    #[test]
    fn prop_leap_state_machine_is_deterministic() {
        fn prop(first: char, second: char, direction: LeapDirection) -> bool {
            let owned = vec!["hello world".to_string()];
            let ctx = MotionContext {
                lines: &owned,
                current_line: 0,
                current_col: 0,
                count: 1,
                line_count: 1,
                screen_height: None,
                top_line: None,
            };
            let mut leap = Leap::start(direction);
            let r1 = leap.feed(first, &ctx);
            let first_stored = matches!(
                r1,
                LeapResult::Pending(LeapState::AwaitingSecond { first: stored })
                if stored == first
            );
            let r2 = leap.feed(second, &ctx);
            let completed = matches!(r2, LeapResult::Complete(_));
            let is_idle = leap.is_idle();
            first_stored && completed && is_idle
        }
        quickcheck::quickcheck(prop as fn(char, char, LeapDirection) -> bool);
    }

    #[test]
    fn prop_leap_idle_feed_stays_idle() {
        fn prop(ch: char) -> bool {
            let owned = vec!["hello".to_string()];
            let ctx = MotionContext {
                lines: &owned,
                current_line: 0,
                current_col: 0,
                count: 1,
                line_count: 1,
                screen_height: None,
                top_line: None,
            };
            let mut leap = Leap::default();
            let result = leap.feed(ch, &ctx);
            leap.is_idle() && matches!(result, LeapResult::Pending(LeapState::Idle))
        }
        quickcheck::quickcheck(prop as fn(char) -> bool);
    }

    #[test]
    fn prop_leap_cancel_always_idle() {
        fn prop(ch: char, direction: LeapDirection) -> bool {
            let owned = vec!["hello".to_string()];
            let ctx = MotionContext {
                lines: &owned,
                current_line: 0,
                current_col: 0,
                count: 1,
                line_count: 1,
                screen_height: None,
                top_line: None,
            };
            let mut leap = Leap::start(direction);
            leap.feed(ch, &ctx); // may be first char or ignored
            let result = leap.cancel();
            leap.is_idle() && matches!(result, LeapResult::Cancelled)
        }
        quickcheck::quickcheck(prop as fn(char, LeapDirection) -> bool);
    }
}
