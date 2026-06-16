//! Theme loading from disk.
//!
//! Provides [`ThemeLoader`] to discover theme files in standard search
//! directories and [`ThemeFile`], the serializable on-disk theme schema.

use crate::color::Color;
use crate::error::ColorsError;
use crate::highlight::{HighlightGroup, HighlightStyle};
use crate::palette::Palette;
use crate::theme::Theme;
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::path::PathBuf;

/// Default ANSI colors used when a theme file omits the palette.
fn default_ansi() -> Vec<Color> {
    crate::ansi::ANSI_16
        .iter()
        .map(|&(r, g, b)| Color::Rgb(r, g, b))
        .collect()
}

fn default_cursor_color() -> Color {
    Color::Rgb(255, 255, 255)
}

fn default_cursor_line_bg() -> Color {
    Color::Rgb(40, 40, 40)
}

fn default_selection_bg() -> Color {
    Color::Rgb(80, 80, 80)
}

/// A serializable theme file.
///
/// This is the on-disk schema for YVIM themes. Example TOML:
///
/// ```toml
/// name = "dracula"
/// background = "#282a36"
/// foreground = "#f8f8f2"
/// cursor = "#ffffff"
/// cursor_line_bg = "#44475a"
/// selection_bg = "#44475a"
///
/// [palette]
/// ansi = [
///   "#000000", "#ff5555", "#50fa7b", "#f1fa8c",
///   "#bd93f9", "#ff79c6", "#8be9fd", "#f8f8f2",
///   "#6272a4", "#ff6e6e", "#69ff94", "#ffffa5",
///   "#d6acff", "#ff92df", "#a4ffff", "#ffffff",
/// ]
///
/// [highlights]
/// Normal = { fg = "#f8f8f2", bg = "#282a36" }
/// Comment = { fg = "#6272a4", italic = true }
/// String = "#f1fa8c"
/// Function = { fg = "#50fa7b", bold = true }
/// ```
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ThemeFile {
    /// Theme name.
    pub name: String,
    /// Default background color.
    pub background: Color,
    /// Default foreground color.
    pub foreground: Color,
    /// Cursor color.
    #[serde(default)]
    pub cursor: Option<Color>,
    /// Cursor line background color.
    #[serde(default)]
    pub cursor_line_bg: Option<Color>,
    /// Selection background color.
    #[serde(default)]
    pub selection_bg: Option<Color>,
    /// Terminal color palette.
    #[serde(default)]
    pub palette: PaletteFile,
    /// Highlight group mappings.
    #[serde(default)]
    pub highlights: HashMap<String, HighlightStyleFile>,
}

impl ThemeFile {
    /// Convert the file representation into a runtime [`Theme`].
    #[must_use]
    pub fn into_theme(self) -> Theme {
        let cursor = self
            .cursor
            .or_else(|| self.palette.cursor.clone())
            .unwrap_or_else(default_cursor_color);
        let cursor_line_bg = self
            .cursor_line_bg
            .or_else(|| self.palette.cursor_line.clone())
            .unwrap_or_else(default_cursor_line_bg);
        let selection_bg = self
            .selection_bg
            .or_else(|| self.palette.selection.clone())
            .unwrap_or_else(default_selection_bg);

        let palette = self.palette.into_palette();

        let mut theme = Theme::new(self.name)
            .with_background(self.background)
            .with_foreground(self.foreground)
            .with_cursor(cursor)
            .with_cursor_line_bg(cursor_line_bg)
            .with_selection_bg(selection_bg);
        theme.palette = palette;

        for (name, style_file) in self.highlights {
            if let Some(group) = HighlightGroup::from_name(&name) {
                let style = style_file.into();
                theme.add_highlight(group, style);
            }
        }

        theme
    }
}

/// A serializable terminal palette.
///
/// Contains the 16 standard ANSI colors and optional special UI colors.
/// When `ansi` is omitted or does not contain exactly 16 entries, the default
/// terminal palette is used for the named colors.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct PaletteFile {
    /// 16 standard ANSI colors (indices 0–15).
    #[serde(default = "default_ansi")]
    pub ansi: Vec<Color>,
    /// Optional cursor color, used as a fallback for the top-level cursor.
    #[serde(default)]
    pub cursor: Option<Color>,
    /// Optional cursor line background color.
    #[serde(default)]
    pub cursor_line: Option<Color>,
    /// Optional selection background color.
    #[serde(default)]
    pub selection: Option<Color>,
}

impl PaletteFile {
    /// Convert the file palette into a runtime [`Palette`].
    ///
    /// The 6×6×6 color cube and grayscale ramp are always taken from the
    /// default terminal palette. Only the first 16 named colors can be
    /// overridden by the theme file.
    #[must_use]
    pub fn into_palette(self) -> Palette {
        let default = Palette::default_terminal();
        let named = if self.ansi.len() == 16 {
            self.ansi.try_into().unwrap_or(default.named)
        } else {
            default.named
        };

        Palette {
            named,
            color_cube: default.color_cube,
            grayscale: default.grayscale,
        }
    }
}

/// A serializable highlight style.
///
/// May be written as a single foreground color string or as a table with
/// optional `fg`, `bg`, and boolean attributes.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(untagged)]
pub enum HighlightStyleFile {
    /// A single foreground color.
    FgColor(Color),
    /// A full style table.
    Table {
        /// Foreground color.
        fg: Option<Color>,
        /// Background color.
        bg: Option<Color>,
        /// Bold text.
        #[serde(default)]
        bold: bool,
        /// Italic text.
        #[serde(default)]
        italic: bool,
        /// Underlined text.
        #[serde(default)]
        underline: bool,
        /// Reversed foreground / background.
        #[serde(default)]
        reverse: bool,
    },
}

impl Default for HighlightStyleFile {
    fn default() -> Self {
        Self::Table {
            fg: None,
            bg: None,
            bold: false,
            italic: false,
            underline: false,
            reverse: false,
        }
    }
}

impl From<HighlightStyleFile> for HighlightStyle {
    fn from(file: HighlightStyleFile) -> Self {
        match file {
            HighlightStyleFile::FgColor(color) => HighlightStyle::new().with_fg(color),
            HighlightStyleFile::Table {
                fg,
                bg,
                bold,
                italic,
                underline,
                reverse,
            } => {
                let mut style = HighlightStyle::new();
                style.fg = fg;
                style.bg = bg;
                style.bold = bold;
                style.italic = italic;
                style.underline = underline;
                style.reverse = reverse;
                style
            }
        }
    }
}

impl From<&HighlightStyle> for HighlightStyleFile {
    fn from(style: &HighlightStyle) -> Self {
        Self::Table {
            fg: style.fg.clone(),
            bg: style.bg.clone(),
            bold: style.bold,
            italic: style.italic,
            underline: style.underline,
            reverse: style.reverse,
        }
    }
}

impl From<&Palette> for PaletteFile {
    fn from(palette: &Palette) -> Self {
        Self {
            ansi: palette.named.to_vec(),
            cursor: None,
            cursor_line: None,
            selection: None,
        }
    }
}

impl From<&Theme> for ThemeFile {
    fn from(theme: &Theme) -> Self {
        let highlights = theme
            .highlights
            .iter()
            .map(|(group, style)| (group.to_name().to_string(), HighlightStyleFile::from(style)))
            .collect();

        Self {
            name: theme.name.clone(),
            background: theme.background.clone(),
            foreground: theme.foreground.clone(),
            cursor: Some(theme.cursor.clone()),
            cursor_line_bg: Some(theme.cursor_line_bg.clone()),
            selection_bg: Some(theme.selection_bg.clone()),
            palette: PaletteFile::from(&theme.palette),
            highlights,
        }
    }
}

/// Searches for theme files on disk and loads them by name.
///
/// By default [`ThemeLoader`] searches:
///
/// 1. `~/.config/yvim/themes/`
/// 2. `./themes/` (relative to the current working directory)
///
/// Additional directories may be appended with [`ThemeLoader::with_search_dir`].
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct ThemeLoader {
    search_dirs: Vec<PathBuf>,
}

impl ThemeLoader {
    /// Create a loader with the default search directories.
    #[must_use]
    pub fn new() -> Self {
        let mut search_dirs = Vec::new();
        if let Some(home) = home_dir() {
            search_dirs.push(home.join(".config").join("yvim").join("themes"));
        }
        search_dirs.push(PathBuf::from("./themes"));
        Self { search_dirs }
    }

    /// Append an additional directory to the search path.
    #[must_use]
    pub fn with_search_dir<P: Into<PathBuf>>(mut self, dir: P) -> Self {
        self.search_dirs.push(dir.into());
        self
    }

    /// Load a theme by name from the configured search directories.
    ///
    /// Looks for `<name>.toml` first, then `<name>.json`, in each search
    /// directory in order.
    ///
    /// # Errors
    ///
    /// Returns [`ColorsError::ThemeNotFound`] if no matching file exists in any
    /// search directory, or propagates errors from [`Theme::from_file`].
    pub fn load(&self, name: &str) -> Result<Theme, ColorsError> {
        for dir in &self.search_dirs {
            for ext in ["toml", "json"] {
                let path = dir.join(format!("{name}.{ext}"));
                if path.exists() {
                    return Theme::from_file(&path);
                }
            }
        }

        Err(ColorsError::ThemeNotFound(name.to_string()))
    }

    /// Return the directories this loader searches.
    #[must_use]
    pub fn search_dirs(&self) -> &[PathBuf] {
        &self.search_dirs
    }
}

fn home_dir() -> Option<PathBuf> {
    #[cfg(target_os = "windows")]
    {
        std::env::var("USERPROFILE")
            .ok()
            .map(PathBuf::from)
            .or_else(|| std::env::var("HOME").ok().map(PathBuf::from))
    }
    #[cfg(not(target_os = "windows"))]
    {
        std::env::var("HOME").ok().map(PathBuf::from)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::Write;
    use std::path::Path;

    fn temp_dir() -> PathBuf {
        use std::sync::atomic::{AtomicU64, Ordering};
        static COUNTER: AtomicU64 = AtomicU64::new(0);
        let n = COUNTER.fetch_add(1, Ordering::Relaxed);
        std::env::temp_dir().join(format!("yvim_colors_tests_{}_{n}", std::process::id()))
    }

    fn write_file(path: &Path, contents: &str) {
        if let Some(parent) = path.parent() {
            std::fs::create_dir_all(parent).unwrap();
        }
        let mut file = std::fs::File::create(path).unwrap();
        file.write_all(contents.as_bytes()).unwrap();
    }

    #[test]
    fn parse_toml_theme() {
        let toml = r##"
name = "test"
background = "#1e1e1e"
foreground = "#d4d4d4"
cursor = "#ffffff"
cursor_line_bg = "#2d2d2d"
selection_bg = "#44475a"

[palette]
ansi = [
  "#000000", "#ff5555", "#50fa7b", "#f1fa8c",
  "#bd93f9", "#ff79c6", "#8be9fd", "#f8f8f2",
  "#6272a4", "#ff6e6e", "#69ff94", "#ffffa5",
  "#d6acff", "#ff92df", "#a4ffff", "#ffffff",
]

[highlights]
Normal = { fg = "#f8f8f2", bg = "#1e1e1e" }
Comment = { fg = "#6272a4", italic = true }
String = "#f1fa8c"
Function = { fg = "#50fa7b", bold = true }
"##;

        let file: ThemeFile = toml::from_str(toml).unwrap();
        assert_eq!(file.name, "test");
        assert_eq!(file.background, Color::Hex("#1e1e1e".to_string()));
        assert_eq!(file.foreground, Color::Hex("#d4d4d4".to_string()));
        assert_eq!(file.palette.ansi.len(), 16);

        let theme = file.into_theme();
        assert_eq!(theme.name, "test");
        assert_eq!(
            theme.get(HighlightGroup::Comment),
            Some(
                &HighlightStyle::new()
                    .with_fg(Color::Hex("#6272a4".to_string()))
                    .with_italic()
            )
        );
        assert_eq!(
            theme.get(HighlightGroup::String),
            Some(&HighlightStyle::new().with_fg(Color::Hex("#f1fa8c".to_string())))
        );
        assert_eq!(
            theme.get(HighlightGroup::Function),
            Some(
                &HighlightStyle::new()
                    .with_fg(Color::Hex("#50fa7b".to_string()))
                    .with_bold()
            )
        );
    }

    #[test]
    fn parse_json_theme() {
        let json = r##"{
            "name": "json_test",
            "background": "#000000",
            "foreground": "#ffffff",
            "highlights": {
                "Keyword": { "fg": "#ff79c6", "bold": true },
                "String": "#f1fa8c"
            }
        }"##;

        let file: ThemeFile = serde_json::from_str(json).unwrap();
        assert_eq!(file.name, "json_test");

        let theme = file.into_theme();
        assert_eq!(
            theme.get(HighlightGroup::Keyword),
            Some(
                &HighlightStyle::new()
                    .with_fg(Color::Hex("#ff79c6".to_string()))
                    .with_bold()
            )
        );
    }

    #[test]
    fn theme_from_file_toml() {
        let dir = temp_dir();
        let _ = std::fs::remove_dir_all(&dir);
        let path = dir.join("test_theme.toml");
        write_file(
            &path,
            r##"
name = "disk_test"
background = "#111111"
foreground = "#eeeeee"

[highlights]
Normal = { fg = "#eeeeee", bg = "#111111" }
"##,
        );

        let theme = Theme::from_file(&path).unwrap();
        assert_eq!(theme.name, "disk_test");
        assert_eq!(theme.background, Color::Hex("#111111".to_string()));
        assert_eq!(theme.foreground, Color::Hex("#eeeeee".to_string()));

        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn theme_from_file_json() {
        let dir = temp_dir();
        let _ = std::fs::remove_dir_all(&dir);
        let path = dir.join("test_theme.json");
        write_file(
            &path,
            r##"{
                "name": "json_disk_test",
                "background": "#222222",
                "foreground": "#dddddd",
                "highlights": { "Comment": "#888888" }
            }"##,
        );

        let theme = Theme::from_file(&path).unwrap();
        assert_eq!(theme.name, "json_disk_test");
        assert_eq!(theme.background, Color::Hex("#222222".to_string()));

        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn theme_loader_loads_from_search_dir() {
        let dir = temp_dir();
        let _ = std::fs::remove_dir_all(&dir);
        let themes_dir = dir.join("themes");
        write_file(
            &themes_dir.join("loader_test.toml"),
            r##"
name = "loader_test"
background = "#333333"
foreground = "#cccccc"
"##,
        );

        let loader = ThemeLoader::new()
            .with_search_dir(&themes_dir)
            .with_search_dir("/nonexistent/yvim/themes");
        let theme = loader.load("loader_test").unwrap();
        assert_eq!(theme.name, "loader_test");

        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn theme_loader_missing_theme() {
        let loader = ThemeLoader::new().with_search_dir("/nonexistent/yvim/themes");
        let err = loader.load("definitely_missing").unwrap_err();
        assert!(matches!(err, ColorsError::ThemeNotFound(_)));
    }

    #[test]
    fn theme_from_file_missing() {
        let err = Theme::from_file("/definitely/not/a/theme.toml").unwrap_err();
        assert!(matches!(err, ColorsError::Io { .. }));
    }

    #[test]
    fn invalid_color_in_theme_file() {
        let dir = temp_dir();
        let _ = std::fs::remove_dir_all(&dir);
        let path = dir.join("bad.toml");
        write_file(
            &path,
            r##"
name = "bad"
background = "not_a_color"
foreground = "#ffffff"
"##,
        );

        let err = Theme::from_file(&path).unwrap_err();
        assert!(matches!(err, ColorsError::ParseError(_)));

        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn palette_special_colors_used_as_fallback() {
        let toml = r##"
name = "fallback"
background = "#000000"
foreground = "#ffffff"

[palette]
cursor = "#ff0000"
cursor_line = "#00ff00"
selection = "#0000ff"
"##;

        let file: ThemeFile = toml::from_str(toml).unwrap();
        let theme = file.into_theme();
        assert_eq!(theme.cursor, Color::Hex("#ff0000".to_string()));
        assert_eq!(theme.cursor_line_bg, Color::Hex("#00ff00".to_string()));
        assert_eq!(theme.selection_bg, Color::Hex("#0000ff".to_string()));
    }

    #[test]
    fn top_level_special_colors_override_palette() {
        let toml = r##"
name = "override"
background = "#000000"
foreground = "#ffffff"
cursor = "#111111"
cursor_line_bg = "#222222"
selection_bg = "#333333"

[palette]
cursor = "#ff0000"
cursor_line = "#00ff00"
selection = "#0000ff"
"##;

        let file: ThemeFile = toml::from_str(toml).unwrap();
        let theme = file.into_theme();
        assert_eq!(theme.cursor, Color::Hex("#111111".to_string()));
        assert_eq!(theme.cursor_line_bg, Color::Hex("#222222".to_string()));
        assert_eq!(theme.selection_bg, Color::Hex("#333333".to_string()));
    }

    #[test]
    fn unknown_highlight_groups_are_ignored() {
        let toml = r##"
name = "unknown"
background = "#000000"
foreground = "#ffffff"

[highlights]
NotARealGroup = "#ff0000"
"##;

        let file: ThemeFile = toml::from_str(toml).unwrap();
        let theme = file.into_theme();
        assert!(theme.highlights.is_empty());
    }

    #[test]
    fn loader_prefers_toml_over_json() {
        let dir = temp_dir();
        let _ = std::fs::remove_dir_all(&dir);
        write_file(
            &dir.join("both.toml"),
            r##"name = "toml_win"
background = "#000000"
foreground = "#ffffff"
"##,
        );
        write_file(
            &dir.join("both.json"),
            r##"{"name": "json_loss", "background": "#000000", "foreground": "#ffffff"}"##,
        );

        let loader = ThemeLoader::new().with_search_dir(&dir);
        let theme = loader.load("both").unwrap();
        assert_eq!(theme.name, "toml_win");

        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn theme_file_roundtrip() {
        let file = ThemeFile {
            name: "roundtrip".to_string(),
            background: Color::Hex("#111111".to_string()),
            foreground: Color::Hex("#eeeeee".to_string()),
            cursor: Some(Color::Hex("#ffffff".to_string())),
            cursor_line_bg: Some(Color::Hex("#222222".to_string())),
            selection_bg: Some(Color::Hex("#333333".to_string())),
            palette: PaletteFile {
                ansi: default_ansi(),
                cursor: None,
                cursor_line: None,
                selection: None,
            },
            highlights: {
                let mut map = HashMap::new();
                map.insert(
                    "Comment".to_string(),
                    HighlightStyleFile::Table {
                        fg: Some(Color::Hex("#888888".to_string())),
                        bg: None,
                        bold: false,
                        italic: true,
                        underline: false,
                        reverse: false,
                    },
                );
                map
            },
        };

        let toml = toml::to_string(&file).unwrap();
        let parsed: ThemeFile = toml::from_str(&toml).unwrap();
        assert_eq!(parsed.name, file.name);
        assert_eq!(parsed.background, file.background);
        assert_eq!(parsed.highlights, file.highlights);
    }
}
