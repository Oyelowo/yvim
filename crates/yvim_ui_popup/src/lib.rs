//! `yvim_ui_popup` — Floating popup windows with border drawing, scrolling,
//! and key handling.

#![warn(missing_docs)]

mod border_style;
mod error;
mod popup;
mod rendered_line;

pub use border_style::BorderStyle;
pub use error::Error;
pub use popup::{Popup, PopupAction, PopupPosition, PopupSize};
pub use rendered_line::RenderedLine;
