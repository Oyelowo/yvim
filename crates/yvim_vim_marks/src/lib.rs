//! Position and mark types for the Vim mark system.

mod global;
mod local;
mod manager;
mod special;
mod types;

pub use global::GlobalMarkManager;
pub use local::LocalMarkSet;
pub use manager::MarkManager;
pub use special::SpecialMarkManager;
pub use types::{Mark, MarkError, MarkPosition};

/// Read-only source of mark positions for a given buffer.
///
/// This trait abstracts over concrete mark storage so that motion code can be
/// tested with simple mock providers.
pub trait MarkProvider {
    /// Returns the mark named `name` visible from `buffer_id`, if any.
    fn get_mark(&self, name: char, buffer_id: u64) -> Option<Mark>;
}

impl MarkProvider for MarkManager {
    fn get_mark(&self, name: char, buffer_id: u64) -> Option<Mark> {
        self.get(name, buffer_id)
    }
}
