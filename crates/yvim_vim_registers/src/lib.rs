//! yvim_vim_registers — Full Vim register system.
//!
//! Supports unnamed, numbered (0-9), named (a-z, A-Z append), read-only,
//! selection (*, +), black hole (_), expression (=), search pattern (/),
//! last command (:), last inserted text (.), current file (%), alternate file (#).

mod content;
mod expression;
mod manager;
mod named;
mod numbered;
mod special;
mod types;

pub use content::RegisterContent;
pub use manager::RegisterManager;
pub use types::{RegisterType, SpecialRegister};
