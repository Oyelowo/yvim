use crate::ansi::{ANSI_16, CUBE_6};
use crate::error::ColorsError;
use serde::{Deserialize, Deserializer, Serialize, Serializer};
use std::fmt;

/// A color value supporting ANSI 256, RGB, and hex formats.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub enum Color {
    /// An ANSI 256-color index (0–255).
    Ansi(u8),
    /// 24-bit RGB color.
    Rgb(u8, u8, u8),
    /// Hex color string (`#RRGGBB` or `#RGB`).
    Hex(String),
}

impl Color {
    /// Convert any color to an RGB tuple.
    ///
    /// # Errors
    ///
    /// Returns [`ColorsError::InvalidHex`] for malformed hex strings.
    pub fn to_rgb(&self) -> Result<(u8, u8, u8), ColorsError> {
        match self {
            Color::Rgb(r, g, b) => Ok((*r, *g, *b)),
            Color::Hex(s) => hex_to_rgb(s),
            Color::Ansi(idx) => ansi_to_rgb(*idx),
        }
    }

    /// Convert any color to a 6-digit hex string (`#RRGGBB`).
    ///
    /// # Errors
    ///
    /// Propagates errors from [`Self::to_rgb`].
    pub fn to_hex(&self) -> Result<String, ColorsError> {
        let (r, g, b) = self.to_rgb()?;
        Ok(format!("#{:02x}{:02x}{:02x}", r, g, b))
    }

    /// Convert any color to the nearest ANSI 256-color index.
    ///
    /// # Errors
    ///
    /// Propagates errors from [`Self::to_rgb`].
    pub fn to_ansi(&self) -> Result<u8, ColorsError> {
        match self {
            Color::Ansi(idx) => Ok(*idx),
            Color::Rgb(r, g, b) => Ok(rgb_to_ansi(*r, *g, *b)),
            Color::Hex(s) => {
                let (r, g, b) = hex_to_rgb(s)?;
                Ok(rgb_to_ansi(r, g, b))
            }
        }
    }
}

impl fmt::Display for Color {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Color::Ansi(idx) => write!(f, "ansi({})", idx),
            Color::Rgb(r, g, b) => write!(f, "rgb({},{},{})", r, g, b),
            Color::Hex(s) => write!(f, "{}", s),
        }
    }
}

impl Serialize for Color {
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: Serializer,
    {
        serializer.serialize_str(&self.to_string())
    }
}

impl<'de> Deserialize<'de> for Color {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: Deserializer<'de>,
    {
        let s = String::deserialize(deserializer)?;
        parse_color(&s).map_err(serde::de::Error::custom)
    }
}

fn parse_color(s: &str) -> Result<Color, String> {
    let s = s.trim();

    if let Some(stripped) = s.strip_prefix("ansi(") {
        let inner = stripped
            .strip_suffix(')')
            .ok_or_else(|| format!("invalid ansi color: {s}"))?;
        let idx = inner
            .parse::<u8>()
            .map_err(|_| format!("invalid ansi color: {s}"))?;
        return Ok(Color::Ansi(idx));
    }

    if let Some(stripped) = s.strip_prefix("rgb(") {
        let inner = stripped
            .strip_suffix(')')
            .ok_or_else(|| format!("invalid rgb color: {s}"))?;
        let parts: Vec<&str> = inner.split(',').map(str::trim).collect();
        if parts.len() != 3 {
            return Err(format!("invalid rgb color: {s}"));
        }
        let r = parts[0]
            .parse::<u8>()
            .map_err(|_| format!("invalid rgb color: {s}"))?;
        let g = parts[1]
            .parse::<u8>()
            .map_err(|_| format!("invalid rgb color: {s}"))?;
        let b = parts[2]
            .parse::<u8>()
            .map_err(|_| format!("invalid rgb color: {s}"))?;
        return Ok(Color::Rgb(r, g, b));
    }

    // Treat as hex. Validate early so deserialization fails cleanly.
    let _ = hex_to_rgb(s).map_err(|_| format!("invalid hex color: {s}"))?;
    Ok(Color::Hex(s.to_string()))
}

fn hex_to_rgb(hex: &str) -> Result<(u8, u8, u8), ColorsError> {
    let hex = hex.trim_start_matches('#');
    match hex.len() {
        3 => {
            let r = u8::from_str_radix(&hex[0..1].repeat(2), 16)
                .map_err(|_| ColorsError::InvalidHex(hex.to_string()))?;
            let g = u8::from_str_radix(&hex[1..2].repeat(2), 16)
                .map_err(|_| ColorsError::InvalidHex(hex.to_string()))?;
            let b = u8::from_str_radix(&hex[2..3].repeat(2), 16)
                .map_err(|_| ColorsError::InvalidHex(hex.to_string()))?;
            Ok((r, g, b))
        }
        6 => {
            let r = u8::from_str_radix(&hex[0..2], 16)
                .map_err(|_| ColorsError::InvalidHex(hex.to_string()))?;
            let g = u8::from_str_radix(&hex[2..4], 16)
                .map_err(|_| ColorsError::InvalidHex(hex.to_string()))?;
            let b = u8::from_str_radix(&hex[4..6], 16)
                .map_err(|_| ColorsError::InvalidHex(hex.to_string()))?;
            Ok((r, g, b))
        }
        _ => Err(ColorsError::InvalidHex(hex.to_string())),
    }
}

fn ansi_to_rgb(index: u8) -> Result<(u8, u8, u8), ColorsError> {
    match index {
        0..=15 => Ok(ANSI_16[index as usize]),
        16..=231 => {
            let idx = index - 16;
            let r = idx / 36;
            let g = (idx % 36) / 6;
            let b = idx % 6;
            Ok((CUBE_6[r as usize], CUBE_6[g as usize], CUBE_6[b as usize]))
        }
        232..=255 => {
            let gray = (index - 232) * 10 + 8;
            Ok((gray, gray, gray))
        }
    }
}

fn rgb_to_ansi(r: u8, g: u8, b: u8) -> u8 {
    if r == g && g == b {
        if r < 8 {
            return 16;
        }
        if r > 248 {
            return 231;
        }
        return 232 + ((r - 8) / 10);
    }

    let r_idx = nearest_cube_index(r);
    let g_idx = nearest_cube_index(g);
    let b_idx = nearest_cube_index(b);
    16 + r_idx * 36 + g_idx * 6 + b_idx
}

fn nearest_cube_index(val: u8) -> u8 {
    CUBE_6
        .iter()
        .enumerate()
        .min_by_key(|(_, v)| v.abs_diff(val))
        .map(|(i, _)| i as u8)
        .unwrap_or(0)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rgb_roundtrip() {
        let color = Color::Rgb(128, 64, 32);
        assert_eq!(color.to_rgb().unwrap(), (128, 64, 32));
    }

    #[test]
    fn hex_to_rgb_short() {
        let color = Color::Hex("#f0a".to_string());
        assert_eq!(color.to_rgb().unwrap(), (255, 0, 170));
    }

    #[test]
    fn hex_to_rgb_long() {
        let color = Color::Hex("#ff00aa".to_string());
        assert_eq!(color.to_rgb().unwrap(), (255, 0, 170));
    }

    #[test]
    fn hex_roundtrip() {
        let color = Color::Rgb(18, 52, 86);
        assert_eq!(color.to_hex().unwrap(), "#123456");
    }

    #[test]
    fn ansi_to_rgb_basic() {
        assert_eq!(Color::Ansi(0).to_rgb().unwrap(), (0, 0, 0));
        assert_eq!(Color::Ansi(15).to_rgb().unwrap(), (255, 255, 255));
    }

    #[test]
    fn rgb_to_ansi_grayscale() {
        assert_eq!(Color::Rgb(0, 0, 0).to_ansi().unwrap(), 16);
        assert_eq!(Color::Rgb(255, 255, 255).to_ansi().unwrap(), 231);
    }

    #[test]
    fn invalid_hex() {
        assert!(Color::Hex("gggggg".to_string()).to_rgb().is_err());
        assert!(Color::Hex("".to_string()).to_rgb().is_err());
    }

    #[test]
    fn display() {
        assert_eq!(Color::Ansi(42).to_string(), "ansi(42)");
        assert_eq!(Color::Rgb(1, 2, 3).to_string(), "rgb(1,2,3)");
        assert_eq!(Color::Hex("#abc".to_string()).to_string(), "#abc");
    }

    #[test]
    fn ansi_to_rgb_succeeds_for_all_256_indices() {
        for idx in 0..=255 {
            assert!(Color::Ansi(idx).to_rgb().is_ok());
        }
    }

    #[test]
    fn ansi_to_hex_succeeds_for_all_256_indices() {
        for idx in 0..=255 {
            assert!(Color::Ansi(idx).to_hex().is_ok());
        }
    }

    #[test]
    fn rgb_to_ansi_never_fails() {
        fn prop(r: u8, g: u8, b: u8) -> bool {
            Color::Rgb(r, g, b).to_ansi().is_ok()
        }
        quickcheck::quickcheck(prop as fn(u8, u8, u8) -> bool);
    }

    #[test]
    fn hex_roundtrip_property() {
        fn prop(r: u8, g: u8, b: u8) -> bool {
            let hex = format!("#{:02x}{:02x}{:02x}", r, g, b);
            let color = Color::Hex(hex);
            color.to_rgb().unwrap() == (r, g, b)
                && color.to_hex().unwrap() == format!("#{:02x}{:02x}{:02x}", r, g, b)
        }
        quickcheck::quickcheck(prop as fn(u8, u8, u8) -> bool);
    }

    #[test]
    fn short_hex_expands_correctly() {
        let color = Color::Hex("#abc".to_string());
        assert_eq!(color.to_rgb().unwrap(), (170, 187, 204));
        assert_eq!(color.to_hex().unwrap(), "#aabbcc");
    }

    #[test]
    fn invalid_hex_rejected() {
        let bad = [
            "",
            "#",
            "#1",
            "#12345",
            "#1234567",
            "#gggggg",
            "not-a-color",
        ];
        for s in bad {
            assert!(
                Color::Hex(s.to_string()).to_rgb().is_err(),
                "expected error for {s}"
            );
        }
    }

    #[test]
    fn serde_roundtrip_for_color_variants() {
        let colors = vec![
            Color::Ansi(0),
            Color::Ansi(255),
            Color::Rgb(128, 64, 32),
            Color::Hex("#abc".to_string()),
            Color::Hex("#aabbcc".to_string()),
        ];
        for color in colors {
            let json = serde_json::to_string(&color).unwrap();
            let decoded: Color = serde_json::from_str(&json).unwrap();
            assert_eq!(color, decoded);
        }
    }
}
