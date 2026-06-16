use super::*;
use quickcheck::{TestResult, quickcheck};

fn history_with(lines: &[usize]) -> JumpHistory {
    let mut hist = JumpHistory::new(100);
    for line in lines {
        hist.push(Jump {
            buffer_id: 1,
            line: *line,
            col: 0,
        });
    }
    hist
}

#[test]
fn test_new_starts_at_zero() {
    let nav = JumpNavigator::new();
    assert_eq!(nav.current_index(), 0);
}

#[test]
fn test_default_is_new() {
    let nav = JumpNavigator::default();
    assert_eq!(nav.current_index(), 0);
}

#[test]
fn test_set_current() {
    let mut nav = JumpNavigator::new();
    nav.set_current(3);
    assert_eq!(nav.current_index(), 3);
}

#[test]
fn test_current_none_at_zero() {
    let hist = history_with(&[10, 20, 30]);
    let nav = JumpNavigator::new();
    assert!(nav.current(&hist).is_none());
}

#[test]
fn test_current_some_after_set() {
    let hist = history_with(&[10, 20, 30]);
    let mut nav = JumpNavigator::new();
    nav.set_current(2); // at second jump (history index 1)
    assert_eq!(nav.current(&hist).unwrap().line, 20);
}

#[test]
fn test_backward_from_zero_returns_none() {
    let hist = history_with(&[10, 20]);
    let mut nav = JumpNavigator::new();
    assert!(nav.backward(&hist, 1).is_none());
    assert_eq!(nav.current_index(), 0);
}

#[test]
fn test_backward_zero_count_acts_like_one() {
    // The public API treats a count of 0 as 1 (Vim default count).
    let hist = history_with(&[10, 20]);
    let mut nav = JumpNavigator::new();
    nav.set_current(2); // at second jump
    assert_eq!(nav.backward(&hist, 0).unwrap().line, 10);
    assert_eq!(nav.current_index(), 1);
}

#[test]
fn test_backward_clamps_to_zero() {
    let hist = history_with(&[10, 20, 30]);
    let mut nav = JumpNavigator::new();
    nav.set_current(2); // at second jump
    assert!(nav.backward(&hist, 5).is_none());
    assert_eq!(nav.current_index(), 0);
}

#[test]
fn test_backward_returns_expected_jump() {
    let hist = history_with(&[10, 20, 30]);
    let mut nav = JumpNavigator::new();
    nav.set_current(3); // at third jump
    assert_eq!(nav.backward(&hist, 1).unwrap().line, 20);
    assert_eq!(nav.current_index(), 2);
    assert_eq!(nav.backward(&hist, 1).unwrap().line, 10);
    assert_eq!(nav.current_index(), 1);
}

#[test]
fn test_forward_from_zero() {
    let hist = history_with(&[10, 20, 30]);
    let mut nav = JumpNavigator::new();
    assert_eq!(nav.forward(&hist, 1).unwrap().line, 10);
    assert_eq!(nav.current_index(), 1);
}

#[test]
fn test_forward_zero_count_acts_like_one() {
    let hist = history_with(&[10, 20]);
    let mut nav = JumpNavigator::new();
    assert_eq!(nav.forward(&hist, 0).unwrap().line, 10);
    assert_eq!(nav.current_index(), 1);
}

#[test]
fn test_forward_clamps_to_end() {
    let hist = history_with(&[10, 20, 30]);
    let mut nav = JumpNavigator::new();
    nav.set_current(1); // at first jump
    assert_eq!(nav.forward(&hist, 100).unwrap().line, 30);
    assert_eq!(nav.current_index(), 3);
}

#[test]
fn test_forward_at_end_returns_none() {
    let hist = history_with(&[10, 20]);
    let mut nav = JumpNavigator::new();
    nav.set_current(2); // at second (last) jump
    assert!(nav.forward(&hist, 1).is_none());
    assert_eq!(nav.current_index(), 2);
}

#[test]
fn test_peek_backward() {
    let hist = history_with(&[10, 20, 30]);
    let mut nav = JumpNavigator::new();
    nav.set_current(1); // at first jump
    assert!(nav.peek_backward(&hist).is_none());

    nav.set_current(2); // at second jump
    assert_eq!(nav.peek_backward(&hist).unwrap().line, 10);

    nav.set_current(3); // at third jump
    assert_eq!(nav.peek_backward(&hist).unwrap().line, 20);
}

#[test]
fn test_peek_forward() {
    let hist = history_with(&[10, 20, 30]);
    let mut nav = JumpNavigator::new();
    nav.set_current(0); // before first
    assert_eq!(nav.peek_forward(&hist).unwrap().line, 10);

    nav.set_current(2); // at second jump
    assert_eq!(nav.peek_forward(&hist).unwrap().line, 30);

    nav.set_current(3); // at third (last) jump
    assert!(nav.peek_forward(&hist).is_none());
}

#[test]
fn test_adjust_after_remove_no_change() {
    let mut nav = JumpNavigator::new();
    nav.set_current(3);
    nav.adjust_after_remove(&[true, true, true], 3);
    assert_eq!(nav.current_index(), 3);
}

#[test]
fn test_adjust_after_remove_current_removed() {
    // History [A, B, C]; current at C (3); remove A.
    // Kept flags [false, true, true]; new current should be 2.
    let mut nav = JumpNavigator::new();
    nav.set_current(3);
    nav.adjust_after_remove(&[false, true, true], 3);
    assert_eq!(nav.current_index(), 2);
}

#[test]
fn test_adjust_after_remove_current_in_middle_removed() {
    // History [A, B, C, D]; current at C (3); remove B and C.
    // Kept [true, false, false, true]; new current counts A = 1.
    let mut nav = JumpNavigator::new();
    nav.set_current(3);
    nav.adjust_after_remove(&[true, false, false, true], 4);
    assert_eq!(nav.current_index(), 1);
}

#[test]
fn test_adjust_after_remove_all_gone() {
    let mut nav = JumpNavigator::new();
    nav.set_current(2);
    nav.adjust_after_remove(&[false, false], 2);
    assert_eq!(nav.current_index(), 0);
}

#[test]
fn test_adjust_after_remove_when_current_before_first() {
    let mut nav = JumpNavigator::new();
    nav.set_current(0);
    nav.adjust_after_remove(&[true, true], 2);
    assert_eq!(nav.current_index(), 0);
}

#[test]
fn test_adjust_after_capacity_drain() {
    let mut nav = JumpNavigator::new();
    nav.set_current(5);
    nav.adjust_after_capacity_drain(2);
    assert_eq!(nav.current_index(), 3);

    nav.adjust_after_capacity_drain(10);
    assert_eq!(nav.current_index(), 0);
}

#[test]
fn test_backward_then_forward_roundtrip() {
    let hist = history_with(&[10, 20, 30]);
    let mut nav = JumpNavigator::new();
    nav.set_current(2); // at second jump (line 20)
    assert_eq!(nav.backward(&hist, 1).unwrap().line, 10);
    assert_eq!(nav.forward(&hist, 1).unwrap().line, 20);
    assert_eq!(nav.current_index(), 2);
}

fn build_history(jumps: &[Jump]) -> JumpHistory {
    let mut hist = JumpHistory::new(jumps.len().max(1));
    for &jump in jumps {
        hist.push(jump);
    }
    hist
}

quickcheck! {
    fn prop_navigation_keeps_index_in_bounds(jumps: Vec<Jump>, count: u8) -> TestResult {
        if jumps.is_empty() {
            return TestResult::discard();
        }
        let hist = build_history(&jumps);
        let mut nav = JumpNavigator::new();
        nav.set_current(hist.len());
        let count = count as usize;

        let _ = nav.backward(&hist, count);
        let after_backward = nav.current_index() <= hist.len();

        let _ = nav.forward(&hist, count);
        let after_forward = nav.current_index() <= hist.len();

        TestResult::from_bool(after_backward && after_forward)
    }
}

quickcheck! {
    fn prop_returned_jump_matches_current(jumps: Vec<Jump>, start: u8, count: u8) -> TestResult {
        if jumps.is_empty() {
            return TestResult::discard();
        }
        let hist = build_history(&jumps);
        let len = hist.len();
        let mut nav = JumpNavigator::new();
        nav.set_current((start as usize).min(len));
        let count = count as usize;

        let returned = nav.backward(&hist, count);
        let expected = nav.current(&hist);
        TestResult::from_bool(returned == expected)
    }
}
