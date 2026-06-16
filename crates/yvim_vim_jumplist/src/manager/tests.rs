use super::*;
use crate::Jump;
use quickcheck::{Arbitrary, Gen, quickcheck};

#[test]
fn test_manager_get_or_create() {
    let mut mgr = JumplistManager::new();
    let jl = mgr.get_or_create(1);
    jl.push(Jump {
        buffer_id: 1,
        line: 10,
        col: 0,
    });
    assert_eq!(mgr.get(1).unwrap().len(), 1);
}

#[test]
fn test_manager_remove_window() {
    let mut mgr = JumplistManager::new();
    mgr.get_or_create(1).push(Jump {
        buffer_id: 1,
        line: 10,
        col: 0,
    });
    mgr.remove_window(1);
    assert!(mgr.get(1).is_none());
}

#[test]
fn test_manager_remove_buffer() {
    let mut mgr = JumplistManager::new();
    mgr.get_or_create(1).push(Jump {
        buffer_id: 1,
        line: 10,
        col: 0,
    });
    mgr.get_or_create(1).push(Jump {
        buffer_id: 2,
        line: 20,
        col: 0,
    });
    mgr.get_or_create(2).push(Jump {
        buffer_id: 1,
        line: 30,
        col: 0,
    });
    mgr.remove_buffer(1);
    assert_eq!(mgr.get(1).unwrap().len(), 1);
    assert_eq!(mgr.get(2).unwrap().len(), 0);
}

#[test]
fn test_manager_shift_lines() {
    let mut mgr = JumplistManager::new();
    mgr.get_or_create(1).push(Jump {
        buffer_id: 1,
        line: 10,
        col: 0,
    });
    mgr.get_or_create(2).push(Jump {
        buffer_id: 1,
        line: 20,
        col: 0,
    });
    mgr.shift_lines(1, 15, 3);
    assert_eq!(mgr.get(1).unwrap().get(0).unwrap().line, 10);
    assert_eq!(mgr.get(2).unwrap().get(0).unwrap().line, 23);
}

#[test]
fn test_manager_with_capacity() {
    let mut mgr = JumplistManager::with_capacity(5);
    let jl = mgr.get_or_create(1);
    for i in 1..=10 {
        jl.push(Jump {
            buffer_id: 1,
            line: i,
            col: 0,
        });
    }
    assert_eq!(jl.len(), 5);
}

#[test]
fn test_manager_get_mut() {
    let mut mgr = JumplistManager::new();
    mgr.get_or_create(1).push(Jump {
        buffer_id: 1,
        line: 10,
        col: 0,
    });
    mgr.get_mut(1).unwrap().clear();
    assert!(mgr.get(1).unwrap().is_empty());
}

#[test]
fn test_manager_get_returns_none_for_unknown_window() {
    let mgr = JumplistManager::new();
    assert!(mgr.get(42).is_none());
}

#[test]
fn test_manager_get_mut_returns_none_for_unknown_window() {
    let mut mgr = JumplistManager::new();
    assert!(mgr.get_mut(42).is_none());
}

#[test]
fn test_manager_get_or_create_same_window_reuses_list() {
    let mut mgr = JumplistManager::new();
    mgr.get_or_create(7).push(Jump {
        buffer_id: 1,
        line: 10,
        col: 0,
    });
    mgr.get_or_create(7).push(Jump {
        buffer_id: 1,
        line: 20,
        col: 0,
    });
    assert_eq!(mgr.get(7).unwrap().len(), 2);
}

#[test]
fn test_manager_remove_window_nonexistent_is_noop() {
    let mut mgr = JumplistManager::new();
    mgr.remove_window(99);
    assert!(mgr.get(99).is_none());
}

#[test]
fn test_manager_clear_removes_all_lists() {
    let mut mgr = JumplistManager::new();
    mgr.get_or_create(1).push(Jump {
        buffer_id: 1,
        line: 10,
        col: 0,
    });
    mgr.get_or_create(2).push(Jump {
        buffer_id: 1,
        line: 20,
        col: 0,
    });
    mgr.clear();
    assert!(mgr.get(1).is_none());
    assert!(mgr.get(2).is_none());
}

#[test]
fn test_manager_window_independence() {
    let mut mgr = JumplistManager::new();
    mgr.get_or_create(1).push(Jump {
        buffer_id: 1,
        line: 10,
        col: 0,
    });
    mgr.get_or_create(2).push(Jump {
        buffer_id: 2,
        line: 20,
        col: 0,
    });
    assert_eq!(mgr.get(1).unwrap().get(0).unwrap().buffer_id, 1);
    assert_eq!(mgr.get(2).unwrap().get(0).unwrap().buffer_id, 2);
}

#[test]
fn test_manager_remove_buffer_no_lists() {
    let mut mgr = JumplistManager::new();
    mgr.remove_buffer(1);
    assert!(mgr.get(1).is_none());
}

#[test]
fn test_manager_shift_lines_no_lists() {
    let mut mgr = JumplistManager::new();
    mgr.shift_lines(1, 10, 3);
    assert!(mgr.get(1).is_none());
}

#[test]
fn test_manager_default_capacity() {
    let mut mgr = JumplistManager::with_capacity(2);
    let jl = mgr.get_or_create(1);
    for i in 1..=4 {
        jl.push(Jump {
            buffer_id: 1,
            line: i,
            col: 0,
        });
    }
    assert_eq!(jl.len(), 2);
}

#[derive(Debug, Clone)]
enum WindowedAction {
    WindowAction(u8, ListAction),
    RemoveBuffer(u8),
    ShiftLines(u8, u8, i8),
    Clear,
}

#[derive(Debug, Clone)]
enum ListAction {
    Push(Jump),
    Backward(u8),
    Forward(u8),
    Clear,
}

impl Arbitrary for ListAction {
    fn arbitrary(g: &mut Gen) -> Self {
        let kind = u8::arbitrary(g) % 4;
        match kind {
            0 => ListAction::Push(Jump::arbitrary(g)),
            1 => ListAction::Backward(u8::arbitrary(g)),
            2 => ListAction::Forward(u8::arbitrary(g)),
            _ => ListAction::Clear,
        }
    }
}

impl Arbitrary for WindowedAction {
    fn arbitrary(g: &mut Gen) -> Self {
        let kind = u8::arbitrary(g) % 7;
        match kind {
            0..=3 => WindowedAction::WindowAction(u8::arbitrary(g) % 3, ListAction::arbitrary(g)),
            4 => WindowedAction::RemoveBuffer(u8::arbitrary(g) % 4),
            5 => WindowedAction::ShiftLines(
                u8::arbitrary(g) % 4,
                u8::arbitrary(g) % 32,
                (u8::arbitrary(g) % 11) as i8 - 5,
            ),
            _ => WindowedAction::Clear,
        }
    }
}

quickcheck! {
    fn prop_manager_per_window_invariants(actions: Vec<WindowedAction>) -> bool {
        let mut mgr = JumplistManager::with_capacity(8);

        for action in actions {
            match action {
                WindowedAction::WindowAction(window, list_action) => {
                    let jl = mgr.get_or_create(window as u64);
                    match list_action {
                        ListAction::Push(jump) => jl.push(jump),
                        ListAction::Backward(count) => {
                            jl.backward(count as usize);
                        }
                        ListAction::Forward(count) => {
                            jl.forward(count as usize);
                        }
                        ListAction::Clear => jl.clear(),
                    }
                    if jl.current_index() > jl.len() {
                        return false;
                    }
                }
                WindowedAction::RemoveBuffer(id) => mgr.remove_buffer(id as u64),
                WindowedAction::ShiftLines(buf, line, delta) => {
                    mgr.shift_lines(buf as u64, line as usize, delta as isize)
                }
                WindowedAction::Clear => mgr.clear(),
            }
        }

        true
    }
}
