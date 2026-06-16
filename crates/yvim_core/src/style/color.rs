//! Color values.

use serde::{Deserialize, Serialize};

/// A color value.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum Color {
    /// Use the terminal / UI default.
    #[default]
    Default,
    /// 24-bit true color.
    Rgb(u8, u8, u8),
    /// Palette index (0–255).
    Indexed(u8),
}

impl Color {
    /// Black.
    pub const BLACK: Self = Self::Rgb(0, 0, 0);
    /// White.
    pub const WHITE: Self = Self::Rgb(255, 255, 255);
    /// Red.
    pub const RED: Self = Self::Rgb(255, 0, 0);
    /// Green.
    pub const GREEN: Self = Self::Rgb(0, 255, 0);
    /// Blue.
    pub const BLUE: Self = Self::Rgb(0, 0, 255);
    /// Yellow.
    pub const YELLOW: Self = Self::Rgb(255, 255, 0);
    /// Cyan.
    pub const CYAN: Self = Self::Rgb(0, 255, 255);
    /// Magenta.
    pub const MAGENTA: Self = Self::Rgb(255, 0, 255);
    /// Gray.
    pub const GRAY: Self = Self::Rgb(128, 128, 128);
    /// Dark gray.
    pub const DARK_GRAY: Self = Self::Rgb(64, 64, 64);
    /// Light gray.
    pub const LIGHT_GRAY: Self = Self::Rgb(192, 192, 192);
    /// Orange.
    pub const ORANGE: Self = Self::Rgb(255, 165, 0);
}
