use super::*;
use quickcheck::{TestResult, quickcheck};

#[test]
fn test_push_appends_jump() {
    let mut hist = JumpHistory::new(10);
    assert_eq!(
        hist.push(Jump {
            buffer_id: 1,
            line: 5,
            col: 3
        }),
        0
    );
    assert_eq!(hist.len(), 1);
    assert_eq!(hist.get(0).unwrap().line, 5);
}

#[test]
fn test_push_dedups_consecutive_identical_jumps() {
    let mut hist = JumpHistory::new(10);
    let jump = Jump {
        buffer_id: 1,
        line: 5,
        col: 3,
    };
    hist.push(jump);
    assert_eq!(hist.push(jump), 0);
    assert_eq!(hist.len(), 1);
}

#[test]
fn test_push_keeps_non_consecutive_duplicates() {
    let mut hist = JumpHistory::new(10);
    let jump = Jump {
        buffer_id: 1,
        line: 5,
        col: 3,
    };
    hist.push(jump);
    hist.push(Jump {
        buffer_id: 2,
        line: 1,
        col: 0,
    });
    hist.push(jump);
    assert_eq!(hist.len(), 3);
}

#[test]
fn test_push_reports_overflow() {
    let mut hist = JumpHistory::new(2);
    assert_eq!(
        hist.push(Jump {
            buffer_id: 1,
            line: 1,
            col: 0
        }),
        0
    );
    assert_eq!(
        hist.push(Jump {
            buffer_id: 1,
            line: 2,
            col: 0
        }),
        0
    );
    assert_eq!(
        hist.push(Jump {
            buffer_id: 1,
            line: 3,
            col: 0
        }),
        1
    );
    assert_eq!(hist.len(), 2);
    assert_eq!(hist.get(0).unwrap().line, 2);
    assert_eq!(hist.get(1).unwrap().line, 3);
}

#[test]
fn test_push_reports_large_overflow() {
    let mut hist = JumpHistory::new(2);
    for i in 1..=5 {
        hist.push(Jump {
            buffer_id: 1,
            line: i,
            col: 0,
        });
    }
    assert_eq!(hist.len(), 2);
    assert_eq!(hist.get(0).unwrap().line, 4);
    assert_eq!(hist.get(1).unwrap().line, 5);
}

#[test]
fn test_capacity_zero_drops_everything() {
    let mut hist = JumpHistory::new(0);
    assert_eq!(
        hist.push(Jump {
            buffer_id: 1,
            line: 1,
            col: 0
        }),
        1
    );
    assert!(hist.is_empty());
}

#[test]
fn test_truncate_to() {
    let mut hist = JumpHistory::new(10);
    for i in 1..=4 {
        hist.push(Jump {
            buffer_id: 1,
            line: i,
            col: 0,
        });
    }
    hist.truncate_to(2);
    assert_eq!(hist.len(), 2);
    assert_eq!(hist.get(1).unwrap().line, 2);
}

#[test]
fn test_truncate_to_beyond_len_is_noop() {
    let mut hist = JumpHistory::new(10);
    hist.push(Jump {
        buffer_id: 1,
        line: 1,
        col: 0,
    });
    hist.truncate_to(100);
    assert_eq!(hist.len(), 1);
}

#[test]
fn test_get_out_of_bounds_returns_none() {
    let hist = JumpHistory::new(10);
    assert!(hist.get(0).is_none());
    assert!(hist.slice().is_empty());
}

#[test]
fn test_clear() {
    let mut hist = JumpHistory::new(10);
    hist.push(Jump {
        buffer_id: 1,
        line: 1,
        col: 0,
    });
    hist.clear();
    assert!(hist.is_empty());
    assert_eq!(hist.len(), 0);
}

#[test]
fn test_remap_buffer_changes_matching_ids() {
    let mut hist = JumpHistory::new(10);
    hist.push(Jump {
        buffer_id: 1,
        line: 10,
        col: 0,
    });
    hist.push(Jump {
        buffer_id: 2,
        line: 20,
        col: 0,
    });
    hist.push(Jump {
        buffer_id: 1,
        line: 30,
        col: 0,
    });
    hist.remap_buffer(1, 99);
    assert_eq!(hist.get(0).unwrap().buffer_id, 99);
    assert_eq!(hist.get(1).unwrap().buffer_id, 2);
    assert_eq!(hist.get(2).unwrap().buffer_id, 99);
}

#[test]
fn test_remap_buffer_no_match_is_noop() {
    let mut hist = JumpHistory::new(10);
    hist.push(Jump {
        buffer_id: 1,
        line: 10,
        col: 0,
    });
    hist.remap_buffer(99, 100);
    assert_eq!(hist.get(0).unwrap().buffer_id, 1);
}

#[test]
fn test_remap_buffer_same_id_is_noop() {
    let mut hist = JumpHistory::new(10);
    hist.push(Jump {
        buffer_id: 1,
        line: 10,
        col: 0,
    });
    hist.remap_buffer(1, 1);
    assert_eq!(hist.get(0).unwrap().buffer_id, 1);
}

#[test]
fn test_remove_buffer_returns_kept_flags() {
    let mut hist = JumpHistory::new(10);
    hist.push(Jump {
        buffer_id: 1,
        line: 10,
        col: 0,
    });
    hist.push(Jump {
        buffer_id: 2,
        line: 20,
        col: 0,
    });
    hist.push(Jump {
        buffer_id: 1,
        line: 30,
        col: 0,
    });
    let kept = hist.remove_buffer(1);
    assert_eq!(kept, vec![false, true, false]);
    assert_eq!(hist.len(), 1);
    assert_eq!(hist.get(0).unwrap().buffer_id, 2);
}

#[test]
fn test_remove_buffer_all_jumps() {
    let mut hist = JumpHistory::new(10);
    hist.push(Jump {
        buffer_id: 1,
        line: 10,
        col: 0,
    });
    hist.push(Jump {
        buffer_id: 1,
        line: 20,
        col: 0,
    });
    let kept = hist.remove_buffer(1);
    assert_eq!(kept, vec![false, false]);
    assert!(hist.is_empty());
}

#[test]
fn test_remove_buffer_no_match_is_noop() {
    let mut hist = JumpHistory::new(10);
    hist.push(Jump {
        buffer_id: 1,
        line: 10,
        col: 0,
    });
    let kept = hist.remove_buffer(99);
    assert_eq!(kept, vec![true]);
    assert_eq!(hist.len(), 1);
}

#[test]
fn test_shift_lines_positive() {
    let mut hist = JumpHistory::new(10);
    hist.push(Jump {
        buffer_id: 1,
        line: 5,
        col: 0,
    });
    hist.push(Jump {
        buffer_id: 1,
        line: 10,
        col: 0,
    });
    hist.push(Jump {
        buffer_id: 2,
        line: 12,
        col: 0,
    });
    hist.shift_lines(1, 10, 3);
    assert_eq!(hist.get(0).unwrap().line, 5); // before line 10
    assert_eq!(hist.get(1).unwrap().line, 13); // at/after line 10
    assert_eq!(hist.get(2).unwrap().line, 12); // different buffer
}

#[test]
fn test_shift_lines_negative_saturates_at_zero() {
    let mut hist = JumpHistory::new(10);
    hist.push(Jump {
        buffer_id: 1,
        line: 3,
        col: 0,
    });
    hist.shift_lines(1, 0, -5);
    assert_eq!(hist.get(0).unwrap().line, 0);
}

#[test]
fn test_shift_lines_zero_delta_is_noop() {
    let mut hist = JumpHistory::new(10);
    hist.push(Jump {
        buffer_id: 1,
        line: 5,
        col: 0,
    });
    hist.shift_lines(1, 5, 0);
    assert_eq!(hist.get(0).unwrap().line, 5);
}

quickcheck! {
    fn prop_push_matches_reference_model(capacity: u8, jumps: Vec<Jump>) -> TestResult {
        let capacity = capacity.max(1) as usize;
        let mut hist = JumpHistory::new(capacity);
        let mut model: Vec<Jump> = Vec::new();

        for jump in jumps {
            hist.push(jump);
            if model.last() != Some(&jump) {
                model.push(jump);
                if model.len() > capacity {
                    let overflow = model.len() - capacity;
                    model.drain(0..overflow);
                }
            }
        }

        TestResult::from_bool(hist.slice() == model.as_slice())
    }
}

quickcheck! {
    fn prop_remove_buffer_eliminates_target(jumps: Vec<Jump>, target: u8) -> bool {
        let target = (target % 4) as u64;
        let mut hist = JumpHistory::new(100);
        for jump in jumps {
            hist.push(jump);
        }
        hist.remove_buffer(target);
        hist.slice().iter().all(|j| j.buffer_id != target)
    }
}
