//! `yvim_git_signs` — Gutter sign integration with `yvim_git`.
//!
//! Computes per-buffer git signs by diffing HEAD against the working tree.

#![warn(missing_docs)]

mod diff;
mod error;
mod sign;
mod state;

pub use diff::{SignHunk, hunks_to_signs, status_to_signs};
pub use error::Error;
pub use sign::{GitSign, SignType};
pub use state::GitSignsState;
