use super::*;
use quickcheck::{Arbitrary, Gen, quickcheck};

#[test]
fn test_push_and_navigate() {
    let mut jl = Jumplist::new();
    jl.push(Jump {
        buffer_id: 1,
        line: 10,
        col: 5,
    });
    jl.push(Jump {
        buffer_id: 1,
        line: 20,
        col: 3,
    });
    jl.push(Jump {
        buffer_id: 1,
        line: 30,
        col: 0,
    });

    assert_eq!(jl.current_index(), 3);
    assert_eq!(jl.backward(1).unwrap().line, 20);
    assert_eq!(jl.backward(1).unwrap().line, 10);
    assert_eq!(jl.forward(1).unwrap().line, 20);
}

#[test]
fn test_rewind_discards_forward() {
    let mut jl = Jumplist::new();
    jl.push(Jump {
        buffer_id: 1,
        line: 10,
        col: 0,
    });
    jl.push(Jump {
        buffer_id: 1,
        line: 20,
        col: 0,
    });
    jl.push(Jump {
        buffer_id: 1,
        line: 30,
        col: 0,
    });

    jl.backward(1); // at 20
    jl.backward(1); // at 10
    jl.push(Jump {
        buffer_id: 1,
        line: 15,
        col: 0,
    }); // discards 20, 30

    assert_eq!(jl.len(), 2);
    assert_eq!(jl.get(0).unwrap().line, 10);
    assert_eq!(jl.get(1).unwrap().line, 15);
}

#[test]
fn test_dedup() {
    let mut jl = Jumplist::new();
    jl.push(Jump {
        buffer_id: 1,
        line: 10,
        col: 0,
    });
    jl.push(Jump {
        buffer_id: 1,
        line: 10,
        col: 0,
    }); // deduped
    assert_eq!(jl.len(), 1);
}

#[test]
fn test_capacity() {
    let mut jl = Jumplist::with_capacity(3);
    jl.push(Jump {
        buffer_id: 1,
        line: 1,
        col: 0,
    });
    jl.push(Jump {
        buffer_id: 1,
        line: 2,
        col: 0,
    });
    jl.push(Jump {
        buffer_id: 1,
        line: 3,
        col: 0,
    });
    jl.push(Jump {
        buffer_id: 1,
        line: 4,
        col: 0,
    });
    assert_eq!(jl.len(), 3);
    assert_eq!(jl.get(0).unwrap().line, 2);
}

#[test]
fn test_remove_buffer() {
    let mut jl = Jumplist::new();
    jl.push(Jump {
        buffer_id: 1,
        line: 10,
        col: 0,
    });
    jl.push(Jump {
        buffer_id: 2,
        line: 20,
        col: 0,
    });
    jl.push(Jump {
        buffer_id: 1,
        line: 30,
        col: 0,
    });

    jl.remove_buffer(1);
    assert_eq!(jl.len(), 1);
    assert_eq!(jl.get(0).unwrap().buffer_id, 2);
}

#[test]
fn test_backward_count() {
    let mut jl = Jumplist::new();
    jl.push(Jump {
        buffer_id: 1,
        line: 10,
        col: 0,
    });
    jl.push(Jump {
        buffer_id: 1,
        line: 20,
        col: 0,
    });
    jl.push(Jump {
        buffer_id: 1,
        line: 30,
        col: 0,
    });

    // backward(2) from current=3 should go to current=1 (jump at line 10)
    assert_eq!(jl.backward(2).unwrap().line, 10);
    assert_eq!(jl.current_index(), 1);

    // forward(2) should go to current=3 (jump at line 30)
    assert_eq!(jl.forward(2).unwrap().line, 30);
    assert_eq!(jl.current_index(), 3);
}

#[test]
fn test_backward_forward_boundaries() {
    let mut jl = Jumplist::new();
    jl.push(Jump {
        buffer_id: 1,
        line: 10,
        col: 0,
    });
    jl.push(Jump {
        buffer_id: 1,
        line: 20,
        col: 0,
    });

    // At first jump, backward should return None and not underflow
    jl.backward(1); // current 2 -> 1
    assert_eq!(jl.current_index(), 1);
    assert!(jl.backward(1).is_none()); // can't go before first
    assert_eq!(jl.current_index(), 0);

    // From before first, forward should work
    assert_eq!(jl.forward(1).unwrap().line, 10);
    assert_eq!(jl.current_index(), 1);

    // At end, forward should return None
    jl.forward(1); // current 1 -> 2
    assert!(jl.forward(1).is_none());
    assert_eq!(jl.current_index(), 2);
}

#[test]
fn test_peek_backward_consistency() {
    let mut jl = Jumplist::new();
    jl.push(Jump {
        buffer_id: 1,
        line: 10,
        col: 0,
    });
    jl.push(Jump {
        buffer_id: 1,
        line: 20,
        col: 0,
    });
    jl.push(Jump {
        buffer_id: 1,
        line: 30,
        col: 0,
    });

    // current=3, peek_backward should show what backward(1) will return
    assert_eq!(jl.peek_backward().unwrap().line, 20);
    assert_eq!(jl.backward(1).unwrap().line, 20);

    // current=2, peek_backward should show next target
    assert_eq!(jl.peek_backward().unwrap().line, 10);
    assert_eq!(jl.backward(1).unwrap().line, 10);

    // current=1, peek_backward should be None
    assert!(jl.peek_backward().is_none());
}

#[test]
fn test_remove_buffer_current_tracking() {
    let mut jl = Jumplist::new();
    jl.push(Jump {
        buffer_id: 1,
        line: 10,
        col: 0,
    });
    jl.push(Jump {
        buffer_id: 2,
        line: 20,
        col: 0,
    });
    jl.push(Jump {
        buffer_id: 3,
        line: 30,
        col: 0,
    });
    jl.push(Jump {
        buffer_id: 2,
        line: 40,
        col: 0,
    });
    jl.push(Jump {
        buffer_id: 4,
        line: 50,
        col: 0,
    });

    // Remove buffer 2: jumps at indices 1 and 3 are removed
    // Remaining: [10, 30, 50]
    jl.remove_buffer(2);
    assert_eq!(jl.len(), 3);
    assert_eq!(jl.current_index(), 3);
    assert_eq!(jl.current().unwrap().line, 50);
}

#[test]
fn test_remap_buffer() {
    let mut jl = Jumplist::new();
    jl.push(Jump {
        buffer_id: 1,
        line: 10,
        col: 0,
    });
    jl.push(Jump {
        buffer_id: 2,
        line: 20,
        col: 0,
    });
    jl.remap_buffer(1, 99);
    assert_eq!(jl.get(0).unwrap().buffer_id, 99);
    assert_eq!(jl.get(1).unwrap().buffer_id, 2);
}

#[test]
fn test_shift_lines() {
    let mut jl = Jumplist::new();
    jl.push(Jump {
        buffer_id: 1,
        line: 10,
        col: 0,
    });
    jl.push(Jump {
        buffer_id: 1,
        line: 20,
        col: 0,
    });
    jl.push(Jump {
        buffer_id: 2,
        line: 15,
        col: 0,
    });
    jl.shift_lines(1, 15, 3);
    assert_eq!(jl.get(0).unwrap().line, 10); // before line 15, unchanged
    assert_eq!(jl.get(1).unwrap().line, 23); // shifted by 3
    assert_eq!(jl.get(2).unwrap().line, 15); // different buffer, unchanged
}

#[test]
fn test_clear() {
    let mut jl = Jumplist::new();
    jl.push(Jump {
        buffer_id: 1,
        line: 10,
        col: 0,
    });
    jl.clear();
    assert!(jl.is_empty());
    assert_eq!(jl.current_index(), 0);
}

#[test]
fn test_peek_forward_consistency() {
    let mut jl = Jumplist::new();
    jl.push(Jump {
        buffer_id: 1,
        line: 10,
        col: 0,
    });
    jl.push(Jump {
        buffer_id: 1,
        line: 20,
        col: 0,
    });

    // current=2, peek_forward should be None
    assert!(jl.peek_forward().is_none());

    jl.backward(1); // current=1
    assert_eq!(jl.peek_forward().unwrap().line, 20);
    assert_eq!(jl.forward(1).unwrap().line, 20);
}

#[test]
fn test_backward_at_second_jump() {
    // Regression: backward(1) from current=2 must return the first jump.
    let mut jl = Jumplist::new();
    jl.push(Jump {
        buffer_id: 1,
        line: 10,
        col: 0,
    });
    jl.push(Jump {
        buffer_id: 1,
        line: 20,
        col: 0,
    });
    assert_eq!(jl.backward(1).unwrap().line, 10);
    assert_eq!(jl.current_index(), 1);
}

#[test]
fn test_empty_jumplist_navigate() {
    let mut jl = Jumplist::new();
    assert!(jl.backward(1).is_none());
    assert!(jl.forward(1).is_none());
    assert!(jl.current().is_none());
}

#[test]
fn test_rewind_at_start_clears_all() {
    let mut jl = Jumplist::new();
    jl.push(Jump {
        buffer_id: 1,
        line: 10,
        col: 0,
    });
    jl.push(Jump {
        buffer_id: 1,
        line: 20,
        col: 0,
    });
    jl.backward(2); // current = 0
    jl.push(Jump {
        buffer_id: 1,
        line: 15,
        col: 0,
    });
    assert_eq!(jl.len(), 1);
    assert_eq!(jl.get(0).unwrap().line, 15);
    assert_eq!(jl.current_index(), 1);
}

#[test]
fn test_push_after_backward_replaces_forward() {
    let mut jl = Jumplist::new();
    jl.push(Jump {
        buffer_id: 1,
        line: 10,
        col: 0,
    });
    jl.push(Jump {
        buffer_id: 1,
        line: 20,
        col: 0,
    });
    jl.push(Jump {
        buffer_id: 1,
        line: 30,
        col: 0,
    });
    jl.backward(1); // current = 2, at line 20
    jl.push(Jump {
        buffer_id: 1,
        line: 25,
        col: 0,
    });
    assert_eq!(jl.len(), 3);
    assert_eq!(jl.get(2).unwrap().line, 25);
}

#[test]
fn test_remove_buffer_when_current_removed() {
    let mut jl = Jumplist::new();
    jl.push(Jump {
        buffer_id: 1,
        line: 10,
        col: 0,
    });
    jl.push(Jump {
        buffer_id: 2,
        line: 20,
        col: 0,
    });
    jl.push(Jump {
        buffer_id: 1,
        line: 30,
        col: 0,
    });
    jl.backward(1); // current = 2 (line 20)
    jl.remove_buffer(2);
    // After removing the current jump, current should not point past the list.
    assert_eq!(jl.len(), 2);
    assert!(jl.current_index() <= jl.len());
}

#[test]
fn test_shift_lines_negative() {
    let mut jl = Jumplist::new();
    jl.push(Jump {
        buffer_id: 1,
        line: 10,
        col: 0,
    });
    jl.push(Jump {
        buffer_id: 1,
        line: 20,
        col: 0,
    });
    jl.shift_lines(1, 15, -5);
    assert_eq!(jl.get(0).unwrap().line, 10);
    assert_eq!(jl.get(1).unwrap().line, 15);
}

#[test]
fn test_forward_at_end_returns_none() {
    let mut jl = Jumplist::new();
    jl.push(Jump {
        buffer_id: 1,
        line: 10,
        col: 0,
    });
    assert!(jl.forward(1).is_none());
}

#[test]
fn test_capacity_overflow_navigation() {
    // After capacity overflow, navigation should still work on the retained jumps.
    let mut jl = Jumplist::with_capacity(3);
    for i in 1..=4 {
        jl.push(Jump {
            buffer_id: 1,
            line: i,
            col: 0,
        });
    }
    assert_eq!(jl.len(), 3);
    assert_eq!(jl.current_index(), 3);
    assert_eq!(jl.backward(1).unwrap().line, 3);
    assert_eq!(jl.backward(1).unwrap().line, 2);
    assert!(jl.backward(1).is_none());
}

#[test]
fn test_with_capacity_zero() {
    let mut jl = Jumplist::with_capacity(0);
    jl.push(Jump {
        buffer_id: 1,
        line: 1,
        col: 0,
    });
    assert!(jl.is_empty());
    assert_eq!(jl.current_index(), 0);
}

#[test]
fn test_is_empty_and_len() {
    let mut jl = Jumplist::new();
    assert!(jl.is_empty());
    assert_eq!(jl.len(), 0);
    jl.push(Jump {
        buffer_id: 1,
        line: 1,
        col: 0,
    });
    assert!(!jl.is_empty());
    assert_eq!(jl.len(), 1);
}

#[test]
fn test_get_out_of_bounds_returns_none() {
    let jl = Jumplist::new();
    assert!(jl.get(0).is_none());
}

#[test]
fn test_jumps_returns_slice() {
    let mut jl = Jumplist::new();
    jl.push(Jump {
        buffer_id: 1,
        line: 1,
        col: 2,
    });
    assert_eq!(jl.jumps().len(), 1);
    assert_eq!(jl.jumps()[0].line, 1);
}

#[test]
fn test_remap_buffer_no_match_is_noop() {
    let mut jl = Jumplist::new();
    jl.push(Jump {
        buffer_id: 1,
        line: 1,
        col: 0,
    });
    jl.remap_buffer(99, 100);
    assert_eq!(jl.get(0).unwrap().buffer_id, 1);
}

#[test]
fn test_shift_lines_at_exact_line() {
    let mut jl = Jumplist::new();
    jl.push(Jump {
        buffer_id: 1,
        line: 10,
        col: 0,
    });
    jl.shift_lines(1, 10, 5);
    assert_eq!(jl.get(0).unwrap().line, 15);
}

#[test]
fn test_shift_lines_negative_saturates() {
    let mut jl = Jumplist::new();
    jl.push(Jump {
        buffer_id: 1,
        line: 3,
        col: 0,
    });
    jl.shift_lines(1, 0, -10);
    assert_eq!(jl.get(0).unwrap().line, 0);
}

#[test]
fn test_remove_buffer_all_jumps() {
    let mut jl = Jumplist::new();
    jl.push(Jump {
        buffer_id: 1,
        line: 10,
        col: 0,
    });
    jl.push(Jump {
        buffer_id: 1,
        line: 20,
        col: 0,
    });
    jl.remove_buffer(1);
    assert!(jl.is_empty());
    assert_eq!(jl.current_index(), 0);
}

#[test]
fn test_remove_buffer_current_at_removed_position() {
    let mut jl = Jumplist::new();
    jl.push(Jump {
        buffer_id: 1,
        line: 10,
        col: 0,
    });
    jl.push(Jump {
        buffer_id: 2,
        line: 20,
        col: 0,
    });
    jl.push(Jump {
        buffer_id: 3,
        line: 30,
        col: 0,
    });
    jl.backward(1); // current at line 20 (buffer 2)
    jl.remove_buffer(2);
    assert_eq!(jl.len(), 2);
    assert!(jl.current_index() <= jl.len());
    assert!(jl.jumps().iter().all(|j| j.buffer_id != 2));
}

#[test]
fn test_push_duplicate_of_current_after_backward_dedup() {
    let mut jl = Jumplist::new();
    jl.push(Jump {
        buffer_id: 1,
        line: 10,
        col: 0,
    });
    jl.push(Jump {
        buffer_id: 1,
        line: 20,
        col: 0,
    });
    jl.push(Jump {
        buffer_id: 1,
        line: 30,
        col: 0,
    });
    jl.backward(2); // current=1, at line 10
    jl.push(Jump {
        buffer_id: 1,
        line: 10,
        col: 0,
    }); // duplicate of current, forward jumps discarded
    assert_eq!(jl.len(), 1);
    assert_eq!(jl.current_index(), 1);
}

#[test]
fn test_backward_count_zero_acts_like_one() {
    let mut jl = Jumplist::new();
    jl.push(Jump {
        buffer_id: 1,
        line: 10,
        col: 0,
    });
    jl.push(Jump {
        buffer_id: 1,
        line: 20,
        col: 0,
    });
    assert_eq!(jl.backward(0).unwrap().line, 10);
    assert_eq!(jl.current_index(), 1);
}

#[test]
fn test_forward_count_zero_acts_like_one() {
    let mut jl = Jumplist::new();
    jl.push(Jump {
        buffer_id: 1,
        line: 10,
        col: 0,
    });
    jl.push(Jump {
        buffer_id: 1,
        line: 20,
        col: 0,
    });
    jl.backward(2); // current at 0
    assert_eq!(jl.forward(0).unwrap().line, 10);
    assert_eq!(jl.current_index(), 1);
}

#[test]
fn test_backward_large_count_from_second_jump_returns_none() {
    // From current=2 (at first jump), backward(5) clamps to before-first (current=0)
    // and returns None, matching five sequential C-o presses.
    let mut jl = Jumplist::new();
    jl.push(Jump {
        buffer_id: 1,
        line: 10,
        col: 0,
    });
    jl.push(Jump {
        buffer_id: 1,
        line: 20,
        col: 0,
    });
    assert!(jl.backward(5).is_none());
    assert_eq!(jl.current_index(), 0);
}

#[test]
fn test_forward_large_count_from_start() {
    let mut jl = Jumplist::new();
    jl.push(Jump {
        buffer_id: 1,
        line: 10,
        col: 0,
    });
    jl.push(Jump {
        buffer_id: 1,
        line: 20,
        col: 0,
    });
    jl.backward(2);
    assert_eq!(jl.forward(10).unwrap().line, 20);
    assert_eq!(jl.current_index(), 2);
}

#[test]
fn test_capacity_one_navigation() {
    let mut jl = Jumplist::with_capacity(1);
    jl.push(Jump {
        buffer_id: 1,
        line: 10,
        col: 0,
    });
    jl.push(Jump {
        buffer_id: 1,
        line: 20,
        col: 0,
    });
    assert_eq!(jl.len(), 1);
    assert_eq!(jl.current_index(), 1);
    assert!(jl.backward(1).is_none());
    assert_eq!(jl.current_index(), 0);
}

#[test]
fn test_clear_then_push() {
    let mut jl = Jumplist::new();
    jl.push(Jump {
        buffer_id: 1,
        line: 10,
        col: 0,
    });
    jl.clear();
    jl.push(Jump {
        buffer_id: 2,
        line: 5,
        col: 1,
    });
    assert_eq!(jl.len(), 1);
    assert_eq!(jl.current().unwrap().buffer_id, 2);
}

#[derive(Debug, Clone)]
enum Action {
    Push(Jump),
    Backward(u8),
    Forward(u8),
    RemoveBuffer(u8),
    Remap(u8, u8),
    ShiftLines(u8, u8, i8),
    Clear,
}

impl Arbitrary for Action {
    fn arbitrary(g: &mut Gen) -> Self {
        let kind = u8::arbitrary(g) % 7;
        match kind {
            0 => Action::Push(Jump::arbitrary(g)),
            1 => Action::Backward(u8::arbitrary(g)),
            2 => Action::Forward(u8::arbitrary(g)),
            3 => Action::RemoveBuffer(u8::arbitrary(g) % 4),
            4 => Action::Remap(u8::arbitrary(g) % 4, u8::arbitrary(g) % 4),
            5 => Action::ShiftLines(
                u8::arbitrary(g) % 4,
                u8::arbitrary(g) % 32,
                (u8::arbitrary(g) % 11) as i8 - 5,
            ),
            _ => Action::Clear,
        }
    }
}

quickcheck! {
    fn prop_invariants_after_random_actions(actions: Vec<Action>) -> bool {
        let capacity = 10usize;
        let mut jl = Jumplist::with_capacity(capacity);

        for action in actions {
            match action {
                Action::Push(jump) => {
                    jl.push(jump);
                    if jl.current_index() != jl.len() {
                        return false;
                    }
                }
                Action::Backward(count) => {
                    let _ = jl.backward(count as usize);
                }
                Action::Forward(count) => {
                    let _ = jl.forward(count as usize);
                }
                Action::RemoveBuffer(id) => {
                    let target = id as u64;
                    jl.remove_buffer(target);
                    if jl.jumps().iter().any(|j| j.buffer_id == target) {
                        return false;
                    }
                }
                Action::Remap(old, new) => {
                    let old = old as u64;
                    let new = new as u64;
                    jl.remap_buffer(old, new);
                    if old != new && jl.jumps().iter().any(|j| j.buffer_id == old) {
                        return false;
                    }
                }
                Action::ShiftLines(buf, line, delta) => {
                    jl.shift_lines(buf as u64, line as usize, delta as isize);
                }
                Action::Clear => {
                    jl.clear();
                    if !jl.is_empty() || jl.current_index() != 0 {
                        return false;
                    }
                }
            }

            // Universal invariants.
            if jl.len() > capacity
                || jl.current_index() > jl.len()
                || jl.jumps().len() != jl.len()
            {
                return false;
            }

            let expected_current = if jl.current_index() > 0 {
                jl.get(jl.current_index() - 1)
            } else {
                None
            };
            if jl.current() != expected_current {
                return false;
            }

            let expected_peek_back = if jl.current_index() > 1 {
                jl.get(jl.current_index() - 2)
            } else {
                None
            };
            if jl.peek_backward() != expected_peek_back {
                return false;
            }

            let expected_peek_forward = jl.get(jl.current_index());
            if jl.peek_forward() != expected_peek_forward {
                return false;
            }
        }

        true
    }
}

quickcheck! {
    fn prop_push_result_matches_jumps(actions: Vec<Action>) -> bool {
        let capacity = 8usize;
        let mut jl = Jumplist::with_capacity(capacity);
        let mut model: Vec<Jump> = Vec::new();

        for action in actions {
            match action {
                Action::Push(jump) => {
                    jl.push(jump);
                    // Record the jump in a reference model only when it would
                    // actually be appended, respecting consecutive dedup and capacity.
                    if model.last() != Some(&jump) {
                        model.push(jump);
                        if model.len() > capacity {
                            model.drain(0..model.len() - capacity);
                        }
                    }
                }
                Action::Clear => {
                    jl.clear();
                    model.clear();
                }
                _ => {}
            }
        }

        jl.jumps() == model.as_slice()
    }
}
