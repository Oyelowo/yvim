//! yvim_ui_render — Compositor that draws the full UI into a [`Grid`].

pub mod buffer_text;
pub mod chrome;
pub mod compositor;
pub mod context;
pub mod cursor;
pub mod overlays;
pub mod theme;
pub mod window;

pub use compositor::Compositor;
pub use context::RenderContext;

#[cfg(test)]
mod tests;
