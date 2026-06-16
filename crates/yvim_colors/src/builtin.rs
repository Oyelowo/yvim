use crate::color::Color;
use crate::highlight::{HighlightGroup, HighlightStyle};
use crate::palette::Palette;
use crate::theme::Theme;

use HighlightGroup::*;

/// The built-in dark theme.
pub fn default_dark() -> Theme {
    let foreground = rgb((248, 248, 242));
    let background = rgb((30, 30, 30));
    let mut theme = make_theme(
        "default_dark",
        (248, 248, 242),
        (30, 30, 30),
        (248, 248, 242),
        (45, 45, 45),
        (68, 71, 90),
        [
            (0, 0, 0),
            (255, 85, 85),
            (80, 250, 123),
            (241, 250, 140),
            (189, 147, 249),
            (255, 121, 198),
            (139, 233, 253),
            (248, 248, 242),
            (98, 114, 164),
            (255, 110, 110),
            (105, 249, 148),
            (255, 255, 165),
            (214, 172, 255),
            (255, 146, 223),
            (164, 255, 255),
            (255, 255, 255),
        ],
    );

    add_dark_syntax(&mut theme);
    add_dark_ui(&mut theme);
    add_dark_diagnostics(&mut theme);

    // Fill in the common highlight groups required by the theme contract.
    theme.add_highlight(Normal, fg_bg(foreground, background));
    theme.add_highlight(Function, fg_style(Color::Rgb(80, 250, 123)));
    theme.add_highlight(Identifier, fg_style(Color::Rgb(248, 248, 242)));
    theme.add_highlight(Statement, fg_style(Color::Rgb(255, 121, 198)));
    theme.add_highlight(CursorLine, bg_style(Color::Rgb(45, 45, 45)));

    theme
}

/// The built-in light theme.
pub fn default_light() -> Theme {
    let foreground = rgb((50, 50, 50));
    let background = rgb((255, 255, 255));
    let mut theme = make_theme(
        "default_light",
        (50, 50, 50),
        (255, 255, 255),
        (0, 0, 0),
        (240, 240, 240),
        (200, 200, 200),
        [
            (0, 0, 0),
            (170, 0, 0),
            (0, 135, 0),
            (170, 85, 0),
            (0, 0, 170),
            (170, 0, 170),
            (0, 170, 170),
            (170, 170, 170),
            (85, 85, 85),
            (255, 0, 0),
            (0, 255, 0),
            (255, 255, 0),
            (0, 0, 255),
            (255, 0, 255),
            (0, 255, 255),
            (255, 255, 255),
        ],
    );

    add_light_syntax(&mut theme);
    add_light_ui(&mut theme);

    // Fill in the common highlight groups required by the theme contract.
    theme.add_highlight(Normal, fg_bg(foreground, background));
    theme.add_highlight(Identifier, fg_style(Color::Rgb(0, 0, 0)));
    theme.add_highlight(Statement, fg_style(Color::Rgb(128, 0, 128)));
    theme.add_highlight(Underlined, underlined(Color::Rgb(0, 0, 255)));
    theme.add_highlight(CursorLine, bg_style(Color::Rgb(240, 240, 240)));
    theme.add_highlight(
        IncSearch,
        fg_bg(Color::Rgb(0, 0, 0), Color::Rgb(255, 255, 0)),
    );
    theme.add_highlight(
        Pmenu,
        fg_bg(Color::Rgb(50, 50, 50), Color::Rgb(230, 230, 230)),
    );
    theme.add_highlight(
        StatusLine,
        fg_bg(Color::Rgb(50, 50, 50), Color::Rgb(220, 220, 220)),
    );

    theme
}

fn add_dark_syntax(theme: &mut Theme) {
    add_dark_literals(theme);
    add_dark_keywords(theme);
    add_dark_types(theme);
    add_dark_preproc(theme);
    add_dark_special(theme);
}

fn add_dark_literals(theme: &mut Theme) {
    theme.add_highlight(
        HighlightGroup::String,
        HighlightStyle::new().with_fg(Color::Rgb(241, 250, 140)),
    );
    theme.add_highlight(
        HighlightGroup::Character,
        HighlightStyle::new().with_fg(Color::Rgb(241, 250, 140)),
    );
    theme.add_highlight(
        HighlightGroup::Number,
        HighlightStyle::new().with_fg(Color::Rgb(189, 147, 249)),
    );
    theme.add_highlight(
        HighlightGroup::Boolean,
        HighlightStyle::new().with_fg(Color::Rgb(189, 147, 249)),
    );
    theme.add_highlight(
        HighlightGroup::Float,
        HighlightStyle::new().with_fg(Color::Rgb(189, 147, 249)),
    );
    theme.add_highlight(
        HighlightGroup::Constant,
        HighlightStyle::new().with_fg(Color::Rgb(189, 147, 249)),
    );
}

fn add_dark_keywords(theme: &mut Theme) {
    theme.add_highlight(
        HighlightGroup::Keyword,
        HighlightStyle::new().with_fg(Color::Rgb(255, 121, 198)),
    );
    theme.add_highlight(
        HighlightGroup::Conditional,
        HighlightStyle::new().with_fg(Color::Rgb(255, 121, 198)),
    );
    theme.add_highlight(
        HighlightGroup::Repeat,
        HighlightStyle::new().with_fg(Color::Rgb(255, 121, 198)),
    );
    theme.add_highlight(
        HighlightGroup::Label,
        HighlightStyle::new().with_fg(Color::Rgb(255, 121, 198)),
    );
    theme.add_highlight(
        HighlightGroup::Operator,
        HighlightStyle::new().with_fg(Color::Rgb(255, 121, 198)),
    );
    theme.add_highlight(
        HighlightGroup::Exception,
        HighlightStyle::new().with_fg(Color::Rgb(255, 121, 198)),
    );
}

fn add_dark_types(theme: &mut Theme) {
    theme.add_highlight(
        HighlightGroup::Type,
        HighlightStyle::new().with_fg(Color::Rgb(139, 233, 253)),
    );
    theme.add_highlight(
        HighlightGroup::StorageClass,
        HighlightStyle::new().with_fg(Color::Rgb(139, 233, 253)),
    );
    theme.add_highlight(
        HighlightGroup::Structure,
        HighlightStyle::new().with_fg(Color::Rgb(139, 233, 253)),
    );
    theme.add_highlight(
        HighlightGroup::Typedef,
        HighlightStyle::new().with_fg(Color::Rgb(139, 233, 253)),
    );
}

fn add_dark_preproc(theme: &mut Theme) {
    theme.add_highlight(
        HighlightGroup::PreProc,
        HighlightStyle::new().with_fg(Color::Rgb(255, 184, 108)),
    );
    theme.add_highlight(
        HighlightGroup::Include,
        HighlightStyle::new().with_fg(Color::Rgb(255, 184, 108)),
    );
    theme.add_highlight(
        HighlightGroup::Define,
        HighlightStyle::new().with_fg(Color::Rgb(255, 184, 108)),
    );
    theme.add_highlight(
        HighlightGroup::Macro,
        HighlightStyle::new().with_fg(Color::Rgb(255, 184, 108)),
    );
    theme.add_highlight(
        HighlightGroup::PreCondit,
        HighlightStyle::new().with_fg(Color::Rgb(255, 184, 108)),
    );
}

fn add_dark_special(theme: &mut Theme) {
    theme.add_highlight(
        HighlightGroup::Special,
        HighlightStyle::new().with_fg(Color::Rgb(255, 184, 108)),
    );
    theme.add_highlight(
        HighlightGroup::SpecialChar,
        HighlightStyle::new().with_fg(Color::Rgb(255, 184, 108)),
    );
    theme.add_highlight(
        HighlightGroup::Tag,
        HighlightStyle::new().with_fg(Color::Rgb(255, 184, 108)),
    );
    theme.add_highlight(
        HighlightGroup::Delimiter,
        HighlightStyle::new().with_fg(Color::Rgb(248, 248, 242)),
    );
    theme.add_highlight(
        HighlightGroup::SpecialComment,
        HighlightStyle::new().with_fg(Color::Rgb(98, 114, 164)),
    );
    theme.add_highlight(
        HighlightGroup::Debug,
        HighlightStyle::new().with_fg(Color::Rgb(255, 184, 108)),
    );
    theme.add_highlight(
        HighlightGroup::Underlined,
        HighlightStyle::new().with_underline(),
    );
    theme.add_highlight(
        HighlightGroup::Error,
        HighlightStyle::new().with_fg(Color::Rgb(255, 85, 85)),
    );
    theme.add_highlight(
        HighlightGroup::Todo,
        HighlightStyle::new()
            .with_fg(Color::Rgb(255, 255, 255))
            .with_bold(),
    );
}

fn add_dark_ui(theme: &mut Theme) {
    theme.add_highlight(
        HighlightGroup::Comment,
        HighlightStyle::new()
            .with_fg(Color::Rgb(98, 114, 164))
            .with_italic(),
    );
    theme.add_highlight(
        HighlightGroup::LineNr,
        HighlightStyle::new().with_fg(Color::Rgb(98, 114, 164)),
    );
    theme.add_highlight(
        HighlightGroup::CursorLineNr,
        HighlightStyle::new()
            .with_fg(Color::Rgb(255, 255, 255))
            .with_bold(),
    );
    theme.add_highlight(
        HighlightGroup::StatusLine,
        HighlightStyle::new()
            .with_fg(Color::Rgb(248, 248, 242))
            .with_bg(Color::Rgb(68, 71, 90)),
    );
    theme.add_highlight(
        HighlightGroup::StatusLineNC,
        HighlightStyle::new()
            .with_fg(Color::Rgb(98, 114, 164))
            .with_bg(Color::Rgb(68, 71, 90)),
    );
    theme.add_highlight(
        HighlightGroup::Pmenu,
        HighlightStyle::new()
            .with_fg(Color::Rgb(248, 248, 242))
            .with_bg(Color::Rgb(40, 42, 54)),
    );
    theme.add_highlight(
        HighlightGroup::PmenuSel,
        HighlightStyle::new()
            .with_fg(Color::Rgb(248, 248, 242))
            .with_bg(Color::Rgb(68, 71, 90)),
    );
    theme.add_highlight(
        HighlightGroup::Search,
        HighlightStyle::new()
            .with_fg(Color::Rgb(0, 0, 0))
            .with_bg(Color::Rgb(255, 184, 108)),
    );
    theme.add_highlight(
        HighlightGroup::IncSearch,
        HighlightStyle::new()
            .with_fg(Color::Rgb(0, 0, 0))
            .with_bg(Color::Rgb(255, 184, 108)),
    );
    theme.add_highlight(
        HighlightGroup::MatchParen,
        HighlightStyle::new()
            .with_fg(Color::Rgb(255, 255, 255))
            .with_bg(Color::Rgb(98, 114, 164))
            .with_bold(),
    );
    theme.add_highlight(
        HighlightGroup::Visual,
        HighlightStyle::new().with_bg(Color::Rgb(68, 71, 90)),
    );
}

fn add_dark_diagnostics(theme: &mut Theme) {
    theme.add_highlight(
        HighlightGroup::DiagnosticError,
        HighlightStyle::new()
            .with_fg(Color::Rgb(255, 85, 85))
            .with_underline(),
    );
    theme.add_highlight(
        HighlightGroup::DiagnosticWarn,
        HighlightStyle::new()
            .with_fg(Color::Rgb(255, 184, 108))
            .with_underline(),
    );
    theme.add_highlight(
        HighlightGroup::DiagnosticInfo,
        HighlightStyle::new()
            .with_fg(Color::Rgb(139, 233, 253))
            .with_underline(),
    );
    theme.add_highlight(
        HighlightGroup::DiagnosticHint,
        HighlightStyle::new()
            .with_fg(Color::Rgb(80, 250, 123))
            .with_underline(),
    );
}

fn add_light_syntax(theme: &mut Theme) {
    theme.add_highlight(
        HighlightGroup::String,
        HighlightStyle::new().with_fg(Color::Rgb(0, 128, 0)),
    );
    theme.add_highlight(
        HighlightGroup::Character,
        HighlightStyle::new().with_fg(Color::Rgb(0, 128, 0)),
    );
    theme.add_highlight(
        HighlightGroup::Number,
        HighlightStyle::new().with_fg(Color::Rgb(0, 0, 255)),
    );
    theme.add_highlight(
        HighlightGroup::Boolean,
        HighlightStyle::new().with_fg(Color::Rgb(0, 0, 255)),
    );
    theme.add_highlight(
        HighlightGroup::Float,
        HighlightStyle::new().with_fg(Color::Rgb(0, 0, 255)),
    );
    theme.add_highlight(
        HighlightGroup::Constant,
        HighlightStyle::new().with_fg(Color::Rgb(0, 0, 255)),
    );
    theme.add_highlight(
        HighlightGroup::Function,
        HighlightStyle::new().with_fg(Color::Rgb(0, 0, 128)),
    );
    theme.add_highlight(
        HighlightGroup::Keyword,
        HighlightStyle::new().with_fg(Color::Rgb(128, 0, 128)),
    );
    theme.add_highlight(
        HighlightGroup::Type,
        HighlightStyle::new().with_fg(Color::Rgb(0, 128, 128)),
    );
    theme.add_highlight(
        HighlightGroup::PreProc,
        HighlightStyle::new().with_fg(Color::Rgb(128, 64, 0)),
    );
    theme.add_highlight(
        HighlightGroup::Special,
        HighlightStyle::new().with_fg(Color::Rgb(128, 64, 0)),
    );
    theme.add_highlight(
        HighlightGroup::Error,
        HighlightStyle::new().with_fg(Color::Rgb(255, 0, 0)),
    );
    theme.add_highlight(
        HighlightGroup::Todo,
        HighlightStyle::new()
            .with_fg(Color::Rgb(0, 0, 255))
            .with_bold(),
    );
    theme.add_highlight(
        HighlightGroup::Comment,
        HighlightStyle::new()
            .with_fg(Color::Rgb(128, 128, 128))
            .with_italic(),
    );
}

fn add_light_ui(theme: &mut Theme) {
    theme.add_highlight(
        HighlightGroup::LineNr,
        HighlightStyle::new().with_fg(Color::Rgb(128, 128, 128)),
    );
    theme.add_highlight(
        HighlightGroup::Visual,
        HighlightStyle::new().with_bg(Color::Rgb(200, 200, 200)),
    );
    theme.add_highlight(
        HighlightGroup::Search,
        HighlightStyle::new()
            .with_fg(Color::Rgb(0, 0, 0))
            .with_bg(Color::Rgb(255, 255, 0)),
    );
}

// ---------------------------------------------------------------------------
// Helpers for the new popular built-in themes.
// ---------------------------------------------------------------------------

fn rgb((r, g, b): (u8, u8, u8)) -> Color {
    Color::Rgb(r, g, b)
}

fn fg_style(color: Color) -> HighlightStyle {
    HighlightStyle::new().with_fg(color)
}

fn fg_bold(color: Color) -> HighlightStyle {
    HighlightStyle::new().with_fg(color).with_bold()
}

fn fg_italic(color: Color) -> HighlightStyle {
    HighlightStyle::new().with_fg(color).with_italic()
}

fn bg_style(color: Color) -> HighlightStyle {
    HighlightStyle::new().with_bg(color)
}

fn fg_bg(fg_color: Color, bg_color: Color) -> HighlightStyle {
    HighlightStyle::new().with_fg(fg_color).with_bg(bg_color)
}

fn underlined(color: Color) -> HighlightStyle {
    HighlightStyle::new().with_fg(color).with_underline()
}

fn make_theme(
    name: &str,
    foreground: (u8, u8, u8),
    background: (u8, u8, u8),
    cursor: (u8, u8, u8),
    cursor_line: (u8, u8, u8),
    selection: (u8, u8, u8),
    ansi: [(u8, u8, u8); 16],
) -> Theme {
    Theme::new(name)
        .with_foreground(rgb(foreground))
        .with_background(rgb(background))
        .with_cursor(rgb(cursor))
        .with_cursor_line_bg(rgb(cursor_line))
        .with_selection_bg(rgb(selection))
        .with_palette(Palette::from_ansi(ansi))
}

#[derive(Clone)]
struct CommonColors {
    comment: Color,
    string: Color,
    function: Color,
    keyword: Color,
    type_: Color,
    constant: Color,
    identifier: Color,
    statement: Color,
    preproc: Color,
    special: Color,
    underlined: Color,
    error: Color,
    todo: Color,
    line_nr: Color,
    cursor_line: Color,
    visual: Color,
    search_fg: Color,
    search_bg: Color,
    inc_search_fg: Color,
    inc_search_bg: Color,
    pmenu_fg: Color,
    pmenu_bg: Color,
    status_line_fg: Color,
    status_line_bg: Color,
}

fn apply_common_highlights(
    theme: &mut Theme,
    foreground: Color,
    background: Color,
    c: &CommonColors,
) {
    let c = c.clone();
    theme.add_highlight(Normal, fg_bg(foreground, background));
    theme.add_highlight(Comment, fg_italic(c.comment));
    theme.add_highlight(String, fg_style(c.string));
    theme.add_highlight(Function, fg_style(c.function));
    theme.add_highlight(Keyword, fg_style(c.keyword));
    theme.add_highlight(Type, fg_style(c.type_));
    theme.add_highlight(Constant, fg_style(c.constant));
    theme.add_highlight(Identifier, fg_style(c.identifier));
    theme.add_highlight(Statement, fg_style(c.statement));
    theme.add_highlight(PreProc, fg_style(c.preproc));
    theme.add_highlight(Special, fg_style(c.special));
    theme.add_highlight(Underlined, underlined(c.underlined));
    theme.add_highlight(Error, fg_style(c.error));
    theme.add_highlight(Todo, fg_bold(c.todo));
    theme.add_highlight(LineNr, fg_style(c.line_nr));
    theme.add_highlight(CursorLine, bg_style(c.cursor_line));
    theme.add_highlight(Visual, bg_style(c.visual));
    theme.add_highlight(Search, fg_bg(c.search_fg, c.search_bg));
    theme.add_highlight(IncSearch, fg_bg(c.inc_search_fg, c.inc_search_bg));
    theme.add_highlight(Pmenu, fg_bg(c.pmenu_fg, c.pmenu_bg));
    theme.add_highlight(StatusLine, fg_bg(c.status_line_fg, c.status_line_bg));
}

/// The Gruvbox Dark theme.
pub fn gruvbox_dark() -> Theme {
    let fg = rgb((235, 219, 178));
    let bg = rgb((40, 40, 40));
    let mut theme = make_theme(
        "gruvbox_dark",
        (235, 219, 178),
        (40, 40, 40),
        (250, 189, 47),
        (50, 48, 47),
        (102, 92, 84),
        [
            (40, 40, 40),
            (204, 36, 29),
            (152, 151, 26),
            (215, 153, 33),
            (69, 133, 136),
            (177, 98, 134),
            (104, 157, 106),
            (168, 153, 132),
            (146, 131, 116),
            (251, 73, 52),
            (184, 187, 38),
            (250, 189, 47),
            (131, 165, 152),
            (211, 134, 155),
            (142, 192, 124),
            (235, 219, 178),
        ],
    );

    apply_common_highlights(
        &mut theme,
        fg,
        bg,
        &CommonColors {
            comment: rgb((146, 131, 116)),
            string: rgb((184, 187, 38)),
            function: rgb((184, 187, 38)),
            keyword: rgb((251, 73, 52)),
            type_: rgb((250, 189, 47)),
            constant: rgb((211, 134, 155)),
            identifier: rgb((131, 165, 152)),
            statement: rgb((251, 73, 52)),
            preproc: rgb((142, 192, 124)),
            special: rgb((215, 153, 33)),
            underlined: rgb((131, 165, 152)),
            error: rgb((251, 73, 52)),
            todo: rgb((250, 189, 47)),
            line_nr: rgb((168, 153, 132)),
            cursor_line: rgb((50, 48, 47)),
            visual: rgb((102, 92, 84)),
            search_fg: rgb((40, 40, 40)),
            search_bg: rgb((250, 189, 47)),
            inc_search_fg: rgb((40, 40, 40)),
            inc_search_bg: rgb((250, 189, 47)),
            pmenu_fg: rgb((235, 219, 178)),
            pmenu_bg: rgb((80, 73, 69)),
            status_line_fg: rgb((235, 219, 178)),
            status_line_bg: rgb((80, 73, 69)),
        },
    );

    theme
}

/// The Gruvbox Light theme.
pub fn gruvbox_light() -> Theme {
    let fg = rgb((60, 56, 54));
    let bg = rgb((251, 241, 199));
    let mut theme = make_theme(
        "gruvbox_light",
        (60, 56, 54),
        (251, 241, 199),
        (181, 118, 20),
        (242, 229, 188),
        (213, 196, 161),
        [
            (251, 241, 199),
            (204, 36, 29),
            (152, 151, 26),
            (215, 153, 33),
            (69, 133, 136),
            (177, 98, 134),
            (104, 157, 106),
            (124, 111, 100),
            (146, 131, 116),
            (157, 0, 6),
            (121, 116, 14),
            (181, 118, 20),
            (7, 102, 120),
            (143, 63, 113),
            (66, 123, 88),
            (60, 56, 54),
        ],
    );

    apply_common_highlights(
        &mut theme,
        fg,
        bg,
        &CommonColors {
            comment: rgb((146, 131, 116)),
            string: rgb((121, 116, 14)),
            function: rgb((121, 116, 14)),
            keyword: rgb((157, 0, 6)),
            type_: rgb((181, 118, 20)),
            constant: rgb((143, 63, 113)),
            identifier: rgb((7, 102, 120)),
            statement: rgb((157, 0, 6)),
            preproc: rgb((66, 123, 88)),
            special: rgb((181, 118, 20)),
            underlined: rgb((7, 102, 120)),
            error: rgb((157, 0, 6)),
            todo: rgb((181, 118, 20)),
            line_nr: rgb((124, 111, 100)),
            cursor_line: rgb((242, 229, 188)),
            visual: rgb((213, 196, 161)),
            search_fg: rgb((60, 56, 54)),
            search_bg: rgb((181, 118, 20)),
            inc_search_fg: rgb((60, 56, 54)),
            inc_search_bg: rgb((181, 118, 20)),
            pmenu_fg: rgb((60, 56, 54)),
            pmenu_bg: rgb((242, 229, 188)),
            status_line_fg: rgb((60, 56, 54)),
            status_line_bg: rgb((242, 229, 188)),
        },
    );

    theme
}

/// The Nord theme.
pub fn nord() -> Theme {
    let fg = rgb((216, 222, 233));
    let bg = rgb((46, 52, 64));
    let mut theme = make_theme(
        "nord",
        (216, 222, 233),
        (46, 52, 64),
        (136, 192, 208),
        (59, 66, 82),
        (67, 76, 94),
        [
            (59, 66, 82),
            (191, 97, 106),
            (163, 190, 140),
            (235, 203, 139),
            (129, 161, 193),
            (180, 142, 173),
            (136, 192, 208),
            (229, 233, 240),
            (76, 86, 106),
            (191, 97, 106),
            (163, 190, 140),
            (235, 203, 139),
            (129, 161, 193),
            (180, 142, 173),
            (143, 188, 187),
            (236, 239, 244),
        ],
    );

    apply_common_highlights(
        &mut theme,
        fg,
        bg,
        &CommonColors {
            comment: rgb((97, 110, 136)),
            string: rgb((163, 190, 140)),
            function: rgb((136, 192, 208)),
            keyword: rgb((129, 161, 193)),
            type_: rgb((129, 161, 193)),
            constant: rgb((180, 142, 173)),
            identifier: rgb((216, 222, 233)),
            statement: rgb((129, 161, 193)),
            preproc: rgb((180, 142, 173)),
            special: rgb((136, 192, 208)),
            underlined: rgb((129, 161, 193)),
            error: rgb((191, 97, 106)),
            todo: rgb((235, 203, 139)),
            line_nr: rgb((76, 86, 106)),
            cursor_line: rgb((59, 66, 82)),
            visual: rgb((67, 76, 94)),
            search_fg: rgb((46, 52, 64)),
            search_bg: rgb((235, 203, 139)),
            inc_search_fg: rgb((46, 52, 64)),
            inc_search_bg: rgb((235, 203, 139)),
            pmenu_fg: rgb((216, 222, 233)),
            pmenu_bg: rgb((59, 66, 82)),
            status_line_fg: rgb((216, 222, 233)),
            status_line_bg: rgb((59, 66, 82)),
        },
    );

    theme
}

/// The Solarized Dark theme.
pub fn solarized_dark() -> Theme {
    let fg = rgb((131, 148, 150));
    let bg = rgb((0, 43, 54));
    let mut theme = make_theme(
        "solarized_dark",
        (131, 148, 150),
        (0, 43, 54),
        (147, 161, 161),
        (7, 54, 66),
        (7, 54, 66),
        [
            (7, 54, 66),
            (220, 50, 47),
            (133, 153, 0),
            (181, 137, 0),
            (38, 139, 210),
            (211, 54, 130),
            (42, 161, 152),
            (238, 232, 213),
            (0, 43, 54),
            (203, 75, 22),
            (88, 110, 117),
            (101, 123, 131),
            (131, 148, 150),
            (108, 113, 196),
            (147, 161, 161),
            (253, 246, 227),
        ],
    );

    apply_common_highlights(
        &mut theme,
        fg,
        bg,
        &CommonColors {
            comment: rgb((88, 110, 117)),
            string: rgb((42, 161, 152)),
            function: rgb((38, 139, 210)),
            keyword: rgb((133, 153, 0)),
            type_: rgb((181, 137, 0)),
            constant: rgb((211, 54, 130)),
            identifier: rgb((38, 139, 210)),
            statement: rgb((133, 153, 0)),
            preproc: rgb((203, 75, 22)),
            special: rgb((203, 75, 22)),
            underlined: rgb((38, 139, 210)),
            error: rgb((220, 50, 47)),
            todo: rgb((211, 54, 130)),
            line_nr: rgb((88, 110, 117)),
            cursor_line: rgb((7, 54, 66)),
            visual: rgb((7, 54, 66)),
            search_fg: rgb((0, 43, 54)),
            search_bg: rgb((181, 137, 0)),
            inc_search_fg: rgb((0, 43, 54)),
            inc_search_bg: rgb((181, 137, 0)),
            pmenu_fg: rgb((131, 148, 150)),
            pmenu_bg: rgb((7, 54, 66)),
            status_line_fg: rgb((147, 161, 161)),
            status_line_bg: rgb((7, 54, 66)),
        },
    );

    theme
}

/// The Solarized Light theme.
pub fn solarized_light() -> Theme {
    let fg = rgb((101, 123, 131));
    let bg = rgb((253, 246, 227));
    let mut theme = make_theme(
        "solarized_light",
        (101, 123, 131),
        (253, 246, 227),
        (101, 123, 131),
        (238, 232, 213),
        (238, 232, 213),
        [
            (7, 54, 66),
            (220, 50, 47),
            (133, 153, 0),
            (181, 137, 0),
            (38, 139, 210),
            (211, 54, 130),
            (42, 161, 152),
            (238, 232, 213),
            (0, 43, 54),
            (203, 75, 22),
            (88, 110, 117),
            (101, 123, 131),
            (131, 148, 150),
            (108, 113, 196),
            (147, 161, 161),
            (253, 246, 227),
        ],
    );

    apply_common_highlights(
        &mut theme,
        fg,
        bg,
        &CommonColors {
            comment: rgb((147, 161, 161)),
            string: rgb((42, 161, 152)),
            function: rgb((38, 139, 210)),
            keyword: rgb((133, 153, 0)),
            type_: rgb((181, 137, 0)),
            constant: rgb((211, 54, 130)),
            identifier: rgb((38, 139, 210)),
            statement: rgb((133, 153, 0)),
            preproc: rgb((203, 75, 22)),
            special: rgb((203, 75, 22)),
            underlined: rgb((38, 139, 210)),
            error: rgb((220, 50, 47)),
            todo: rgb((211, 54, 130)),
            line_nr: rgb((147, 161, 161)),
            cursor_line: rgb((238, 232, 213)),
            visual: rgb((238, 232, 213)),
            search_fg: rgb((253, 246, 227)),
            search_bg: rgb((181, 137, 0)),
            inc_search_fg: rgb((253, 246, 227)),
            inc_search_bg: rgb((181, 137, 0)),
            pmenu_fg: rgb((101, 123, 131)),
            pmenu_bg: rgb((238, 232, 213)),
            status_line_fg: rgb((101, 123, 131)),
            status_line_bg: rgb((238, 232, 213)),
        },
    );

    theme
}

/// The One Dark theme.
pub fn one_dark() -> Theme {
    let fg = rgb((171, 178, 191));
    let bg = rgb((40, 44, 52));
    let mut theme = make_theme(
        "one_dark",
        (171, 178, 191),
        (40, 44, 52),
        (82, 139, 255),
        (44, 49, 60),
        (62, 68, 81),
        [
            (40, 44, 52),
            (224, 108, 117),
            (152, 195, 121),
            (229, 192, 123),
            (97, 175, 239),
            (198, 120, 221),
            (86, 182, 194),
            (171, 178, 191),
            (84, 88, 98),
            (224, 108, 117),
            (152, 195, 121),
            (209, 154, 102),
            (97, 175, 239),
            (198, 120, 221),
            (86, 182, 194),
            (255, 255, 255),
        ],
    );

    apply_common_highlights(
        &mut theme,
        fg,
        bg,
        &CommonColors {
            comment: rgb((92, 99, 112)),
            string: rgb((152, 195, 121)),
            function: rgb((97, 175, 239)),
            keyword: rgb((198, 120, 221)),
            type_: rgb((229, 192, 123)),
            constant: rgb((209, 154, 102)),
            identifier: rgb((224, 108, 117)),
            statement: rgb((198, 120, 221)),
            preproc: rgb((198, 120, 221)),
            special: rgb((86, 182, 194)),
            underlined: rgb((97, 175, 239)),
            error: rgb((224, 108, 117)),
            todo: rgb((229, 192, 123)),
            line_nr: rgb((75, 82, 99)),
            cursor_line: rgb((44, 49, 60)),
            visual: rgb((62, 68, 81)),
            search_fg: rgb((40, 44, 52)),
            search_bg: rgb((229, 192, 123)),
            inc_search_fg: rgb((40, 44, 52)),
            inc_search_bg: rgb((229, 192, 123)),
            pmenu_fg: rgb((171, 178, 191)),
            pmenu_bg: rgb((33, 37, 43)),
            status_line_fg: rgb((171, 178, 191)),
            status_line_bg: rgb((33, 37, 43)),
        },
    );

    theme
}

/// The Catppuccin Mocha theme.
pub fn catppuccin_mocha() -> Theme {
    let fg = rgb((205, 214, 244));
    let bg = rgb((30, 30, 46));
    let mut theme = make_theme(
        "catppuccin_mocha",
        (205, 214, 244),
        (30, 30, 46),
        (245, 224, 220),
        (49, 50, 68),
        (53, 55, 73),
        [
            (69, 71, 90),
            (243, 139, 168),
            (166, 227, 161),
            (249, 226, 175),
            (137, 180, 250),
            (245, 194, 231),
            (148, 226, 213),
            (186, 194, 222),
            (88, 91, 112),
            (243, 139, 168),
            (166, 227, 161),
            (249, 226, 175),
            (137, 180, 250),
            (245, 194, 231),
            (137, 220, 235),
            (166, 173, 200),
        ],
    );

    apply_common_highlights(
        &mut theme,
        fg,
        bg,
        &CommonColors {
            comment: rgb((108, 112, 134)),
            string: rgb((166, 227, 161)),
            function: rgb((137, 180, 250)),
            keyword: rgb((243, 139, 168)),
            type_: rgb((249, 226, 175)),
            constant: rgb((250, 183, 135)),
            identifier: rgb((242, 205, 205)),
            statement: rgb((243, 139, 168)),
            preproc: rgb((245, 194, 231)),
            special: rgb((203, 166, 247)),
            underlined: rgb((137, 180, 250)),
            error: rgb((243, 139, 168)),
            todo: rgb((249, 226, 175)),
            line_nr: rgb((108, 112, 134)),
            cursor_line: rgb((49, 50, 68)),
            visual: rgb((53, 55, 73)),
            search_fg: rgb((30, 30, 46)),
            search_bg: rgb((249, 226, 175)),
            inc_search_fg: rgb((30, 30, 46)),
            inc_search_bg: rgb((249, 226, 175)),
            pmenu_fg: rgb((205, 214, 244)),
            pmenu_bg: rgb((49, 50, 68)),
            status_line_fg: rgb((205, 214, 244)),
            status_line_bg: rgb((49, 50, 68)),
        },
    );

    theme
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::loader::ThemeFile;
    use crate::theme::Theme;

    const REQUIRED_GROUPS: &[HighlightGroup] = &[
        Normal, Comment, String, Function, Keyword, Type, Constant, Identifier, Statement, PreProc,
        Special, Underlined, Error, Todo, LineNr, CursorLine, Visual, Search, IncSearch, Pmenu,
        StatusLine,
    ];

    #[test]
    fn builtin_list_contains_all_themes() {
        let names = Theme::builtin_names();
        assert!(names.contains(&"default_dark"));
        assert!(names.contains(&"gruvbox_dark"));
        assert!(names.contains(&"catppuccin_mocha"));
        assert_eq!(names.len(), 9);
    }

    #[test]
    fn builtin_lookup_is_case_insensitive() {
        let theme = Theme::builtin("GRUVBOX_DARK").unwrap();
        assert_eq!(theme.name, "gruvbox_dark");
    }

    #[test]
    fn unknown_builtin_returns_none() {
        assert!(Theme::builtin("not_a_theme").is_none());
    }

    #[test]
    fn all_builtins_have_required_colors() {
        for name in Theme::builtin_names() {
            let theme = Theme::builtin(name).unwrap();

            assert_eq!(theme.palette.named.len(), 16, "{name}: palette size");
            assert_ne!(
                theme.foreground,
                Color::Rgb(255, 255, 255),
                "{name}: foreground should be set"
            );
            assert_ne!(
                theme.background,
                Color::Rgb(0, 0, 0),
                "{name}: background should be set"
            );
            assert_ne!(
                theme.cursor,
                Color::Rgb(255, 255, 255),
                "{name}: cursor should be set"
            );
            assert_ne!(
                theme.cursor_line_bg,
                Color::Rgb(40, 40, 40),
                "{name}: cursor_line_bg should be set"
            );
            assert_ne!(
                theme.selection_bg,
                Color::Rgb(80, 80, 80),
                "{name}: selection_bg should be set"
            );
        }
    }

    #[test]
    fn all_builtins_have_required_highlights() {
        for name in Theme::builtin_names() {
            let theme = Theme::builtin(name).unwrap();
            for group in REQUIRED_GROUPS {
                assert!(
                    theme.get(*group).is_some(),
                    "{name}: missing highlight group {group:?}"
                );
            }
        }
    }

    #[test]
    fn all_builtins_roundtrip_through_theme_file() {
        for name in Theme::builtin_names() {
            let original = Theme::builtin(name).unwrap();
            let file = ThemeFile::from(&original);
            let toml = toml::to_string(&file).unwrap();
            let parsed: ThemeFile = toml::from_str(&toml).unwrap();
            let roundtripped = parsed.into_theme();
            assert_eq!(
                original, roundtripped,
                "{name}: theme did not round-trip through ThemeFile"
            );
        }
    }

    #[test]
    fn default_dark_exists() {
        let theme = default_dark();
        assert_eq!(theme.name, "default_dark");
        assert!(theme.get(HighlightGroup::Comment).is_some());
        assert!(theme.get(HighlightGroup::String).is_some());
    }

    #[test]
    fn default_light_exists() {
        let theme = default_light();
        assert_eq!(theme.name, "default_light");
        assert!(theme.get(HighlightGroup::Comment).is_some());
    }
}
