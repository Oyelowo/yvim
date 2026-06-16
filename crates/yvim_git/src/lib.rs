//! `yvim_git` — Git repository introspection using the `git` CLI.
//!
//! All operations spawn the `git` process asynchronously and parse output.
//! No dependency on libgit2.

#![warn(missing_docs)]

mod branch;
mod command;
mod commit;
mod diff_hunk;
mod error;
mod remote;
mod repo;
mod stash;
mod status;

pub use branch::Branch;
pub use commit::Commit;
pub use diff_hunk::DiffHunk;
pub use error::Error;
pub use remote::Remote;
pub use repo::{BlameLine, FileStatus, Repo};
pub use stash::Stash;
pub use status::Status;

#[cfg(test)]
mod tests;
