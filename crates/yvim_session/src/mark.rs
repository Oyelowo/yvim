//! Serializable mark state.

use serde::{Deserialize, Serialize};

/// A saved mark.
#[derive(Serialize, Deserialize, Debug, Clone, PartialEq, Eq)]
pub struct MarkState {
    /// Mark name character.
    pub name: char,
    /// Buffer ID.
    pub buffer_id: u64,
    /// Line number (0-indexed).
    pub line: usize,
    /// Column (0-indexed).
    pub col: usize,
    /// Whether this is a global mark.
    pub global: bool,
}

impl From<&yvim_vim_marks::Mark> for MarkState {
    fn from(mark: &yvim_vim_marks::Mark) -> Self {
        Self {
            name: 'A', // default, caller should overwrite
            buffer_id: mark.buffer_id,
            line: mark.pos.line,
            col: mark.pos.col,
            global: mark.global,
        }
    }
}

impl MarkState {
    /// Apply this saved mark to a mark manager.
    pub fn apply_to(&self, manager: &mut yvim_vim_marks::MarkManager) {
        if self.global {
            manager
                .set(self.name, self.buffer_id, self.line, self.col)
                .ok();
        } else {
            manager
                .get_or_create_local(self.buffer_id)
                .set(self.name, self.line, self.col)
                .ok();
        }
    }
}

/// Collect all marks from a mark manager for the given buffer ids.
#[must_use]
pub fn collect_marks(manager: &yvim_vim_marks::MarkManager, buffer_ids: &[u64]) -> Vec<MarkState> {
    let mut marks = Vec::new();
    for &(name, mark) in &manager.list_global() {
        marks.push(MarkState {
            name,
            buffer_id: mark.buffer_id,
            line: mark.pos.line,
            col: mark.pos.col,
            global: true,
        });
    }
    for &buffer_id in buffer_ids {
        for (name, pos) in manager.list_local(buffer_id) {
            marks.push(MarkState {
                name,
                buffer_id,
                line: pos.line,
                col: pos.col,
                global: false,
            });
        }
    }
    marks
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_mark_roundtrip() {
        let mut manager = yvim_vim_marks::MarkManager::new();
        manager.set('A', 1, 5, 3).unwrap();
        manager.set('a', 1, 10, 2).unwrap();

        let states = collect_marks(&manager, &[1]);
        assert_eq!(states.len(), 2);

        let mut restored = yvim_vim_marks::MarkManager::new();
        for state in states {
            state.apply_to(&mut restored);
        }

        let global = restored.get('A', 1).unwrap();
        assert_eq!(global.pos.line, 5);
        assert_eq!(global.pos.col, 3);

        let local = restored.get('a', 1).unwrap();
        assert_eq!(local.pos.line, 10);
        assert_eq!(local.pos.col, 2);
    }

    #[test]
    fn test_collect_marks_filters_locals_by_buffer() {
        let mut manager = yvim_vim_marks::MarkManager::new();
        manager.set('A', 1, 1, 0).unwrap();
        manager.set('a', 1, 2, 0).unwrap();
        manager.set('b', 2, 3, 0).unwrap();

        let states = collect_marks(&manager, &[1]);
        assert_eq!(states.len(), 2); // global 'A' + local 'a' for buffer 1

        assert!(states.iter().any(|m| m.name == 'A' && m.global));
        assert!(states.iter().any(|m| m.name == 'a' && !m.global));
        assert!(!states.iter().any(|m| m.name == 'b'));

        let states_buffer_two_only = collect_marks(&manager, &[2]);
        assert_eq!(states_buffer_two_only.len(), 2); // global + local for buffer 2
        assert!(states_buffer_two_only.iter().any(|m| m.name == 'A'));
        assert!(states_buffer_two_only.iter().any(|m| m.name == 'b'));
        assert!(!states_buffer_two_only.iter().any(|m| m.name == 'a'));
    }

    #[test]
    fn test_mark_state_global_apply() {
        let mut manager = yvim_vim_marks::MarkManager::new();
        let state = MarkState {
            name: 'Z',
            buffer_id: 9,
            line: 42,
            col: 7,
            global: true,
        };
        state.apply_to(&mut manager);
        let mark = manager.get('Z', 9).unwrap();
        assert!(mark.global);
        assert_eq!(mark.pos.line, 42);
        assert_eq!(mark.pos.col, 7);
    }

    #[test]
    fn test_mark_state_local_apply() {
        let mut manager = yvim_vim_marks::MarkManager::new();
        let state = MarkState {
            name: 'z',
            buffer_id: 9,
            line: 42,
            col: 7,
            global: false,
        };
        state.apply_to(&mut manager);
        let mark = manager.get('z', 9).unwrap();
        assert!(!mark.global);
        assert_eq!(mark.pos.line, 42);
        assert_eq!(mark.pos.col, 7);
    }

    #[test]
    fn test_mark_state_serde_roundtrip() {
        fn prop(state: MarkState) -> bool {
            let json = serde_json::to_string(&state).unwrap();
            let restored: MarkState = serde_json::from_str(&json).unwrap();
            state == restored
        }
        quickcheck::quickcheck(prop as fn(MarkState) -> bool);
    }
}
