use crate::ansi::{ANSI_16, CUBE_6};
use crate::color::Color;

/// A 256-color terminal palette.
///
/// Contains 16 named ANSI colors, a 6×6×6 color cube (216 colors),
/// and 24 grayscale steps.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Palette {
    /// 16 standard terminal colors.
    pub named: [Color; 16],
    /// 216-color cube (6 levels per channel).
    pub color_cube: [Color; 216],
    /// 24 grayscale steps.
    pub grayscale: [Color; 24],
}

impl Palette {
    /// Create the default terminal palette.
    #[must_use]
    pub fn default_terminal() -> Self {
        Self::from_ansi(ANSI_16)
    }

    /// Create a palette from a custom set of 16 ANSI colors.
    ///
    /// The 6×6×6 color cube and grayscale ramp are taken from the default
    /// terminal palette.
    #[must_use]
    pub fn from_ansi(colors: [(u8, u8, u8); 16]) -> Self {
        let mut named = std::array::from_fn(|_| Color::Rgb(0, 0, 0));
        for (i, (r, g, b)) in colors.iter().enumerate() {
            named[i] = Color::Rgb(*r, *g, *b);
        }

        let mut color_cube = std::array::from_fn(|_| Color::Rgb(0, 0, 0));
        for (i, slot) in color_cube.iter_mut().enumerate() {
            let r = (i / 36) as u8;
            let g = ((i % 36) / 6) as u8;
            let b = (i % 6) as u8;
            *slot = Color::Rgb(CUBE_6[r as usize], CUBE_6[g as usize], CUBE_6[b as usize]);
        }

        let mut grayscale = std::array::from_fn(|_| Color::Rgb(0, 0, 0));
        for (i, slot) in grayscale.iter_mut().enumerate() {
            let v = (i as u8) * 10 + 8;
            *slot = Color::Rgb(v, v, v);
        }

        Self {
            named,
            color_cube,
            grayscale,
        }
    }

    /// Look up a color by its ANSI 256 index.
    pub fn get(&self, index: u8) -> Option<&Color> {
        match index {
            0..=15 => self.named.get(index as usize),
            16..=231 => self.color_cube.get((index - 16) as usize),
            232..=255 => self.grayscale.get((index - 232) as usize),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn palette_lookup() {
        let palette = Palette::default_terminal();
        assert_eq!(palette.get(0), Some(&Color::Rgb(0, 0, 0)));
        assert_eq!(palette.get(15), Some(&Color::Rgb(255, 255, 255)));
        assert!(palette.get(16).is_some());
        assert!(palette.get(255).is_some());
    }

    #[test]
    fn color_cube_size() {
        let palette = Palette::default_terminal();
        assert_eq!(palette.color_cube.len(), 216);
        assert_eq!(palette.grayscale.len(), 24);
    }
}
