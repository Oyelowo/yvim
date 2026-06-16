//! Immutable rope data structure for efficient text editing.
//!
//! Uses a B-tree variant with copy-on-write (`Arc<Node>`) for O(log n)
//! insert/delete/lookup operations.  Leaves are bounded in byte size and
//! merged/split to keep the tree shallow.

mod iterators;
mod node;
mod rope;
mod search;
mod slice;

#[cfg(test)]
mod tests;

pub use iterators::{BytesIter, CharsIter, ChunksIter, LinesIter};
pub use rope::Rope;
pub use slice::RopeSlice;
