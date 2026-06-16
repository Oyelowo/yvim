//! `yvim_ui_menu` — Inline menu system with nested submenu support.

#![warn(missing_docs)]

mod error;
mod menu;
mod menu_item;

pub use error::Error;
pub use menu::{Menu, MenuResult};
pub use menu_item::{ActionId, ItemAction, MenuItem};
