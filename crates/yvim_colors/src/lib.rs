//! A 256-color + truecolor theme system for terminal editors.
//!
//! Provides [`Color`] conversions, a [`Palette`] of terminal colors,
//! [`Theme`] definitions, and [`HighlightGroup`]/[`HighlightStyle`]
//! for mapping syntax elements to visual attributes.

#![warn(missing_docs)]

/// ANSI color constants.
pub mod ansi;
/// Built-in color themes.
pub mod builtin;
/// Color types and conversions.
pub mod color;
/// Error types.
pub mod error;
/// Highlight groups and styles.
pub mod highlight;
/// Theme loading from disk.
pub mod loader;
/// Terminal color palettes.
pub mod palette;
/// Theme definitions.
pub mod theme;

pub use ansi::{ANSI_16, CUBE_6};
pub use builtin::{
    catppuccin_mocha, default_dark, default_light, gruvbox_dark, gruvbox_light, nord, one_dark,
    solarized_dark, solarized_light,
};
pub use color::Color;
pub use error::ColorsError;
pub use highlight::{HighlightGroup, HighlightStyle};
pub use loader::{ThemeFile, ThemeLoader};
pub use palette::Palette;
pub use theme::Theme;
