//! Global mark manager across all buffers.

use std::collections::HashMap;

use crate::types::{Mark, MarkError, MarkPosition, is_valid_global_mark};

pub struct GlobalMarkManager {
    marks: HashMap<char, Mark>,
}

impl Default for GlobalMarkManager {
    fn default() -> Self {
        Self::new()
    }
}

impl GlobalMarkManager {
    pub fn new() -> Self {
        Self {
            marks: HashMap::new(),
        }
    }

    pub fn set(
        &mut self,
        name: char,
        buffer_id: u64,
        line: usize,
        col: usize,
    ) -> Result<(), MarkError> {
        if !is_valid_global_mark(name) {
            return Err(MarkError::InvalidMarkName(name));
        }
        self.marks.insert(
            name,
            Mark {
                buffer_id,
                pos: MarkPosition { line, col },
                global: true,
            },
        );
        Ok(())
    }

    pub fn get(&self, name: char) -> Option<&Mark> {
        self.marks.get(&name)
    }

    pub fn remove(&mut self, name: char) -> Option<Mark> {
        self.marks.remove(&name)
    }

    pub fn list(&self) -> Vec<(char, Mark)> {
        let mut v: Vec<_> = self.marks.iter().map(|(&k, &v)| (k, v)).collect();
        v.sort_by_key(|&(k, _)| k);
        v
    }

    pub fn remove_buffer(&mut self, buffer_id: u64) {
        self.marks.retain(|_, m| m.buffer_id != buffer_id);
    }

    pub fn update_position(
        &mut self,
        name: char,
        line: usize,
        col: usize,
    ) -> Result<(), MarkError> {
        if let Some(mark) = self.marks.get_mut(&name) {
            mark.pos.line = line;
            mark.pos.col = col;
            Ok(())
        } else {
            Err(MarkError::MarkNotFound(name))
        }
    }

    pub fn shift_after(&mut self, buffer_id: u64, line: usize, delta: isize) {
        for mark in self.marks.values_mut() {
            if mark.buffer_id == buffer_id {
                if delta > 0 && mark.pos.line >= line {
                    mark.pos.line = mark.pos.line.saturating_add(delta as usize);
                } else if delta < 0 {
                    let abs = delta
                        .checked_abs()
                        .map(|d| d as usize)
                        .unwrap_or(usize::MAX);
                    if mark.pos.line >= line {
                        mark.pos.line = mark.pos.line.saturating_sub(abs).max(line);
                    }
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use quickcheck::quickcheck;

    #[test]
    fn test_global_mark() {
        let mut global = GlobalMarkManager::new();
        global.set('A', 1, 10, 5).unwrap();
        let m = global.get('A').unwrap();
        assert_eq!(m.pos.line, 10);
        assert_eq!(m.pos.col, 5);
        assert_eq!(m.buffer_id, 1);
        assert!(m.global);
    }

    #[test]
    fn test_invalid_global_mark_name() {
        let mut global = GlobalMarkManager::new();
        assert!(global.set('a', 1, 10, 5).is_err());
        assert!(global.set('1', 1, 10, 5).is_err());
    }

    #[test]
    fn test_global_mark_remove_buffer() {
        let mut global = GlobalMarkManager::new();
        global.set('A', 1, 10, 5).unwrap();
        global.set('B', 2, 20, 5).unwrap();
        global.remove_buffer(1);
        assert!(global.get('A').is_none());
        assert!(global.get('B').is_some());
    }

    #[test]
    fn test_global_mark_update_position() {
        let mut global = GlobalMarkManager::new();
        global.set('A', 1, 10, 5).unwrap();
        global.update_position('A', 15, 3).unwrap();
        let m = global.get('A').unwrap();
        assert_eq!(m.pos.line, 15);
        assert_eq!(m.pos.col, 3);
    }

    #[test]
    fn test_global_mark_update_position_not_found() {
        let mut global = GlobalMarkManager::new();
        assert!(global.update_position('A', 15, 3).is_err());
    }

    #[test]
    fn test_global_mark_shift_after() {
        let mut global = GlobalMarkManager::new();
        global.set('A', 1, 5, 0).unwrap();
        global.set('B', 1, 10, 0).unwrap();
        global.shift_after(1, 7, 2);
        assert_eq!(global.get('A').unwrap().pos.line, 5);
        assert_eq!(global.get('B').unwrap().pos.line, 12);
    }

    #[test]
    fn test_global_mark_list_sorted() {
        let mut global = GlobalMarkManager::new();
        global.set('C', 1, 1, 0).unwrap();
        global.set('A', 1, 2, 0).unwrap();
        global.set('B', 1, 3, 0).unwrap();
        let list = global.list();
        assert_eq!(list[0].0, 'A');
        assert_eq!(list[1].0, 'B');
        assert_eq!(list[2].0, 'C');
    }

    #[test]
    fn test_global_mark_all_valid_names() {
        let mut global = GlobalMarkManager::new();
        for c in 'A'..='Z' {
            global.set(c, 1, c as usize, c as usize).unwrap();
            let mark = global.get(c).unwrap();
            assert_eq!(mark.pos.line, c as usize);
            assert_eq!(mark.pos.col, c as usize);
            assert_eq!(mark.buffer_id, 1);
            assert!(mark.global);
        }
        assert_eq!(global.list().len(), 26);
    }

    #[test]
    fn test_global_mark_overwrite() {
        let mut global = GlobalMarkManager::new();
        global.set('A', 1, 1, 1).unwrap();
        global.set('A', 2, 99, 42).unwrap();
        let mark = global.get('A').unwrap();
        assert_eq!(mark.buffer_id, 2);
        assert_eq!(mark.pos.line, 99);
        assert_eq!(mark.pos.col, 42);
    }

    #[test]
    fn test_global_mark_get_invalid_returns_none() {
        let global = GlobalMarkManager::new();
        assert!(global.get('a').is_none());
        assert!(global.get('1').is_none());
    }

    #[test]
    fn test_global_mark_remove() {
        let mut global = GlobalMarkManager::new();
        global.set('A', 1, 10, 5).unwrap();
        let removed = global.remove('A').unwrap();
        assert_eq!(removed.pos.line, 10);
        assert!(global.get('A').is_none());
        assert!(global.remove('A').is_none());
    }

    #[test]
    fn test_global_mark_remove_invalid_returns_none() {
        let mut global = GlobalMarkManager::new();
        assert!(global.remove('a').is_none());
        assert!(global.remove('1').is_none());
    }

    #[test]
    fn test_global_mark_list_empty() {
        let global = GlobalMarkManager::new();
        assert!(global.list().is_empty());
    }

    #[test]
    fn test_global_mark_shift_after_zero_delta() {
        let mut global = GlobalMarkManager::new();
        global.set('A', 1, 5, 0).unwrap();
        global.shift_after(1, 0, 0);
        assert_eq!(global.get('A').unwrap().pos.line, 5);
    }

    #[test]
    fn test_global_mark_shift_after_other_buffer_unchanged() {
        let mut global = GlobalMarkManager::new();
        global.set('A', 1, 10, 0).unwrap();
        global.set('B', 2, 10, 0).unwrap();
        global.shift_after(1, 5, 5);
        assert_eq!(global.get('A').unwrap().pos.line, 15);
        assert_eq!(global.get('B').unwrap().pos.line, 10);
    }

    #[test]
    fn test_global_mark_shift_after_clamps_to_line() {
        let mut global = GlobalMarkManager::new();
        global.set('A', 1, 10, 0).unwrap();
        global.shift_after(1, 10, -5);
        assert_eq!(global.get('A').unwrap().pos.line, 10);
    }

    #[test]
    fn test_global_mark_shift_after_min_isize() {
        let mut global = GlobalMarkManager::new();
        global.set('A', 1, 100, 0).unwrap();
        global.shift_after(1, 10, isize::MIN);
        assert_eq!(global.get('A').unwrap().pos.line, 10);
    }

    #[test]
    fn test_global_mark_update_position_error() {
        let mut global = GlobalMarkManager::new();
        assert!(matches!(
            global.update_position('A', 1, 1),
            Err(MarkError::MarkNotFound('A'))
        ));
    }

    quickcheck! {
        fn prop_global_set_get_roundtrip(name: char, buffer_id: u64, line: usize, col: usize) -> bool {
            if !is_valid_global_mark(name) {
                return true;
            }
            let mut global = GlobalMarkManager::new();
            global.set(name, buffer_id, line, col).unwrap();
            global.get(name).copied() == Some(Mark {
                buffer_id,
                pos: MarkPosition { line, col },
                global: true,
            })
        }

        fn prop_global_set_invalid_returns_err(name: char) -> bool {
            if is_valid_global_mark(name) {
                return true;
            }
            let mut global = GlobalMarkManager::new();
            matches!(global.set(name, 1, 0, 0), Err(MarkError::InvalidMarkName(n)) if n == name)
        }

        fn prop_global_shift_after_only_target_buffer(buffer_id: u64, other_id: u64, line: usize, delta: u16) -> bool {
            if buffer_id == other_id {
                return true;
            }
            let delta = delta as usize;
            let mut global = GlobalMarkManager::new();
            global.set('A', buffer_id, line, 0).unwrap();
            global.set('B', other_id, line, 0).unwrap();
            global.shift_after(buffer_id, line, delta as isize);
            global.get('A').map(|m| m.pos.line) == Some(line.saturating_add(delta))
                && global.get('B').map(|m| m.pos.line) == Some(line)
        }

        fn prop_global_remove_buffer_clears_target(buffer_id: u64) -> bool {
            let other_id = buffer_id.wrapping_add(1);
            let mut global = GlobalMarkManager::new();
            global.set('A', buffer_id, 1, 0).unwrap();
            global.set('B', other_id, 1, 0).unwrap();
            global.remove_buffer(buffer_id);
            global.get('A').is_none() && global.get('B').is_some()
        }
    }
}
