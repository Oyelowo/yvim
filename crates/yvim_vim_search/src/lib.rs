//! yvim_vim_search — Vim search system (/ ? n N * # g* g#).

pub mod pattern;
pub mod state;
pub mod substitute;

pub use pattern::*;
pub use state::*;
pub use substitute::*;

#[cfg(test)]
mod tests;
