use crate::builtin;
use crate::color::Color;
use crate::error::ColorsError;
use crate::highlight::{HighlightGroup, HighlightStyle};
use crate::loader::ThemeFile;
use crate::palette::Palette;
use std::collections::HashMap;
use std::path::Path;

/// A named color theme mapping highlight groups to styles.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Theme {
    /// Theme name.
    pub name: String,
    /// Default foreground color.
    pub foreground: Color,
    /// Default background color.
    pub background: Color,
    /// Cursor color.
    pub cursor: Color,
    /// Cursor line background.
    pub cursor_line_bg: Color,
    /// Selection background.
    pub selection_bg: Color,
    /// Terminal color palette.
    pub palette: Palette,
    /// Highlight group mappings.
    pub highlights: HashMap<HighlightGroup, HighlightStyle>,
}

impl Theme {
    /// Create a new empty theme.
    #[must_use]
    pub fn new(name: impl Into<String>) -> Self {
        Self {
            name: name.into(),
            foreground: Color::Rgb(255, 255, 255),
            background: Color::Rgb(0, 0, 0),
            cursor: Color::Rgb(255, 255, 255),
            cursor_line_bg: Color::Rgb(40, 40, 40),
            selection_bg: Color::Rgb(80, 80, 80),
            palette: Palette::default_terminal(),
            highlights: HashMap::new(),
        }
    }

    /// Load a theme from a TOML or JSON file on disk.
    ///
    /// The format is inferred from the file extension (`.toml` or `.json`).
    ///
    /// # Errors
    ///
    /// Returns [`ColorsError::Io`] if the file cannot be read,
    /// [`ColorsError::ParseError`] if the file is malformed, or
    /// [`ColorsError::InvalidHex`] if a color value is invalid.
    pub fn from_file<P: AsRef<Path>>(path: P) -> Result<Self, ColorsError> {
        let path = path.as_ref();
        let contents = std::fs::read_to_string(path).map_err(|e| ColorsError::Io {
            path: path.display().to_string(),
            message: e.to_string(),
        })?;

        let file: ThemeFile = if let Some(ext) = path.extension().and_then(|e| e.to_str()) {
            match ext.to_ascii_lowercase().as_str() {
                "toml" => toml::from_str(&contents)
                    .map_err(|e| ColorsError::ParseError(format!("{}: {e}", path.display())))?,
                "json" => serde_json::from_str(&contents)
                    .map_err(|e| ColorsError::ParseError(format!("{}: {e}", path.display())))?,
                other => {
                    return Err(ColorsError::ParseError(format!(
                        "unsupported theme file extension: {other}"
                    )));
                }
            }
        } else {
            return Err(ColorsError::ParseError(
                "theme file must have a .toml or .json extension".to_string(),
            ));
        };

        Ok(file.into_theme())
    }

    /// Set the foreground color.
    #[must_use]
    pub fn with_foreground(mut self, color: Color) -> Self {
        self.foreground = color;
        self
    }

    /// Set the background color.
    #[must_use]
    pub fn with_background(mut self, color: Color) -> Self {
        self.background = color;
        self
    }

    /// Set the cursor color.
    #[must_use]
    pub fn with_cursor(mut self, color: Color) -> Self {
        self.cursor = color;
        self
    }

    /// Set the cursor line background.
    #[must_use]
    pub fn with_cursor_line_bg(mut self, color: Color) -> Self {
        self.cursor_line_bg = color;
        self
    }

    /// Set the selection background.
    #[must_use]
    pub fn with_selection_bg(mut self, color: Color) -> Self {
        self.selection_bg = color;
        self
    }

    /// Set the terminal color palette.
    #[must_use]
    pub fn with_palette(mut self, palette: Palette) -> Self {
        self.palette = palette;
        self
    }

    /// Return a built-in theme by name.
    ///
    /// Recognises the default themes plus popular third-party palettes:
    /// `default_dark`, `default_light`, `gruvbox_dark`, `gruvbox_light`,
    /// `nord`, `solarized_dark`, `solarized_light`, `one_dark`, and
    /// `catppuccin_mocha`.
    #[must_use]
    pub fn builtin(name: &str) -> Option<Self> {
        match name.to_ascii_lowercase().as_str() {
            "default_dark" => Some(builtin::default_dark()),
            "default_light" => Some(builtin::default_light()),
            "gruvbox_dark" => Some(builtin::gruvbox_dark()),
            "gruvbox_light" => Some(builtin::gruvbox_light()),
            "nord" => Some(builtin::nord()),
            "solarized_dark" => Some(builtin::solarized_dark()),
            "solarized_light" => Some(builtin::solarized_light()),
            "one_dark" => Some(builtin::one_dark()),
            "catppuccin_mocha" => Some(builtin::catppuccin_mocha()),
            _ => None,
        }
    }

    /// Return the list of built-in theme names.
    #[must_use]
    pub fn builtin_names() -> &'static [&'static str] {
        &[
            "default_dark",
            "default_light",
            "gruvbox_dark",
            "gruvbox_light",
            "nord",
            "solarized_dark",
            "solarized_light",
            "one_dark",
            "catppuccin_mocha",
        ]
    }

    /// Add a highlight group mapping.
    pub fn add_highlight(&mut self, group: HighlightGroup, style: HighlightStyle) {
        self.highlights.insert(group, style);
    }

    /// Look up the style for a highlight group.
    pub fn get(&self, group: HighlightGroup) -> Option<&HighlightStyle> {
        self.highlights.get(&group)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn theme_lookup() {
        let mut theme = Theme::new("test");
        let style = HighlightStyle::new().with_fg(Color::Rgb(255, 0, 0));
        theme.add_highlight(HighlightGroup::Comment, style.clone());

        assert_eq!(theme.get(HighlightGroup::Comment), Some(&style));
        assert_eq!(theme.get(HighlightGroup::String), None);
    }

    #[test]
    fn theme_builder() {
        let theme = Theme::new("test")
            .with_foreground(Color::Rgb(200, 200, 200))
            .with_background(Color::Rgb(10, 10, 10));

        assert_eq!(theme.foreground, Color::Rgb(200, 200, 200));
        assert_eq!(theme.background, Color::Rgb(10, 10, 10));
    }
}
