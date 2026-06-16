//! Theme color resolution for UI rendering.

use yvim_colors::{Color as ThemeColor, HighlightGroup, HighlightStyle, Theme};
use yvim_core::{CellAttributes, Color};

/// Resolve a theme highlight group to a foreground/background color pair.
///
/// Missing groups fall back to the theme's default foreground/background.
pub fn group_colors(theme: &Theme, group: HighlightGroup) -> (Color, Color) {
    let style = theme.get(group);
    let fg = style.and_then(|s| s.fg.as_ref()).map_or_else(
        || theme_color_to_core(&theme.foreground),
        theme_color_to_core,
    );
    let bg = style.and_then(|s| s.bg.as_ref()).map_or_else(
        || theme_color_to_core(&theme.background),
        theme_color_to_core,
    );
    (fg, bg)
}

/// Resolve a highlight group to its foreground color, falling back to the
/// theme's default foreground.
pub fn group_fg(theme: &Theme, group: HighlightGroup) -> Color {
    theme.get(group).and_then(|s| s.fg.as_ref()).map_or_else(
        || theme_color_to_core(&theme.foreground),
        theme_color_to_core,
    )
}

/// Resolve a highlight group to its background color, falling back to the
/// theme's default background.
pub fn group_bg(theme: &Theme, group: HighlightGroup) -> Color {
    theme.get(group).and_then(|s| s.bg.as_ref()).map_or_else(
        || theme_color_to_core(&theme.background),
        theme_color_to_core,
    )
}

/// Convert a theme color to a renderer color.
pub fn theme_color_to_core(c: &ThemeColor) -> Color {
    match c {
        ThemeColor::Rgb(r, g, b) => Color::Rgb(*r, *g, *b),
        ThemeColor::Ansi(idx) => Color::Indexed(*idx),
        ThemeColor::Hex(s) => {
            let s = s.trim_start_matches('#');
            let parse = |two: &str| u8::from_str_radix(two, 16).unwrap_or(255);
            match s.len() {
                6 => Color::Rgb(parse(&s[0..2]), parse(&s[2..4]), parse(&s[4..6])),
                3 => Color::Rgb(
                    parse(&s[0..1].repeat(2)),
                    parse(&s[1..2].repeat(2)),
                    parse(&s[2..3].repeat(2)),
                ),
                _ => Color::Default,
            }
        }
    }
}

/// Build `CellAttributes` from a highlight style.
pub fn style_attrs(style: &HighlightStyle) -> CellAttributes {
    let mut attrs = CellAttributes::empty();
    if style.bold {
        attrs |= CellAttributes::BOLD;
    }
    if style.italic {
        attrs |= CellAttributes::ITALIC;
    }
    if style.underline {
        attrs |= CellAttributes::UNDERLINE;
    }
    if style.reverse {
        attrs |= CellAttributes::REVERSE;
    }
    attrs
}

/// Resolve a syntax highlight span to a foreground color and attributes.
pub fn syntax_color_for_span(theme: &Theme, group: HighlightGroup) -> (Color, CellAttributes) {
    let style = theme.get(group);
    let fg = style
        .and_then(|s| s.fg.as_ref())
        .map_or(Color::Default, theme_color_to_core);
    let attrs = style.map_or(CellAttributes::empty(), style_attrs);
    (fg, attrs)
}

/// Common semantic color pairs used by the compositor.
pub mod groups {
    use yvim_colors::HighlightGroup;

    pub const NORMAL: HighlightGroup = HighlightGroup::Normal;
    pub const NORMAL_FLOAT: HighlightGroup = HighlightGroup::NormalFloat;
    pub const FLOAT_BORDER: HighlightGroup = HighlightGroup::FloatBorder;
    pub const LINE_NR: HighlightGroup = HighlightGroup::LineNr;
    pub const CURSOR_LINE_NR: HighlightGroup = HighlightGroup::CursorLineNr;
    pub const SIGN_COLUMN: HighlightGroup = HighlightGroup::SignColumn;
    pub const STATUS_LINE: HighlightGroup = HighlightGroup::StatusLine;
    pub const STATUS_LINE_NC: HighlightGroup = HighlightGroup::StatusLineNC;
    pub const TAB_LINE: HighlightGroup = HighlightGroup::TabLine;
    pub const TAB_LINE_SEL: HighlightGroup = HighlightGroup::TabLineSel;
    pub const TAB_LINE_FILL: HighlightGroup = HighlightGroup::TabLineFill;
    pub const VISUAL: HighlightGroup = HighlightGroup::Visual;
    pub const SEARCH: HighlightGroup = HighlightGroup::Search;
    pub const PMENU: HighlightGroup = HighlightGroup::Pmenu;
    pub const PMENU_SEL: HighlightGroup = HighlightGroup::PmenuSel;
    pub const MODE_MSG: HighlightGroup = HighlightGroup::ModeMsg;
    pub const ERROR_MSG: HighlightGroup = HighlightGroup::ErrorMsg;
    pub const WARNING_MSG: HighlightGroup = HighlightGroup::WarningMsg;
}
