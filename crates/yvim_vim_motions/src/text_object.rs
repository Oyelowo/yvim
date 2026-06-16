//! Vim text objects.

pub mod bracket;
pub mod line;
pub mod quote;
pub mod sentence;
pub mod tag;
pub mod word;

pub use bracket::*;
pub use line::*;
pub use quote::*;
pub use sentence::*;
pub use tag::*;
pub use word::*;
