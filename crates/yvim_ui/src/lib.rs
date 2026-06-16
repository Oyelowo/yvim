//! yvim_ui — UI framework: windows, layouts, floats, grids.

mod layout;
mod manager;
mod tab;
mod window;

pub use layout::{LayoutNode, SplitDirection};
pub use manager::UIManager;
pub use tab::{Tabpage, TabpageId};
pub use window::{
    Anchor, BorderStyle, CursorPosition, FloatConfig, ViewState, Window, WindowId, WindowOptions,
};

#[cfg(test)]
mod tests;
