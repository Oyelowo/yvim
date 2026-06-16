//! Unified mark manager combining local and global marks.

use std::collections::HashMap;

use crate::global::GlobalMarkManager;
use crate::local::LocalMarkSet;
use crate::special::SpecialMarkManager;
use crate::types::{
    Mark, MarkError, MarkPosition, is_special_auto_mark, is_valid_global_mark, is_valid_local_mark,
};

pub struct MarkManager {
    local: HashMap<u64, LocalMarkSet>,
    global: GlobalMarkManager,
    special: SpecialMarkManager,
}

impl Default for MarkManager {
    fn default() -> Self {
        Self::new()
    }
}

impl MarkManager {
    pub fn new() -> Self {
        Self {
            local: HashMap::new(),
            global: GlobalMarkManager::new(),
            special: SpecialMarkManager::new(),
        }
    }

    pub fn get_or_create_local(&mut self, buffer_id: u64) -> &mut LocalMarkSet {
        self.local
            .entry(buffer_id)
            .or_insert_with(|| LocalMarkSet::new(buffer_id))
    }

    pub fn set(
        &mut self,
        name: char,
        buffer_id: u64,
        line: usize,
        col: usize,
    ) -> Result<(), MarkError> {
        if is_special_auto_mark(name) {
            self.special
                .set(name, buffer_id, MarkPosition { line, col });
            return Ok(());
        }
        if is_valid_global_mark(name) {
            self.global.set(name, buffer_id, line, col)?;
        } else if is_valid_local_mark(name) {
            self.get_or_create_local(buffer_id).set(name, line, col)?;
        } else {
            return Err(MarkError::InvalidMarkName(name));
        }
        Ok(())
    }

    pub fn get(&self, name: char, current_buffer: u64) -> Option<Mark> {
        match name {
            '\'' => None, // line-motion prefix, not a mark
            '`' | '^' | '.' | '<' | '>' | '[' | ']' | '(' | ')' | '{' | '}' => {
                self.special.get(name, current_buffer)
            }
            _ => {
                if is_valid_global_mark(name) {
                    self.global.get(name).copied()
                } else {
                    self.local.get(&current_buffer)?.get(name).map(|&p| Mark {
                        buffer_id: current_buffer,
                        pos: p,
                        global: false,
                    })
                }
            }
        }
    }

    pub fn set_special(&mut self, name: char, buffer_id: u64, pos: MarkPosition) {
        self.special.set(name, buffer_id, pos);
    }

    pub fn remove(&mut self, name: char, buffer_id: u64) -> Option<Mark> {
        if is_special_auto_mark(name) {
            return self.special.remove(name, buffer_id).map(|pos| Mark {
                buffer_id,
                pos,
                global: false,
            });
        }
        if is_valid_global_mark(name) {
            self.global.remove(name)
        } else {
            let local = self.local.get_mut(&buffer_id)?;
            local.remove(name).map(|pos| Mark {
                buffer_id,
                pos,
                global: false,
            })
        }
    }

    pub fn remove_buffer(&mut self, buffer_id: u64) {
        self.local.remove(&buffer_id);
        self.global.remove_buffer(buffer_id);
        self.special.remove_buffer(buffer_id);
    }

    pub fn shift_after(&mut self, buffer_id: u64, line: usize, delta: isize) {
        if let Some(local) = self.local.get_mut(&buffer_id) {
            local.shift_after(line, delta);
        }
        self.global.shift_after(buffer_id, line, delta);
        self.special.shift_after(buffer_id, line, delta);
    }

    pub fn list_local(&self, buffer_id: u64) -> Vec<(char, MarkPosition)> {
        self.local
            .get(&buffer_id)
            .map(|l| l.list())
            .unwrap_or_default()
    }

    pub fn list_global(&self) -> Vec<(char, Mark)> {
        self.global.list()
    }

    pub fn set_last_insert(&mut self, buffer_id: u64, pos: MarkPosition) {
        self.special.set_last_insert(buffer_id, pos);
    }

    pub fn set_last_change(&mut self, buffer_id: u64, pos: MarkPosition) {
        self.special.set_last_change(buffer_id, pos);
    }

    pub fn set_last_jump(&mut self, buffer_id: u64, pos: MarkPosition) {
        self.special.set_last_jump(buffer_id, pos);
    }

    pub fn set_last_visual(&mut self, buffer_id: u64, start: MarkPosition, end: MarkPosition) {
        self.special.set_last_visual(buffer_id, start, end);
    }

    pub fn set_last_yank(&mut self, buffer_id: u64, start: MarkPosition, end: MarkPosition) {
        self.special.set_last_yank(buffer_id, start, end);
    }

    pub fn set_last_change_range(
        &mut self,
        buffer_id: u64,
        start: MarkPosition,
        end: MarkPosition,
    ) {
        self.special.set_last_change_range(buffer_id, start, end);
    }
}

#[cfg(test)]
mod tests;
