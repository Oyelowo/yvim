//! Serializable jumplist state.

use serde::{Deserialize, Serialize};

/// A saved jumplist for a window.
#[derive(Serialize, Deserialize, Debug, Clone, PartialEq, Eq)]
pub struct JumplistState {
    /// Window ID.
    pub window_id: u64,
    /// Jump entries.
    pub jumps: Vec<JumpState>,
    /// Current index into `jumps`.
    pub current: usize,
}

/// A single jump entry.
#[derive(Serialize, Deserialize, Debug, Clone, Copy, PartialEq, Eq)]
pub struct JumpState {
    /// Buffer ID.
    pub buffer_id: u64,
    /// Line number.
    pub line: usize,
    /// Column.
    pub col: usize,
}

impl From<&yvim_vim_jumplist::Jump> for JumpState {
    fn from(jump: &yvim_vim_jumplist::Jump) -> Self {
        Self {
            buffer_id: jump.buffer_id,
            line: jump.line,
            col: jump.col,
        }
    }
}

impl JumplistState {
    /// Build a saved jumplist state from a window id and its jumplist.
    #[must_use]
    pub fn new(window_id: u64, list: &yvim_vim_jumplist::Jumplist) -> Self {
        Self {
            window_id,
            jumps: list.jumps().iter().map(JumpState::from).collect(),
            current: list.current_index(),
        }
    }

    /// Apply this saved state to a jumplist manager, creating/updating the
    /// list for [`Self::window_id`].
    pub fn apply_to(&self, manager: &mut yvim_vim_jumplist::JumplistManager) {
        let list = manager.get_or_create(self.window_id);
        list.clear();
        for jump in &self.jumps {
            list.push(yvim_vim_jumplist::Jump {
                buffer_id: jump.buffer_id,
                line: jump.line,
                col: jump.col,
            });
        }
        let len = list.len();
        let target = self.current.min(len);
        if target < len {
            let back = len - target;
            list.backward(back);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_jumplist_roundtrip() {
        let mut manager = yvim_vim_jumplist::JumplistManager::new();
        let list = manager.get_or_create(1);
        list.push(yvim_vim_jumplist::Jump {
            buffer_id: 10,
            line: 1,
            col: 5,
        });
        list.push(yvim_vim_jumplist::Jump {
            buffer_id: 10,
            line: 3,
            col: 0,
        });

        let state = JumplistState::new(1, list);
        let mut restored = yvim_vim_jumplist::JumplistManager::new();
        state.apply_to(&mut restored);

        let restored_list = restored.get(1).unwrap();
        assert_eq!(restored_list.len(), 2);
        assert_eq!(restored_list.current_index(), 2);
        assert_eq!(restored_list.current().unwrap().line, 3);
    }

    #[test]
    fn test_jumplist_empty() {
        let mut manager = yvim_vim_jumplist::JumplistManager::new();
        let list = manager.get_or_create(7);
        let state = JumplistState::new(7, list);
        assert!(state.jumps.is_empty());
        assert_eq!(state.current, 0);

        let mut restored = yvim_vim_jumplist::JumplistManager::new();
        state.apply_to(&mut restored);
        assert_eq!(restored.get(7).unwrap().len(), 0);
    }

    #[test]
    fn test_jumplist_current_clamped() {
        let mut manager = yvim_vim_jumplist::JumplistManager::new();
        let list = manager.get_or_create(2);
        list.push(yvim_vim_jumplist::Jump {
            buffer_id: 1,
            line: 0,
            col: 0,
        });

        let mut state = JumplistState::new(2, list);
        state.current = 100;

        let mut restored = yvim_vim_jumplist::JumplistManager::new();
        state.apply_to(&mut restored);
        let restored_list = restored.get(2).unwrap();
        assert_eq!(restored_list.current_index(), 1);
    }

    #[test]
    fn test_jumplist_apply_replaces_existing() {
        let mut manager = yvim_vim_jumplist::JumplistManager::new();
        let list = manager.get_or_create(3);
        list.push(yvim_vim_jumplist::Jump {
            buffer_id: 1,
            line: 0,
            col: 0,
        });

        let state = JumplistState::new(3, list);

        let mut restored = yvim_vim_jumplist::JumplistManager::new();
        restored.get_or_create(3).push(yvim_vim_jumplist::Jump {
            buffer_id: 99,
            line: 99,
            col: 99,
        });
        state.apply_to(&mut restored);

        let restored_list = restored.get(3).unwrap();
        assert_eq!(restored_list.len(), 1);
        assert_eq!(restored_list.current().unwrap().buffer_id, 1);
    }

    #[test]
    fn test_jumplist_state_serde_roundtrip() {
        fn prop(state: JumplistState) -> bool {
            let json = serde_json::to_string(&state).unwrap();
            let restored: JumplistState = serde_json::from_str(&json).unwrap();
            state == restored
        }
        quickcheck::quickcheck(prop as fn(JumplistState) -> bool);
    }
}
