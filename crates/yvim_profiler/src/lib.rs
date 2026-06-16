//! yvim_profiler — Simple profiling utilities for yvim.
//!
//! Provides a [`Profiler`] struct with named timers that track
//! min / max / avg / count for each section.

#![warn(missing_docs)]

pub mod error;
pub mod memory;
pub mod timer;

pub use error::{Error, Result};
pub use memory::{MemoryProfiler, MemoryStats};
pub use timer::{Profiler, TimerStats};
