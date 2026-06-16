//! `yvim_process` — Process and job management for YVIM.
//!
//! Provides async process spawning, stdout/stderr capture, stdin feeding,
//! timeout handling, signal management, and zombie prevention.

#![warn(missing_docs)]

pub mod error;
pub mod manager;
pub mod process;
pub mod pty;
pub mod shell;

#[cfg(test)]
mod property_tests;

// Re-exports for convenience.
pub use error::ProcessError;
pub use manager::ProcessManager;
pub use process::Process;
pub use shell::{ShellOutput, run, run_with_timeout};
