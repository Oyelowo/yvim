//! Local mark set for a single buffer.

use std::collections::HashMap;

use crate::types::{MarkError, MarkPosition, is_valid_local_mark};

pub struct LocalMarkSet {
    marks: HashMap<char, MarkPosition>,
    #[allow(dead_code)] // retained for future buffer-aware mark operations
    buffer_id: u64,
}

impl LocalMarkSet {
    pub fn new(buffer_id: u64) -> Self {
        Self {
            marks: HashMap::new(),
            buffer_id,
        }
    }

    pub fn set(&mut self, name: char, line: usize, col: usize) -> Result<(), MarkError> {
        if !is_valid_local_mark(name) {
            return Err(MarkError::InvalidMarkName(name));
        }
        self.marks.insert(name, MarkPosition { line, col });
        Ok(())
    }

    pub fn get(&self, name: char) -> Option<&MarkPosition> {
        self.marks.get(&name)
    }

    pub fn remove(&mut self, name: char) -> Option<MarkPosition> {
        self.marks.remove(&name)
    }

    pub fn list(&self) -> Vec<(char, MarkPosition)> {
        let mut v: Vec<_> = self.marks.iter().map(|(&k, &v)| (k, v)).collect();
        v.sort_by_key(|&(k, _)| k);
        v
    }

    pub fn shift_after(&mut self, line: usize, delta: isize) {
        for pos in self.marks.values_mut() {
            if delta > 0 && pos.line >= line {
                pos.line = pos.line.saturating_add(delta as usize);
            } else if delta < 0 {
                let abs = delta
                    .checked_abs()
                    .map(|d| d as usize)
                    .unwrap_or(usize::MAX);
                if pos.line >= line {
                    pos.line = pos.line.saturating_sub(abs).max(line);
                }
            }
        }
    }

    pub fn shift_cols_after(&mut self, line: usize, col: usize, delta: isize) {
        for pos in self.marks.values_mut() {
            if pos.line == line && pos.col >= col {
                if delta > 0 {
                    pos.col = pos.col.saturating_add(delta as usize);
                } else {
                    let abs = delta
                        .checked_abs()
                        .map(|d| d as usize)
                        .unwrap_or(usize::MAX);
                    pos.col = pos.col.saturating_sub(abs);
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
    fn test_local_mark() {
        let mut local = LocalMarkSet::new(1);
        local.set('a', 10, 5).unwrap();
        let m = local.get('a').unwrap();
        assert_eq!(m.line, 10);
        assert_eq!(m.col, 5);
    }

    #[test]
    fn test_invalid_local_mark_name() {
        let mut local = LocalMarkSet::new(1);
        assert!(local.set('A', 10, 5).is_err());
        assert!(local.set('1', 10, 5).is_err());
    }

    #[test]
    fn test_local_mark_shift_after() {
        let mut local = LocalMarkSet::new(1);
        local.set('a', 5, 0).unwrap();
        local.set('b', 10, 0).unwrap();
        local.shift_after(7, 2);
        assert_eq!(local.get('a').unwrap().line, 5);
        assert_eq!(local.get('b').unwrap().line, 12);
    }

    #[test]
    fn test_local_mark_shift_after_negative() {
        let mut local = LocalMarkSet::new(1);
        local.set('a', 5, 0).unwrap();
        local.set('b', 10, 0).unwrap();
        local.shift_after(7, -2);
        assert_eq!(local.get('a').unwrap().line, 5);
        assert_eq!(local.get('b').unwrap().line, 8);
    }

    #[test]
    fn test_local_mark_shift_cols_after() {
        let mut local = LocalMarkSet::new(1);
        local.set('a', 5, 3).unwrap();
        local.set('b', 5, 10).unwrap();
        local.shift_cols_after(5, 5, 2);
        assert_eq!(local.get('a').unwrap().col, 3);
        assert_eq!(local.get('b').unwrap().col, 12);
    }

    #[test]
    fn test_local_mark_remove() {
        let mut local = LocalMarkSet::new(1);
        local.set('a', 10, 5).unwrap();
        assert!(local.remove('a').is_some());
        assert!(local.get('a').is_none());
    }

    #[test]
    fn test_local_mark_list_sorted() {
        let mut local = LocalMarkSet::new(1);
        local.set('c', 1, 0).unwrap();
        local.set('a', 2, 0).unwrap();
        local.set('b', 3, 0).unwrap();
        let list = local.list();
        assert_eq!(
            list,
            vec![
                ('a', MarkPosition { line: 2, col: 0 }),
                ('b', MarkPosition { line: 3, col: 0 }),
                ('c', MarkPosition { line: 1, col: 0 }),
            ]
        );
    }

    #[test]
    fn test_local_mark_all_valid_names() {
        let mut local = LocalMarkSet::new(1);
        for c in 'a'..='z' {
            local.set(c, c as usize, c as usize).unwrap();
            let pos = local.get(c).unwrap();
            assert_eq!(pos.line, c as usize);
            assert_eq!(pos.col, c as usize);
        }
        assert_eq!(local.list().len(), 26);
    }

    #[test]
    fn test_local_mark_overwrite() {
        let mut local = LocalMarkSet::new(1);
        local.set('a', 1, 1).unwrap();
        local.set('a', 99, 42).unwrap();
        let pos = local.get('a').unwrap();
        assert_eq!(pos.line, 99);
        assert_eq!(pos.col, 42);
    }

    #[test]
    fn test_local_mark_get_invalid_returns_none() {
        let local = LocalMarkSet::new(1);
        assert!(local.get('A').is_none());
        assert!(local.get('1').is_none());
    }

    #[test]
    fn test_local_mark_remove_invalid_returns_none() {
        let mut local = LocalMarkSet::new(1);
        assert!(local.remove('A').is_none());
        assert!(local.remove('1').is_none());
    }

    #[test]
    fn test_local_mark_remove_missing_returns_none() {
        let mut local = LocalMarkSet::new(1);
        assert!(local.remove('a').is_none());
    }

    #[test]
    fn test_local_mark_list_empty() {
        let local = LocalMarkSet::new(1);
        assert!(local.list().is_empty());
    }

    #[test]
    fn test_local_mark_shift_after_zero_delta() {
        let mut local = LocalMarkSet::new(1);
        local.set('a', 5, 0).unwrap();
        local.shift_after(0, 0);
        assert_eq!(local.get('a').unwrap().line, 5);
    }

    #[test]
    fn test_local_mark_shift_after_clamps_to_line() {
        let mut local = LocalMarkSet::new(1);
        local.set('a', 8, 0).unwrap();
        local.set('b', 9, 0).unwrap();
        local.shift_after(10, -5);
        // Both marks are before the shift line, so they remain unchanged.
        assert_eq!(local.get('a').unwrap().line, 8);
        assert_eq!(local.get('b').unwrap().line, 9);

        let mut local = LocalMarkSet::new(1);
        local.set('a', 10, 0).unwrap();
        local.set('b', 11, 0).unwrap();
        local.shift_after(10, -5);
        // Both marks collapse to the shift line.
        assert_eq!(local.get('a').unwrap().line, 10);
        assert_eq!(local.get('b').unwrap().line, 10);
    }

    #[test]
    fn test_local_mark_shift_after_min_isize() {
        let mut local = LocalMarkSet::new(1);
        local.set('a', 100, 0).unwrap();
        local.shift_after(10, isize::MIN);
        // A shift of isize::MIN is larger than any line count; clamp to line.
        assert_eq!(local.get('a').unwrap().line, 10);
    }

    #[test]
    fn test_local_mark_shift_cols_zero_delta() {
        let mut local = LocalMarkSet::new(1);
        local.set('a', 5, 5).unwrap();
        local.shift_cols_after(5, 0, 0);
        assert_eq!(local.get('a').unwrap().col, 5);
    }

    #[test]
    fn test_local_mark_shift_cols_only_affects_same_line() {
        let mut local = LocalMarkSet::new(1);
        local.set('a', 5, 10).unwrap();
        local.set('b', 6, 10).unwrap();
        local.shift_cols_after(5, 5, 3);
        assert_eq!(local.get('a').unwrap().col, 13);
        assert_eq!(local.get('b').unwrap().col, 10);
    }

    #[test]
    fn test_local_mark_shift_cols_negative_saturates() {
        let mut local = LocalMarkSet::new(1);
        local.set('a', 5, 3).unwrap();
        local.shift_cols_after(5, 0, -10);
        assert_eq!(local.get('a').unwrap().col, 0);
    }

    #[test]
    fn test_local_mark_shift_cols_min_isize() {
        let mut local = LocalMarkSet::new(1);
        local.set('a', 5, 100).unwrap();
        local.shift_cols_after(5, 0, isize::MIN);
        assert_eq!(local.get('a').unwrap().col, 0);
    }

    quickcheck! {
        fn prop_local_set_get_roundtrip(name: char, line: usize, col: usize) -> bool {
            if !is_valid_local_mark(name) {
                return true;
            }
            let mut local = LocalMarkSet::new(1);
            local.set(name, line, col).unwrap();
            local.get(name).map(|p| *p) == Some(MarkPosition { line, col })
        }

        fn prop_local_set_invalid_returns_err(name: char) -> bool {
            if is_valid_local_mark(name) {
                return true;
            }
            let mut local = LocalMarkSet::new(1);
            matches!(local.set(name, 0, 0), Err(MarkError::InvalidMarkName(n)) if n == name)
        }

        fn prop_local_shift_after_preserves_before_line(line: usize, delta: isize) -> bool {
            if line == 0 {
                // No line exists before 0.
                return true;
            }
            let mut local = LocalMarkSet::new(1);
            local.set('a', line - 1, 0).unwrap();
            local.shift_after(line, delta);
            local.get('a').map(|p| p.line) == Some(line - 1)
        }

        fn prop_local_shift_after_positive(line: usize, delta: u16) -> bool {
            let delta = delta as usize;
            if delta == 0 {
                return true;
            }
            let mut local = LocalMarkSet::new(1);
            local.set('a', line, 0).unwrap();
            local.shift_after(line, delta as isize);
            local.get('a').map(|p| p.line) == Some(line.saturating_add(delta))
        }
    }
}
