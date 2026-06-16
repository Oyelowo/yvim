use super::*;
use crate::MarkProvider;
use quickcheck::quickcheck;

#[test]
fn test_mark_manager() {
    let mut mm = MarkManager::new();
    mm.set('a', 1, 10, 5).unwrap();
    mm.set('A', 1, 20, 10).unwrap();
    assert!(mm.get('a', 1).is_some());
    assert!(mm.get('A', 1).is_some());
}

#[test]
fn test_mark_manager_special_marks() {
    let mut mm = MarkManager::new();
    mm.set('^', 1, 5, 3).unwrap();
    mm.set('.', 1, 10, 0).unwrap();
    assert_eq!(mm.get('^', 1).unwrap().pos.line, 5);
    assert_eq!(mm.get('.', 1).unwrap().pos.line, 10);
}

#[test]
fn test_mark_manager_invalid_mark() {
    let mut mm = MarkManager::new();
    assert!(mm.set('!', 1, 10, 5).is_err());
}

#[test]
fn test_mark_manager_remove_buffer() {
    let mut mm = MarkManager::new();
    mm.set('a', 1, 10, 5).unwrap();
    mm.set('A', 1, 20, 10).unwrap();
    mm.remove_buffer(1);
    assert!(mm.get('a', 1).is_none());
    assert!(mm.get('A', 1).is_none());
}

#[test]
fn test_mark_manager_shift_after() {
    let mut mm = MarkManager::new();
    mm.set('a', 1, 10, 5).unwrap();
    mm.set('A', 1, 20, 10).unwrap();
    mm.shift_after(1, 15, 5);
    // before line 15, unchanged
    assert_eq!(mm.get('a', 1).unwrap().pos.line, 10);
    // after line 15, shifted
    assert_eq!(mm.get('A', 1).unwrap().pos.line, 25);
}

#[test]
fn test_mark_manager_shift_after_special_marks() {
    let mut mm = MarkManager::new();
    mm.set('^', 1, 10, 0).unwrap();
    mm.set('.', 1, 20, 0).unwrap();
    mm.shift_after(1, 15, 5);
    assert_eq!(mm.get('^', 1).unwrap().pos.line, 10);
    assert_eq!(mm.get('.', 1).unwrap().pos.line, 25);
}

#[test]
fn test_mark_manager_last_visual_yank_change() {
    let mut mm = MarkManager::new();
    mm.set_last_visual(
        1,
        MarkPosition { line: 1, col: 0 },
        MarkPosition { line: 5, col: 10 },
    );
    mm.set_last_yank(
        1,
        MarkPosition { line: 2, col: 0 },
        MarkPosition { line: 3, col: 5 },
    );
    mm.set_last_change_range(
        1,
        MarkPosition { line: 4, col: 0 },
        MarkPosition { line: 6, col: 5 },
    );

    assert_eq!(mm.get('<', 1).unwrap().pos.line, 1);
    assert_eq!(mm.get('>', 1).unwrap().pos.line, 5);
    // yank takes precedence over change for '['
    assert_eq!(mm.get('[', 1).unwrap().pos.line, 2);
    assert_eq!(mm.get(']', 1).unwrap().pos.line, 3);
}

#[test]
fn test_mark_manager_motion_prefixes_not_marks() {
    let mm = MarkManager::new();
    assert!(mm.get('\'', 1).is_none());
    assert!(mm.get('`', 1).is_none());
}

#[test]
fn test_mark_manager_list_local() {
    let mut mm = MarkManager::new();
    mm.set('a', 1, 10, 0).unwrap();
    mm.set('b', 1, 20, 0).unwrap();
    let list = mm.list_local(1);
    assert_eq!(list.len(), 2);
}

#[test]
fn test_mark_manager_list_global() {
    let mut mm = MarkManager::new();
    mm.set('A', 1, 10, 0).unwrap();
    mm.set('B', 1, 20, 0).unwrap();
    let list = mm.list_global();
    assert_eq!(list.len(), 2);
}

#[test]
fn test_global_mark_across_buffers() {
    let mut mm = MarkManager::new();
    mm.set('A', 1, 10, 5).unwrap();
    let m = mm.get('A', 2).unwrap();
    assert_eq!(m.buffer_id, 1);
    assert_eq!(m.pos.line, 10);
    assert_eq!(m.pos.col, 5);
    assert!(m.global);
}

#[test]
fn test_local_mark_isolated_per_buffer() {
    let mut mm = MarkManager::new();
    mm.set('a', 1, 10, 5).unwrap();
    assert!(mm.get('a', 1).is_some());
    assert!(mm.get('a', 2).is_none());
}

#[test]
fn test_remove_buffer_clears_marks() {
    let mut mm = MarkManager::new();
    mm.set('a', 1, 10, 5).unwrap();
    mm.set('A', 1, 20, 10).unwrap();
    mm.remove_buffer(1);
    assert!(mm.get('a', 1).is_none());
    assert!(mm.get('A', 2).is_none());
}

#[test]
fn test_special_mark_not_found_initially() {
    let mm = MarkManager::new();
    assert!(mm.get('^', 1).is_none());
    assert!(mm.get('.', 1).is_none());
}

#[test]
fn test_special_mark_scoped_to_buffer() {
    let mut mm = MarkManager::new();
    mm.set_last_insert(1, MarkPosition { line: 5, col: 0 });
    assert!(mm.get('^', 1).is_some());
    assert!(mm.get('^', 2).is_none());
}

#[test]
fn test_special_mark_remove_buffer() {
    let mut mm = MarkManager::new();
    mm.set_last_insert(1, MarkPosition { line: 5, col: 0 });
    mm.set_last_change(2, MarkPosition { line: 10, col: 0 });
    mm.remove_buffer(1);
    assert!(mm.get('^', 1).is_none());
    assert!(mm.get('.', 2).is_some());
}

#[test]
fn test_remove_special_mark() {
    let mut mm = MarkManager::new();
    mm.set('^', 1, 5, 0).unwrap();
    let removed = mm.remove('^', 1).unwrap();
    assert_eq!(removed.pos.line, 5);
    assert!(mm.get('^', 1).is_none());
}

#[test]
fn test_mark_manager_set_invalid_variants() {
    let mut mm = MarkManager::new();
    assert!(matches!(
        mm.set('!', 1, 0, 0),
        Err(MarkError::InvalidMarkName('!'))
    ));
    assert!(matches!(
        mm.set(' ', 1, 0, 0),
        Err(MarkError::InvalidMarkName(' '))
    ));
    assert!(matches!(
        mm.set('é', 1, 0, 0),
        Err(MarkError::InvalidMarkName('é'))
    ));
}

#[test]
fn test_mark_manager_get_invalid_returns_none() {
    let mm = MarkManager::new();
    assert!(mm.get('1', 1).is_none());
    assert!(mm.get(' ', 1).is_none());
}

#[test]
fn test_mark_manager_remove_local_mark() {
    let mut mm = MarkManager::new();
    mm.set('a', 1, 10, 5).unwrap();
    let removed = mm.remove('a', 1).unwrap();
    assert_eq!(removed.pos.line, 10);
    assert_eq!(removed.global, false);
    assert!(mm.get('a', 1).is_none());
}

#[test]
fn test_mark_manager_remove_global_mark() {
    let mut mm = MarkManager::new();
    mm.set('A', 1, 20, 10).unwrap();
    let removed = mm.remove('A', 1).unwrap();
    assert_eq!(removed.global, true);
    assert!(mm.get('A', 1).is_none());
}

#[test]
fn test_mark_manager_remove_invalid_mark() {
    let mut mm = MarkManager::new();
    assert!(mm.remove('!', 1).is_none());
}

#[test]
fn test_mark_manager_remove_missing_local_buffer() {
    let mut mm = MarkManager::new();
    assert!(mm.remove('a', 99).is_none());
}

#[test]
fn test_mark_manager_set_special_public() {
    let mut mm = MarkManager::new();
    mm.set_special('^', 1, MarkPosition { line: 7, col: 3 });
    assert_eq!(
        mm.get('^', 1).unwrap().pos,
        MarkPosition { line: 7, col: 3 }
    );
}

#[test]
fn test_mark_manager_get_or_create_local() {
    let mut mm = MarkManager::new();
    let local = mm.get_or_create_local(42);
    local.set('a', 1, 2).unwrap();
    assert_eq!(
        mm.get('a', 42).unwrap().pos,
        MarkPosition { line: 1, col: 2 }
    );
}

#[test]
fn test_mark_manager_shift_after_zero_delta() {
    let mut mm = MarkManager::new();
    mm.set('a', 1, 10, 5).unwrap();
    mm.shift_after(1, 5, 0);
    assert_eq!(mm.get('a', 1).unwrap().pos.line, 10);
}

#[test]
fn test_mark_manager_shift_after_min_isize() {
    let mut mm = MarkManager::new();
    mm.set('a', 1, 100, 0).unwrap();
    mm.set('A', 1, 100, 0).unwrap();
    mm.set('^', 1, 100, 0).unwrap();
    mm.shift_after(1, 10, isize::MIN);
    assert_eq!(mm.get('a', 1).unwrap().pos.line, 10);
    assert_eq!(mm.get('A', 1).unwrap().pos.line, 10);
    assert_eq!(mm.get('^', 1).unwrap().pos.line, 10);
}

#[test]
fn test_mark_manager_list_local_sorted() {
    let mut mm = MarkManager::new();
    mm.set('c', 1, 1, 0).unwrap();
    mm.set('a', 1, 2, 0).unwrap();
    mm.set('b', 1, 3, 0).unwrap();
    let list = mm.list_local(1);
    assert_eq!(list[0].0, 'a');
    assert_eq!(list[1].0, 'b');
    assert_eq!(list[2].0, 'c');
}

#[test]
fn test_mark_manager_list_local_unknown_buffer_empty() {
    let mm = MarkManager::new();
    assert!(mm.list_local(999).is_empty());
}

#[test]
fn test_mark_manager_list_global_sorted() {
    let mut mm = MarkManager::new();
    mm.set('C', 1, 1, 0).unwrap();
    mm.set('A', 1, 2, 0).unwrap();
    mm.set('B', 1, 3, 0).unwrap();
    let list = mm.list_global();
    assert_eq!(list[0].0, 'A');
    assert_eq!(list[1].0, 'B');
    assert_eq!(list[2].0, 'C');
}

#[test]
fn test_mark_manager_global_mark_different_buffer() {
    let mut mm = MarkManager::new();
    mm.set('A', 1, 10, 5).unwrap();
    let m = mm.get('A', 99).unwrap();
    assert_eq!(m.buffer_id, 1);
    assert!(m.global);
}

#[test]
fn test_mark_manager_bracket_remove_clears_both() {
    let mut mm = MarkManager::new();
    mm.set_last_yank(
        1,
        MarkPosition { line: 2, col: 0 },
        MarkPosition { line: 3, col: 5 },
    );
    mm.set_last_change_range(
        1,
        MarkPosition { line: 4, col: 0 },
        MarkPosition { line: 6, col: 5 },
    );
    let removed_start = mm.remove('[', 1).unwrap();
    assert_eq!(removed_start.pos.line, 2);
    assert!(mm.get('[', 1).is_none());
    let removed_end = mm.remove(']', 1).unwrap();
    assert_eq!(removed_end.pos.line, 3);
    assert!(mm.get(']', 1).is_none());
}

#[test]
fn test_mark_provider_trait() {
    let mut mm = MarkManager::new();
    mm.set('a', 1, 10, 5).unwrap();
    mm.set('A', 1, 20, 10).unwrap();
    let provider: &dyn MarkProvider = &mm;
    assert_eq!(provider.get_mark('a', 1).unwrap().pos.line, 10);
    assert_eq!(provider.get_mark('A', 1).unwrap().pos.line, 20);
    assert!(provider.get_mark('z', 1).is_none());
}

#[test]
fn test_mark_manager_default() {
    let mm = MarkManager::default();
    assert!(mm.get('a', 1).is_none());
    assert!(mm.list_global().is_empty());
}

#[test]
fn test_mark_manager_local_mark_not_visible_cross_buffer() {
    let mut mm = MarkManager::new();
    mm.set('a', 1, 10, 5).unwrap();
    assert!(mm.get('a', 1).is_some());
    assert!(mm.get('a', 2).is_none());
}

quickcheck! {
    fn prop_manager_set_get_roundtrip(name: char, buffer_id: u64, line: usize, col: usize) -> bool {
        let mut mm = MarkManager::new();
        let result = mm.set(name, buffer_id, line, col);
        if crate::types::is_valid_local_mark(name) || crate::types::is_valid_global_mark(name) || crate::types::is_special_auto_mark(name) {
            result.is_ok() && mm.get(name, buffer_id).map(|m| m.pos) == Some(MarkPosition { line, col })
        } else {
            matches!(result, Err(MarkError::InvalidMarkName(_)))
        }
    }

    fn prop_manager_remove_buffer_clears_all(buffer_id: u64) -> bool {
        let other_id = buffer_id.wrapping_add(1);
        let mut mm = MarkManager::new();
        mm.set('a', buffer_id, 1, 0).unwrap();
        mm.set('A', buffer_id, 2, 0).unwrap();
        mm.set('^', buffer_id, 3, 0).unwrap();
        mm.remove_buffer(buffer_id);
        mm.get('a', buffer_id).is_none()
            // Global marks for the removed buffer must vanish even when queried from another buffer.
            && mm.get('A', other_id).is_none()
            && mm.get('^', buffer_id).is_none()
    }

    fn prop_manager_shift_after_preserves_order(line: usize, delta: u16) -> bool {
        let delta = delta as usize;
        let mut mm = MarkManager::new();
        mm.set('a', 1, line, 0).unwrap();
        mm.set('b', 1, line.saturating_add(10), 0).unwrap();
        mm.shift_after(1, line, delta as isize);
        let a = mm.get('a', 1).unwrap().pos.line;
        let b = mm.get('b', 1).unwrap().pos.line;
        a == line.saturating_add(delta) && b >= a
    }
}
