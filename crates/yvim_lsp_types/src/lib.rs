//! yvim_lsp_types — LSP spec type definitions (subset for core functionality).

pub mod basic;
pub mod capabilities;
pub mod completion;
pub mod diagnostic;
pub mod hover;
pub mod rpc;
pub mod symbol;
pub mod workspace;

// Re-exports for convenience (keeps `use yvim_lsp_types::*` working).
pub use basic::*;
pub use capabilities::*;
pub use completion::*;
pub use diagnostic::*;
pub use hover::*;
pub use rpc::*;
pub use symbol::*;
pub use workspace::*;
