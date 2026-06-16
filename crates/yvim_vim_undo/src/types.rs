//! Core types for the undo system.

/// Unique ID for an undo node.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct UndoNodeId(pub u64);

/// A single reversible change.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Change {
    Insert {
        pos: usize,
        text: String,
    },
    Delete {
        pos: usize,
        old_text: String,
    },
    Replace {
        pos: usize,
        old_text: String,
        new_text: String,
    },
    /// Compound change for batch operations (e.g., `ciw`).
    Compound(Vec<Change>),
}

impl Change {
    /// Reverse a change to undo it.
    pub fn reverse(&self) -> Change {
        match self {
            Change::Insert { pos, text } => Change::Delete {
                pos: *pos,
                old_text: text.clone(),
            },
            Change::Delete { pos, old_text } => Change::Insert {
                pos: *pos,
                text: old_text.clone(),
            },
            Change::Replace {
                pos,
                old_text,
                new_text,
            } => Change::Replace {
                pos: *pos,
                old_text: new_text.clone(),
                new_text: old_text.clone(),
            },
            Change::Compound(changes) => {
                Change::Compound(changes.iter().rev().map(|c| c.reverse()).collect())
            }
        }
    }

    /// Apply this change to a string (for testing).
    pub fn apply_to_string(&self, s: &mut String) {
        match self {
            Change::Insert { pos, text } => {
                let byte_pos = char_to_byte(s, *pos);
                s.insert_str(byte_pos, text);
            }
            Change::Delete { pos, old_text } => {
                let byte_pos = char_to_byte(s, *pos);
                s.drain(byte_pos..byte_pos + old_text.len());
            }
            Change::Replace {
                pos,
                old_text,
                new_text,
            } => {
                let byte_pos = char_to_byte(s, *pos);
                s.drain(byte_pos..byte_pos + old_text.len());
                s.insert_str(byte_pos, new_text);
            }
            Change::Compound(changes) => {
                for c in changes {
                    c.apply_to_string(s);
                }
            }
        }
    }
}

pub(crate) fn char_to_byte(s: &str, char_pos: usize) -> usize {
    s.char_indices()
        .nth(char_pos)
        .map(|(i, _)| i)
        .unwrap_or(s.len())
}

#[cfg(test)]
mod tests;
