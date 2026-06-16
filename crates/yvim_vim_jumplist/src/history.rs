//! History storage and maintenance for a single jump list.

use crate::entry::Jump;

pub struct JumpHistory {
    jumps: Vec<Jump>,
    max_jumps: usize,
}

impl JumpHistory {
    pub fn new(max_jumps: usize) -> Self {
        Self {
            jumps: Vec::with_capacity(max_jumps),
            max_jumps,
        }
    }

    /// Push a jump. Returns the number of oldest entries dropped due to capacity.
    pub fn push(&mut self, jump: Jump) -> usize {
        // Don't push duplicate consecutive jumps to same position
        if let Some(last) = self.jumps.last()
            && last.buffer_id == jump.buffer_id
            && last.line == jump.line
            && last.col == jump.col
        {
            return 0;
        }

        self.jumps.push(jump);

        // Enforce max capacity: drop oldest
        if self.jumps.len() > self.max_jumps {
            let overflow = self.jumps.len() - self.max_jumps;
            self.jumps.drain(0..overflow);
            return overflow;
        }
        0
    }

    pub fn truncate_to(&mut self, index: usize) {
        self.jumps.truncate(index);
    }

    pub fn len(&self) -> usize {
        self.jumps.len()
    }

    pub fn is_empty(&self) -> bool {
        self.jumps.is_empty()
    }

    pub fn get(&self, index: usize) -> Option<&Jump> {
        self.jumps.get(index)
    }

    pub fn slice(&self) -> &[Jump] {
        &self.jumps
    }

    pub fn clear(&mut self) {
        self.jumps.clear();
    }

    pub fn remap_buffer(&mut self, old_id: u64, new_id: u64) {
        for jump in &mut self.jumps {
            if jump.buffer_id == old_id {
                jump.buffer_id = new_id;
            }
        }
    }

    /// Remove all jumps to a deleted buffer. Returns the number of jumps that
    /// were before each original index (for current-index recalculation).
    pub fn remove_buffer(&mut self, buffer_id: u64) -> Vec<bool> {
        let mut kept: Vec<bool> = Vec::with_capacity(self.jumps.len());
        self.jumps.retain(|jump| {
            let keep = jump.buffer_id != buffer_id;
            kept.push(keep);
            keep
        });
        kept
    }

    pub fn shift_lines(&mut self, buffer_id: u64, line: usize, delta: isize) {
        for jump in &mut self.jumps {
            if jump.buffer_id == buffer_id && jump.line >= line {
                if delta > 0 {
                    jump.line = jump.line.saturating_add(delta as usize);
                } else {
                    jump.line = jump.line.saturating_sub(delta.unsigned_abs());
                }
            }
        }
    }
}

#[cfg(test)]
mod tests;
