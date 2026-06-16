//! Buffer-local special (auto-set) marks.

use std::collections::HashMap;

use crate::types::{Mark, MarkPosition};

/// Manager for buffer-local special marks such as last insert position (`^`),
/// last change position (`.`), visual selection (`<`, `>`), and yank/change
/// ranges (`[`, `]`).
pub struct SpecialMarkManager {
    marks: HashMap<u64, SpecialMarkSet>,
}

impl Default for SpecialMarkManager {
    fn default() -> Self {
        Self::new()
    }
}

#[derive(Clone, Copy, Debug, Default)]
struct SpecialMarkSet {
    last_insert: Option<MarkPosition>,
    last_change: Option<MarkPosition>,
    last_jump: Option<MarkPosition>,
    last_visual_start: Option<MarkPosition>,
    last_visual_end: Option<MarkPosition>,
    last_select_start: Option<MarkPosition>,
    last_select_end: Option<MarkPosition>,
    last_yank_start: Option<MarkPosition>,
    last_yank_end: Option<MarkPosition>,
    last_change_start: Option<MarkPosition>,
    last_change_end: Option<MarkPosition>,
    sentence_start: Option<MarkPosition>,
    sentence_end: Option<MarkPosition>,
    paragraph_start: Option<MarkPosition>,
    paragraph_end: Option<MarkPosition>,
}

impl SpecialMarkManager {
    pub fn new() -> Self {
        Self {
            marks: HashMap::new(),
        }
    }

    fn get_or_create(&mut self, buffer_id: u64) -> &mut SpecialMarkSet {
        self.marks.entry(buffer_id).or_default()
    }

    pub fn set(&mut self, name: char, buffer_id: u64, pos: MarkPosition) {
        let set = self.get_or_create(buffer_id);
        match name {
            '^' => set.last_insert = Some(pos),
            '.' => set.last_change = Some(pos),
            '`' => set.last_jump = Some(pos),
            '<' => set.last_visual_start = Some(pos),
            '>' => set.last_visual_end = Some(pos),
            '[' => set.last_yank_start = Some(pos),
            ']' => set.last_yank_end = Some(pos),
            '(' => set.sentence_start = Some(pos),
            ')' => set.sentence_end = Some(pos),
            '{' => set.paragraph_start = Some(pos),
            '}' => set.paragraph_end = Some(pos),
            _ => {}
        }
    }

    pub fn get(&self, name: char, buffer_id: u64) -> Option<Mark> {
        let set = self.marks.get(&buffer_id)?;
        let pos = match name {
            '^' => set.last_insert,
            '.' => set.last_change,
            '`' => set.last_jump,
            '<' => set.last_visual_start,
            '>' => set.last_visual_end,
            '[' => set.last_yank_start.or(set.last_change_start),
            ']' => set.last_yank_end.or(set.last_change_end),
            '(' => set.sentence_start,
            ')' => set.sentence_end,
            '{' => set.paragraph_start,
            '}' => set.paragraph_end,
            _ => None,
        }?;
        Some(Mark {
            buffer_id,
            pos,
            global: false,
        })
    }

    pub fn remove(&mut self, name: char, buffer_id: u64) -> Option<MarkPosition> {
        let set = self.marks.get_mut(&buffer_id)?;
        let cleared = match name {
            '^' => set.last_insert.take(),
            '.' => set.last_change.take(),
            '`' => set.last_jump.take(),
            '<' => set.last_visual_start.take(),
            '>' => set.last_visual_end.take(),
            '[' => {
                // `[` is reported as yank start when present, otherwise change start.
                // Removing it must clear both sources so the mark is fully unset.
                let yank = set.last_yank_start.take();
                let change = set.last_change_start.take();
                yank.or(change)
            }
            ']' => {
                let yank = set.last_yank_end.take();
                let change = set.last_change_end.take();
                yank.or(change)
            }
            '(' => set.sentence_start.take(),
            ')' => set.sentence_end.take(),
            '{' => set.paragraph_start.take(),
            '}' => set.paragraph_end.take(),
            _ => None,
        };
        if set.is_empty() {
            self.marks.remove(&buffer_id);
        }
        cleared
    }

    pub fn remove_buffer(&mut self, buffer_id: u64) {
        self.marks.remove(&buffer_id);
    }

    pub fn shift_after(&mut self, buffer_id: u64, line: usize, delta: isize) {
        if let Some(set) = self.marks.get_mut(&buffer_id) {
            set.shift_after(line, delta);
        }
    }

    pub fn set_last_insert(&mut self, buffer_id: u64, pos: MarkPosition) {
        self.get_or_create(buffer_id).last_insert = Some(pos);
    }

    pub fn set_last_change(&mut self, buffer_id: u64, pos: MarkPosition) {
        self.get_or_create(buffer_id).last_change = Some(pos);
    }

    pub fn set_last_jump(&mut self, buffer_id: u64, pos: MarkPosition) {
        self.get_or_create(buffer_id).last_jump = Some(pos);
    }

    pub fn set_last_visual(&mut self, buffer_id: u64, start: MarkPosition, end: MarkPosition) {
        let set = self.get_or_create(buffer_id);
        set.last_visual_start = Some(start);
        set.last_visual_end = Some(end);
    }

    pub fn set_last_yank(&mut self, buffer_id: u64, start: MarkPosition, end: MarkPosition) {
        let set = self.get_or_create(buffer_id);
        set.last_yank_start = Some(start);
        set.last_yank_end = Some(end);
    }

    pub fn set_last_change_range(
        &mut self,
        buffer_id: u64,
        start: MarkPosition,
        end: MarkPosition,
    ) {
        let set = self.get_or_create(buffer_id);
        set.last_change_start = Some(start);
        set.last_change_end = Some(end);
    }
}

impl SpecialMarkSet {
    fn shift_after(&mut self, line: usize, delta: isize) {
        Self::shift_opt(&mut self.last_insert, line, delta);
        Self::shift_opt(&mut self.last_change, line, delta);
        Self::shift_opt(&mut self.last_jump, line, delta);
        Self::shift_opt(&mut self.last_visual_start, line, delta);
        Self::shift_opt(&mut self.last_visual_end, line, delta);
        Self::shift_opt(&mut self.last_select_start, line, delta);
        Self::shift_opt(&mut self.last_select_end, line, delta);
        Self::shift_opt(&mut self.last_yank_start, line, delta);
        Self::shift_opt(&mut self.last_yank_end, line, delta);
        Self::shift_opt(&mut self.last_change_start, line, delta);
        Self::shift_opt(&mut self.last_change_end, line, delta);
        Self::shift_opt(&mut self.sentence_start, line, delta);
        Self::shift_opt(&mut self.sentence_end, line, delta);
        Self::shift_opt(&mut self.paragraph_start, line, delta);
        Self::shift_opt(&mut self.paragraph_end, line, delta);
    }

    fn shift_opt(pos: &mut Option<MarkPosition>, line: usize, delta: isize) {
        if let Some(p) = pos.as_mut() {
            if delta > 0 && p.line >= line {
                p.line = p.line.saturating_add(delta as usize);
            } else if delta < 0 {
                let abs = delta
                    .checked_abs()
                    .map(|d| d as usize)
                    .unwrap_or(usize::MAX);
                if p.line >= line {
                    p.line = p.line.saturating_sub(abs).max(line);
                }
            }
        }
    }

    fn is_empty(&self) -> bool {
        self.last_insert.is_none()
            && self.last_change.is_none()
            && self.last_jump.is_none()
            && self.last_visual_start.is_none()
            && self.last_visual_end.is_none()
            && self.last_select_start.is_none()
            && self.last_select_end.is_none()
            && self.last_yank_start.is_none()
            && self.last_yank_end.is_none()
            && self.last_change_start.is_none()
            && self.last_change_end.is_none()
            && self.sentence_start.is_none()
            && self.sentence_end.is_none()
            && self.paragraph_start.is_none()
            && self.paragraph_end.is_none()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use quickcheck::quickcheck;

    const SPECIAL_MARKS: [char; 11] = ['^', '.', '`', '<', '>', '[', ']', '(', ')', '{', '}'];

    #[test]
    fn test_special_mark_set_get_roundtrip() {
        let mut special = SpecialMarkManager::new();
        for (i, &c) in SPECIAL_MARKS.iter().enumerate() {
            let pos = MarkPosition { line: i, col: i };
            special.set(c, 1, pos);
            assert_eq!(special.get(c, 1).unwrap().pos, pos);
        }
    }

    #[test]
    fn test_special_mark_scoped_to_buffer() {
        let mut special = SpecialMarkManager::new();
        special.set('^', 1, MarkPosition { line: 5, col: 0 });
        assert!(special.get('^', 1).is_some());
        assert!(special.get('^', 2).is_none());
    }

    #[test]
    fn test_special_mark_remove() {
        let mut special = SpecialMarkManager::new();
        special.set('^', 1, MarkPosition { line: 5, col: 0 });
        let removed = special.remove('^', 1).unwrap();
        assert_eq!(removed.line, 5);
        assert!(special.get('^', 1).is_none());
        assert!(special.remove('^', 1).is_none());
    }

    #[test]
    fn test_special_mark_remove_unknown_buffer() {
        let mut special = SpecialMarkManager::new();
        assert!(special.remove('^', 1).is_none());
    }

    #[test]
    fn test_special_mark_remove_unknown_name() {
        let mut special = SpecialMarkManager::new();
        special.set('^', 1, MarkPosition { line: 5, col: 0 });
        assert!(special.remove('a', 1).is_none());
    }

    #[test]
    fn test_special_mark_bracket_yank_precedence() {
        let mut special = SpecialMarkManager::new();
        special.set_last_yank(
            1,
            MarkPosition { line: 2, col: 0 },
            MarkPosition { line: 3, col: 5 },
        );
        special.set_last_change_range(
            1,
            MarkPosition { line: 4, col: 0 },
            MarkPosition { line: 6, col: 5 },
        );
        assert_eq!(special.get('[', 1).unwrap().pos.line, 2);
        assert_eq!(special.get(']', 1).unwrap().pos.line, 3);
    }

    #[test]
    fn test_special_mark_bracket_change_fallback() {
        let mut special = SpecialMarkManager::new();
        special.set_last_change_range(
            1,
            MarkPosition { line: 4, col: 0 },
            MarkPosition { line: 6, col: 5 },
        );
        assert_eq!(special.get('[', 1).unwrap().pos.line, 4);
        assert_eq!(special.get(']', 1).unwrap().pos.line, 6);
    }

    #[test]
    fn test_special_mark_bracket_remove_clears_both_sources() {
        let mut special = SpecialMarkManager::new();
        special.set_last_yank(
            1,
            MarkPosition { line: 2, col: 0 },
            MarkPosition { line: 3, col: 5 },
        );
        special.set_last_change_range(
            1,
            MarkPosition { line: 4, col: 0 },
            MarkPosition { line: 6, col: 5 },
        );
        let removed_start = special.remove('[', 1).unwrap();
        assert_eq!(removed_start.line, 2);
        assert!(
            special.get('[', 1).is_none(),
            "removing `[` should clear both yank and change sources"
        );

        let removed_end = special.remove(']', 1).unwrap();
        assert_eq!(removed_end.line, 3);
        assert!(
            special.get(']', 1).is_none(),
            "removing `]` should clear both yank and change sources"
        );
    }

    #[test]
    fn test_special_mark_remove_buffer() {
        let mut special = SpecialMarkManager::new();
        special.set('^', 1, MarkPosition { line: 5, col: 0 });
        special.set('.', 2, MarkPosition { line: 10, col: 0 });
        special.remove_buffer(1);
        assert!(special.get('^', 1).is_none());
        assert!(special.get('.', 2).is_some());
    }

    #[test]
    fn test_special_mark_shift_after_positive() {
        let mut special = SpecialMarkManager::new();
        special.set('^', 1, MarkPosition { line: 10, col: 0 });
        special.set('.', 1, MarkPosition { line: 5, col: 0 });
        special.shift_after(1, 5, 5);
        assert_eq!(special.get('^', 1).unwrap().pos.line, 15);
        // Marks at the shift line are shifted as well ("at or after").
        assert_eq!(special.get('.', 1).unwrap().pos.line, 10);
    }

    #[test]
    fn test_special_mark_shift_after_negative_clamp() {
        let mut special = SpecialMarkManager::new();
        special.set('^', 1, MarkPosition { line: 10, col: 0 });
        special.shift_after(1, 10, -5);
        assert_eq!(special.get('^', 1).unwrap().pos.line, 10);
    }

    #[test]
    fn test_special_mark_shift_after_min_isize() {
        let mut special = SpecialMarkManager::new();
        special.set('^', 1, MarkPosition { line: 100, col: 0 });
        special.shift_after(1, 10, isize::MIN);
        assert_eq!(special.get('^', 1).unwrap().pos.line, 10);
    }

    #[test]
    fn test_special_mark_set_last_helpers() {
        let mut special = SpecialMarkManager::new();
        special.set_last_insert(1, MarkPosition { line: 1, col: 2 });
        special.set_last_change(1, MarkPosition { line: 3, col: 4 });
        special.set_last_jump(1, MarkPosition { line: 5, col: 6 });
        special.set_last_visual(
            1,
            MarkPosition { line: 7, col: 0 },
            MarkPosition { line: 9, col: 0 },
        );
        special.set_last_yank(
            1,
            MarkPosition { line: 10, col: 0 },
            MarkPosition { line: 11, col: 0 },
        );
        special.set_last_change_range(
            1,
            MarkPosition { line: 12, col: 0 },
            MarkPosition { line: 13, col: 0 },
        );

        assert_eq!(special.get('^', 1).unwrap().pos.line, 1);
        assert_eq!(special.get('.', 1).unwrap().pos.line, 3);
        assert_eq!(special.get('`', 1).unwrap().pos.line, 5);
        assert_eq!(special.get('<', 1).unwrap().pos.line, 7);
        assert_eq!(special.get('>', 1).unwrap().pos.line, 9);
        assert_eq!(special.get('[', 1).unwrap().pos.line, 10);
        assert_eq!(special.get(']', 1).unwrap().pos.line, 11);
    }

    #[test]
    fn test_special_mark_set_empty_entry_removed() {
        let mut special = SpecialMarkManager::new();
        special.set('^', 1, MarkPosition { line: 5, col: 0 });
        assert!(special.marks.contains_key(&1));
        special.remove('^', 1);
        assert!(!special.marks.contains_key(&1));
    }

    quickcheck! {
        fn prop_special_set_get_roundtrip(name: char, buffer_id: u64, line: usize, col: usize) -> bool {
            if !crate::types::is_special_auto_mark(name) {
                return true;
            }
            let mut special = SpecialMarkManager::new();
            let pos = MarkPosition { line, col };
            special.set(name, buffer_id, pos);
            special.get(name, buffer_id).map(|m| m.pos) == Some(pos)
        }

        fn prop_special_remove_unsets(name: char, buffer_id: u64, line: usize, col: usize) -> bool {
            if !crate::types::is_special_auto_mark(name) {
                return true;
            }
            let mut special = SpecialMarkManager::new();
            special.set(name, buffer_id, MarkPosition { line, col });
            special.remove(name, buffer_id);
            special.get(name, buffer_id).is_none()
        }

        fn prop_special_shift_after_positive(line: usize, delta: u16) -> bool {
            let delta = delta as usize;
            let mut special = SpecialMarkManager::new();
            special.set('^', 1, MarkPosition { line, col: 0 });
            special.shift_after(1, line, delta as isize);
            special.get('^', 1).map(|m| m.pos.line) == Some(line.saturating_add(delta))
        }
    }
}
