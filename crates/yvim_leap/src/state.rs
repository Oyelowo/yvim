//! Leap state machine types.

/// State of an in-progress leap motion.
#[derive(Clone, Debug, PartialEq, Eq, Default)]
pub enum LeapState {
    /// Waiting for user input.
    #[default]
    Idle,
    /// Trigger pressed; waiting for the first target character.
    AwaitingFirst,
    /// First target character received; waiting for the second.
    AwaitingSecond {
        /// The first character of the bigram.
        first: char,
    },
}

/// Direction for a leap motion.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum LeapDirection {
    /// Search forward from the cursor.
    #[default]
    Forward,
    /// Search backward from the cursor.
    Backward,
}

/// Result of feeding a key to the leap state machine.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum LeapResult {
    /// State machine consumed the key and is waiting for more input.
    Pending(LeapState),
    /// Cancel the current leap sequence and return to idle.
    Cancelled,
    /// A complete 2-character sequence was entered; this is the target motion.
    Complete(MotionRange),
}

use yvim_vim_motions::MotionRange;

#[cfg(test)]
impl quickcheck::Arbitrary for LeapDirection {
    fn arbitrary(g: &mut quickcheck::Gen) -> Self {
        if bool::arbitrary(g) {
            LeapDirection::Forward
        } else {
            LeapDirection::Backward
        }
    }

    fn shrink(&self) -> Box<dyn Iterator<Item = Self>> {
        match self {
            LeapDirection::Forward => Box::new(std::iter::empty()),
            LeapDirection::Backward => Box::new(std::iter::once(LeapDirection::Forward)),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn leap_state_defaults_to_idle() {
        assert_eq!(LeapState::default(), LeapState::Idle);
    }

    #[test]
    fn leap_state_awaiting_second_stores_first_char() {
        let state = LeapState::AwaitingSecond { first: 'x' };
        assert_eq!(state, LeapState::AwaitingSecond { first: 'x' });
        assert_ne!(state, LeapState::AwaitingSecond { first: 'y' });
    }

    #[test]
    fn leap_state_clone_and_debug() {
        let state = LeapState::AwaitingSecond { first: 'ã' };
        let cloned = state.clone();
        assert_eq!(state, cloned);
        let debug = format!("{:?}", cloned);
        assert!(debug.contains("AwaitingSecond"));
        assert!(debug.contains('ã'));
    }

    #[test]
    fn leap_direction_default_is_forward() {
        assert_eq!(LeapDirection::default(), LeapDirection::Forward);
        assert_ne!(LeapDirection::Forward, LeapDirection::Backward);
    }

    #[test]
    fn leap_direction_clone_copy_and_debug() {
        let d = LeapDirection::Backward;
        let copied = d;
        assert_eq!(d, copied);
        let cloned = d.clone();
        assert_eq!(d, cloned);
        assert!(format!("{:?}", d).contains("Backward"));
    }

    #[test]
    fn leap_result_variants_are_distinguishable() {
        let pending = LeapResult::Pending(LeapState::AwaitingFirst);
        let cancelled = LeapResult::Cancelled;
        let range = MotionRange {
            start_line: 0,
            start_col: 0,
            end_line: 1,
            end_col: 2,
            inclusive: true,
            linewise: false,
        };
        let complete = LeapResult::Complete(range);

        assert_ne!(pending, cancelled);
        assert_ne!(cancelled, complete);
        assert_ne!(complete, pending);
        assert_eq!(pending.clone(), pending);
    }

    #[test]
    fn leap_result_clone_and_debug() {
        let result = LeapResult::Cancelled;
        assert_eq!(result.clone(), result);
        assert!(format!("{:?}", result).contains("Cancelled"));
    }

    #[test]
    fn leap_result_complete_round_trip_via_clone() {
        let range = MotionRange {
            start_line: 2,
            start_col: 3,
            end_line: 4,
            end_col: 5,
            inclusive: false,
            linewise: true,
        };
        let result = LeapResult::Complete(range);
        assert_eq!(result.clone(), result);
    }

    #[test]
    fn quickcheck_leap_direction_is_binary() {
        fn prop(direction: LeapDirection) -> bool {
            matches!(direction, LeapDirection::Forward | LeapDirection::Backward)
        }
        quickcheck::quickcheck(prop as fn(LeapDirection) -> bool);
    }
}
