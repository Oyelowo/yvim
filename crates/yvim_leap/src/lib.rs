//! yvim_leap — Leap/flit/hop-style 2-character motion plugin.
//!
//! Provides fast bi-gram navigation: the user presses a trigger (e.g. `s`),
//! types two target characters, and the cursor jumps to the nearest occurrence
//! in the chosen direction.

#![warn(missing_docs)]

pub mod leap;
pub mod search;
pub mod state;

pub use leap::Leap;
pub use search::find_bigram;
pub use state::{LeapDirection, LeapResult, LeapState};
