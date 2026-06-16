//! Style, color, and highlighting types.
//!
//! Implementation is split into focused submodules:
//!
//! - [`color`](self::color) — color values.
//! - [`attributes`](self::attributes) — terminal cell attribute flags.
//! - [`cell`](self::cell) — a single terminal cell.
//! - [`highlight`](self::highlight) — highlight groups.

pub mod attributes;
pub mod cell;
pub mod color;
pub mod highlight;

pub use attributes::CellAttributes;
pub use cell::Cell;
pub use color::Color;
pub use highlight::HighlightGroup;
