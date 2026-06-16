//! Statusline types and color definitions.

use yvim_colors::{Color as ThemeColor, HighlightGroup, Theme};
use yvim_core::Color as CoreColor;

/// A segment of the statusline.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct StatuslineSegment {
    pub text: String,
    pub fg: StatuslineColor,
    pub bg: StatuslineColor,
    pub bold: bool,
    pub italic: bool,
}

/// Color specification for statusline segments.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum StatuslineColor {
    Normal,
    NormalNC,
    Insert,
    Visual,
    Replace,
    Command,
    Inactive,
    Custom(u8, u8, u8),
}

impl StatuslineColor {
    /// Resolve this statusline color to a renderer [`CoreColor`] using `theme`.
    #[must_use]
    pub fn to_renderer_color(&self, theme: &Theme) -> CoreColor {
        match self {
            Self::Custom(r, g, b) => CoreColor::Rgb(*r, *g, *b),
            _ => {
                let group = match self {
                    Self::Normal | Self::Command => HighlightGroup::StatusLine,
                    Self::NormalNC | Self::Inactive => HighlightGroup::StatusLineNC,
                    Self::Insert => HighlightGroup::ModeMsg,
                    Self::Visual => HighlightGroup::Visual,
                    Self::Replace => HighlightGroup::Error,
                    Self::Custom(_, _, _) => unreachable!(),
                };
                theme
                    .get(group)
                    .and_then(|s| s.fg.clone())
                    .map_or(CoreColor::Default, |c| theme_color_to_core(&c))
            }
        }
    }
}

fn theme_color_to_core(c: &ThemeColor) -> CoreColor {
    match c {
        ThemeColor::Rgb(r, g, b) => CoreColor::Rgb(*r, *g, *b),
        ThemeColor::Ansi(idx) => CoreColor::Indexed(*idx),
        ThemeColor::Hex(s) => {
            let s = s.trim_start_matches('#');
            let parse = |two: &str| u8::from_str_radix(two, 16).unwrap_or(255);
            match s.len() {
                6 => CoreColor::Rgb(parse(&s[0..2]), parse(&s[2..4]), parse(&s[4..6])),
                3 => CoreColor::Rgb(
                    parse(&s[0..1].repeat(2)),
                    parse(&s[1..2].repeat(2)),
                    parse(&s[2..3].repeat(2)),
                ),
                _ => CoreColor::Default,
            }
        }
    }
}

/// Vim mode represented on the statusline.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum StatuslineMode {
    Normal,
    Insert,
    Visual,
    Replace,
    Command,
    Terminal,
    OperatorPending,
}

#[cfg(test)]
mod tests {
    use super::*;
    use yvim_colors::{Color, HighlightGroup, HighlightStyle, Theme};

    fn theme_with_group(group: HighlightGroup, color: Color) -> Theme {
        let mut theme = Theme::new("test");
        theme.add_highlight(group, HighlightStyle::new().with_fg(color));
        theme
    }

    #[test]
    fn custom_color_to_renderer_color() {
        assert_eq!(
            StatuslineColor::Custom(10, 20, 30).to_renderer_color(&Theme::new("test")),
            CoreColor::Rgb(10, 20, 30)
        );
    }

    #[test]
    fn normal_color_uses_statusline_group() {
        let theme = theme_with_group(HighlightGroup::StatusLine, Color::Rgb(200, 200, 200));
        assert_eq!(
            StatuslineColor::Normal.to_renderer_color(&theme),
            CoreColor::Rgb(200, 200, 200)
        );
        assert_eq!(
            StatuslineColor::Command.to_renderer_color(&theme),
            CoreColor::Rgb(200, 200, 200)
        );
    }

    #[test]
    fn inactive_color_uses_statusline_nc_group() {
        let theme = theme_with_group(HighlightGroup::StatusLineNC, Color::Rgb(100, 100, 100));
        assert_eq!(
            StatuslineColor::NormalNC.to_renderer_color(&theme),
            CoreColor::Rgb(100, 100, 100)
        );
        assert_eq!(
            StatuslineColor::Inactive.to_renderer_color(&theme),
            CoreColor::Rgb(100, 100, 100)
        );
    }

    #[test]
    fn insert_color_uses_mode_msg_group() {
        let theme = theme_with_group(HighlightGroup::ModeMsg, Color::Rgb(0, 255, 0));
        assert_eq!(
            StatuslineColor::Insert.to_renderer_color(&theme),
            CoreColor::Rgb(0, 255, 0)
        );
    }

    #[test]
    fn visual_color_uses_visual_group() {
        let theme = theme_with_group(HighlightGroup::Visual, Color::Rgb(0, 0, 255));
        assert_eq!(
            StatuslineColor::Visual.to_renderer_color(&theme),
            CoreColor::Rgb(0, 0, 255)
        );
    }

    #[test]
    fn replace_color_uses_error_group() {
        let theme = theme_with_group(HighlightGroup::Error, Color::Rgb(255, 0, 0));
        assert_eq!(
            StatuslineColor::Replace.to_renderer_color(&theme),
            CoreColor::Rgb(255, 0, 0)
        );
    }

    #[test]
    fn missing_group_falls_back_to_default() {
        let theme = Theme::new("test");
        assert_eq!(
            StatuslineColor::Normal.to_renderer_color(&theme),
            CoreColor::Default
        );
    }

    #[test]
    fn theme_style_without_fg_falls_back_to_default() {
        let mut theme = Theme::new("test");
        theme.add_highlight(HighlightGroup::StatusLine, HighlightStyle::new());
        assert_eq!(
            StatuslineColor::Normal.to_renderer_color(&theme),
            CoreColor::Default
        );
    }

    #[test]
    fn theme_ansi_color_maps_to_indexed() {
        let theme = theme_with_group(HighlightGroup::StatusLine, Color::Ansi(5));
        assert_eq!(
            StatuslineColor::Normal.to_renderer_color(&theme),
            CoreColor::Indexed(5)
        );
    }

    #[test]
    fn theme_hex_six_digit_parses_to_rgb() {
        let theme = theme_with_group(HighlightGroup::StatusLine, Color::Hex("#1a2b3c".into()));
        assert_eq!(
            StatuslineColor::Normal.to_renderer_color(&theme),
            CoreColor::Rgb(0x1a, 0x2b, 0x3c)
        );
    }

    #[test]
    fn theme_hex_three_digit_expands_to_rgb() {
        let theme = theme_with_group(HighlightGroup::StatusLine, Color::Hex("#abc".into()));
        assert_eq!(
            StatuslineColor::Normal.to_renderer_color(&theme),
            CoreColor::Rgb(0xaa, 0xbb, 0xcc)
        );
    }

    #[test]
    fn theme_hex_invalid_length_falls_back_to_default() {
        let theme = theme_with_group(HighlightGroup::StatusLine, Color::Hex("#ab".into()));
        assert_eq!(
            StatuslineColor::Normal.to_renderer_color(&theme),
            CoreColor::Default
        );
    }

    #[test]
    fn theme_hex_invalid_chars_use_fallback_parse() {
        // "#gggggg" has length 7 (after trimming # -> "gggggg" length 6) so it reaches
        // from_str_radix and each parse returns 255.
        let theme = theme_with_group(HighlightGroup::StatusLine, Color::Hex("#gggggg".into()));
        assert_eq!(
            StatuslineColor::Normal.to_renderer_color(&theme),
            CoreColor::Rgb(255, 255, 255)
        );
    }

    #[test]
    fn statusline_segment_equality_and_clone() {
        let seg = StatuslineSegment {
            text: "test".into(),
            fg: StatuslineColor::Normal,
            bg: StatuslineColor::Insert,
            bold: true,
            italic: false,
        };
        let cloned = seg.clone();
        assert_eq!(seg, cloned);
    }
}
