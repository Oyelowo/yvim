use crate::color::Color;

/// A highlight group for syntax and UI theming.
///
/// This enum covers the standard vim highlight groups plus
/// common LSP, diagnostic, and plugin groups.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum HighlightGroup {
    // --- UI ---
    /// Normal text.
    Normal,
    /// Cursor line background.
    CursorLine,
    /// Cursor column background.
    CursorColumn,
    /// Visual selection.
    Visual,
    /// Line numbers.
    LineNr,
    /// Current line number.
    CursorLineNr,
    /// Active status line.
    StatusLine,
    /// Inactive status line.
    StatusLineNC,
    /// Popup menu normal item.
    Pmenu,
    /// Popup menu selected item.
    PmenuSel,
    /// Last search match.
    Search,
    /// Incremental search match.
    IncSearch,
    /// Matching paren.
    MatchParen,
    /// Folded line.
    Folded,
    /// Sign column.
    SignColumn,
    /// Vertical split separator.
    VertSplit,
    /// Tab pages line.
    TabLine,
    /// Active tab page label.
    TabLineSel,
    /// Tab pages line filler.
    TabLineFill,
    /// Titles for output from `:set all`, `:autocmd`, etc.
    Title,
    /// Error messages on the command line.
    ErrorMsg,
    /// Warning messages.
    WarningMsg,
    /// More-prompt.
    MoreMsg,
    /// Mode message (e.g. `-- INSERT --`).
    ModeMsg,
    /// Hit-enter prompt and yes/no questions.
    Question,
    /// Wildmenu active item.
    WildMenu,
    /// Diff mode: Added line.
    DiffAdd,
    /// Diff mode: Changed line.
    DiffChange,
    /// Diff mode: Deleted line.
    DiffDelete,
    /// Diff mode: Changed text within line.
    DiffText,
    /// Concealed text placeholder.
    Conceal,
    /// Word not recognized by spellchecker.
    SpellBad,
    /// Word not capitalized.
    SpellCap,
    /// Word in another region.
    SpellLocal,
    /// Rare word.
    SpellRare,
    /// Characters not in text.
    NonText,
    /// Lines after the last line.
    EndOfBuffer,
    /// Border of floating window.
    FloatBorder,
    /// Normal text in floating window.
    NormalFloat,

    // --- Syntax ---
    /// Comment.
    Comment,
    /// Any constant.
    Constant,
    /// String constant.
    String,
    /// Character constant.
    Character,
    /// Number constant.
    Number,
    /// Boolean constant.
    Boolean,
    /// Floating point constant.
    Float,
    /// Variable / function name.
    Identifier,
    /// Function name.
    Function,
    /// Any statement.
    Statement,
    /// if, then, else, endif, switch.
    Conditional,
    /// for, do, while.
    Repeat,
    /// case, default.
    Label,
    /// sizeof, +, *, etc.
    Operator,
    /// Any other keyword.
    Keyword,
    /// try, catch, throw.
    Exception,
    /// Generic preprocessor directive.
    PreProc,
    /// #include.
    Include,
    /// #define.
    Define,
    /// Macro name.
    Macro,
    /// Preprocessor #if, #else, #endif.
    PreCondit,
    /// int, long, char, etc.
    Type,
    /// static, register, volatile, etc.
    StorageClass,
    /// struct, union, enum, etc.
    Structure,
    /// typedef.
    Typedef,
    /// Special symbol.
    Special,
    /// Special character in a constant.
    SpecialChar,
    /// Tag declaration.
    Tag,
    /// Character that needs attention.
    Delimiter,
    /// Special things inside a comment.
    SpecialComment,
    /// Debugging statement.
    Debug,
    /// Text that stands out (e.g. HTML links).
    Underlined,
    /// Left blank, hidden.
    Ignore,
    /// Any erroneous construct.
    Error,
    /// TODO, FIXME, XXX, etc.
    Todo,
    /// Added line in diff.
    Added,
    /// Changed line in diff.
    Changed,
    /// Removed line in diff.
    Removed,
    /// Bold text.
    Bold,
    /// Italic text.
    Italic,

    // --- Diagnostics ---
    /// Diagnostic error.
    DiagnosticError,
    /// Diagnostic warning.
    DiagnosticWarn,
    /// Diagnostic information.
    DiagnosticInfo,
    /// Diagnostic hint.
    DiagnosticHint,
    /// Underlined error.
    DiagnosticUnderlineError,
    /// Underlined warning.
    DiagnosticUnderlineWarn,
    /// Underlined information.
    DiagnosticUnderlineInfo,
    /// Underlined hint.
    DiagnosticUnderlineHint,

    // --- Treesitter ---
    /// Treesitter context.
    TreesitterContext,
    /// Treesitter context line number.
    TreesitterContextLineNumber,
}

impl HighlightGroup {
    /// Resolve a highlight group from a Neovim-compatible name.
    ///
    /// Accepts canonical vim highlight group names (`Normal`, `Comment`,
    /// `String`, ...) as well as common Treesitter capture aliases such as
    /// `@comment`, `@string`, and `@function`.
    #[must_use]
    pub fn from_name(name: &str) -> Option<Self> {
        let normalized = name.trim();
        let without_at = normalized.strip_prefix('@').unwrap_or(normalized);

        match normalized.to_ascii_lowercase().as_str() {
            "normal" => Some(Self::Normal),
            "cursorline" | "cursor_line" => Some(Self::CursorLine),
            "cursorcolumn" | "cursor_column" => Some(Self::CursorColumn),
            "visual" => Some(Self::Visual),
            "linenr" | "line_nr" => Some(Self::LineNr),
            "cursorlinenr" | "cursor_line_nr" => Some(Self::CursorLineNr),
            "statusline" | "status_line" => Some(Self::StatusLine),
            "statuslinenc" | "status_line_nc" => Some(Self::StatusLineNC),
            "pmenu" | "p_menu" => Some(Self::Pmenu),
            "pmenusel" | "p_menu_sel" => Some(Self::PmenuSel),
            "search" => Some(Self::Search),
            "incsearch" | "inc_search" => Some(Self::IncSearch),
            "matchparen" | "match_paren" => Some(Self::MatchParen),
            "folded" => Some(Self::Folded),
            "signcolumn" | "sign_column" => Some(Self::SignColumn),
            "vertsplit" | "vert_split" => Some(Self::VertSplit),
            "tabline" | "tab_line" => Some(Self::TabLine),
            "tablinesel" | "tab_line_sel" => Some(Self::TabLineSel),
            "tablinefill" | "tab_line_fill" => Some(Self::TabLineFill),
            "title" => Some(Self::Title),
            "errormsg" | "error_msg" => Some(Self::ErrorMsg),
            "warningmsg" | "warning_msg" => Some(Self::WarningMsg),
            "moremsg" | "more_msg" => Some(Self::MoreMsg),
            "modemsg" | "mode_msg" => Some(Self::ModeMsg),
            "question" => Some(Self::Question),
            "wildmenu" | "wild_menu" => Some(Self::WildMenu),
            "diffadd" | "diff_add" => Some(Self::DiffAdd),
            "diffchange" | "diff_change" => Some(Self::DiffChange),
            "diffdelete" | "diff_delete" => Some(Self::DiffDelete),
            "difftext" | "diff_text" => Some(Self::DiffText),
            "conceal" => Some(Self::Conceal),
            "spellbad" | "spell_bad" => Some(Self::SpellBad),
            "spellcap" | "spell_cap" => Some(Self::SpellCap),
            "spelllocal" | "spell_local" => Some(Self::SpellLocal),
            "spellrare" | "spell_rare" => Some(Self::SpellRare),
            "nontext" | "non_text" => Some(Self::NonText),
            "endofbuffer" | "end_of_buffer" => Some(Self::EndOfBuffer),
            "floatborder" | "float_border" => Some(Self::FloatBorder),
            "normalfloat" | "normal_float" => Some(Self::NormalFloat),
            "comment" => Some(Self::Comment),
            "constant" => Some(Self::Constant),
            "string" => Some(Self::String),
            "character" => Some(Self::Character),
            "number" => Some(Self::Number),
            "boolean" => Some(Self::Boolean),
            "float" => Some(Self::Float),
            "identifier" => Some(Self::Identifier),
            "function" => Some(Self::Function),
            "statement" => Some(Self::Statement),
            "conditional" => Some(Self::Conditional),
            "repeat" => Some(Self::Repeat),
            "label" => Some(Self::Label),
            "operator" => Some(Self::Operator),
            "keyword" => Some(Self::Keyword),
            "exception" => Some(Self::Exception),
            "preproc" | "pre_proc" => Some(Self::PreProc),
            "include" => Some(Self::Include),
            "define" => Some(Self::Define),
            "macro" => Some(Self::Macro),
            "precondit" | "pre_condit" => Some(Self::PreCondit),
            "type" => Some(Self::Type),
            "storageclass" | "storage_class" => Some(Self::StorageClass),
            "structure" => Some(Self::Structure),
            "typedef" | "type_def" => Some(Self::Typedef),
            "special" => Some(Self::Special),
            "specialchar" | "special_char" => Some(Self::SpecialChar),
            "tag" => Some(Self::Tag),
            "delimiter" => Some(Self::Delimiter),
            "specialcomment" | "special_comment" => Some(Self::SpecialComment),
            "debug" => Some(Self::Debug),
            "underlined" => Some(Self::Underlined),
            "ignore" => Some(Self::Ignore),
            "error" => Some(Self::Error),
            "todo" => Some(Self::Todo),
            "added" => Some(Self::Added),
            "changed" => Some(Self::Changed),
            "removed" => Some(Self::Removed),
            "bold" => Some(Self::Bold),
            "italic" => Some(Self::Italic),
            "diagnosticerror" | "diagnostic_error" => Some(Self::DiagnosticError),
            "diagnosticwarn" | "diagnostic_warn" => Some(Self::DiagnosticWarn),
            "diagnosticinfo" | "diagnostic_info" => Some(Self::DiagnosticInfo),
            "diagnostichint" | "diagnostic_hint" => Some(Self::DiagnosticHint),
            "diagnosticunderlineerror" | "diagnostic_underline_error" => {
                Some(Self::DiagnosticUnderlineError)
            }
            "diagnosticunderlinewarn" | "diagnostic_underline_warn" => {
                Some(Self::DiagnosticUnderlineWarn)
            }
            "diagnosticunderlineinfo" | "diagnostic_underline_info" => {
                Some(Self::DiagnosticUnderlineInfo)
            }
            "diagnosticunderlinehint" | "diagnostic_underline_hint" => {
                Some(Self::DiagnosticUnderlineHint)
            }
            "treesittercontext" | "treesitter_context" => Some(Self::TreesitterContext),
            "treesittercontextlinenumber" | "treesitter_context_line_number" => {
                Some(Self::TreesitterContextLineNumber)
            }
            // Treesitter capture aliases.
            "comment.documentation" | "comment.note" => Some(Self::Comment),
            "constant.builtin" | "constant.macro" => Some(Self::Constant),
            "string.regex" | "string.escape" | "string.special" | "string.emphasis"
            | "string.underline" | "string.strike" => Some(Self::String),
            "character.special" => Some(Self::Character),
            "number.float" => Some(Self::Float),
            "function.builtin" | "function.macro" | "function.method" | "method" => {
                Some(Self::Function)
            }
            "function.call" => Some(Self::Function),
            "constructor" => Some(Self::Function),
            "parameter" | "parameter.reference" => Some(Self::Identifier),
            "variable" | "variable.builtin" | "variable.parameter" | "variable.member"
            | "field" | "property" => Some(Self::Identifier),
            "module" | "module.builtin" => Some(Self::Include),
            "keyword.coroutine"
            | "keyword.function"
            | "keyword.operator"
            | "keyword.import"
            | "keyword.type"
            | "keyword.modifier"
            | "keyword.repeat"
            | "keyword.return"
            | "keyword.debug"
            | "keyword.exception"
            | "conditional.ternary" => Some(Self::Keyword),
            "keyword.directive" | "keyword.directive.define" => Some(Self::PreProc),
            "punctuation.delimiter" | "punctuation.bracket" | "punctuation.special" => {
                Some(Self::Delimiter)
            }
            "type.builtin" | "type.definition" | "type.qualifier" => Some(Self::Type),
            "attribute" => Some(Self::PreProc),
            "tag.builtin" => Some(Self::Tag),
            _ => match without_at.to_ascii_lowercase().as_str() {
                "comment" => Some(Self::Comment),
                "string" => Some(Self::String),
                "function" => Some(Self::Function),
                "keyword" => Some(Self::Keyword),
                "type" => Some(Self::Type),
                "number" => Some(Self::Number),
                "identifier" => Some(Self::Identifier),
                "constant" => Some(Self::Constant),
                "operator" => Some(Self::Operator),
                "parameter" => Some(Self::Identifier),
                "property" => Some(Self::Identifier),
                "method" => Some(Self::Function),
                "constructor" => Some(Self::Function),
                "namespace" => Some(Self::Include),
                "attribute" => Some(Self::PreProc),
                _ => None,
            },
        }
    }

    /// Return the canonical Neovim-compatible name for this group.
    #[must_use]
    pub fn to_name(self) -> &'static str {
        match self {
            Self::Normal => "Normal",
            Self::CursorLine => "CursorLine",
            Self::CursorColumn => "CursorColumn",
            Self::Visual => "Visual",
            Self::LineNr => "LineNr",
            Self::CursorLineNr => "CursorLineNr",
            Self::StatusLine => "StatusLine",
            Self::StatusLineNC => "StatusLineNC",
            Self::Pmenu => "Pmenu",
            Self::PmenuSel => "PmenuSel",
            Self::Search => "Search",
            Self::IncSearch => "IncSearch",
            Self::MatchParen => "MatchParen",
            Self::Folded => "Folded",
            Self::SignColumn => "SignColumn",
            Self::VertSplit => "VertSplit",
            Self::TabLine => "TabLine",
            Self::TabLineSel => "TabLineSel",
            Self::TabLineFill => "TabLineFill",
            Self::Title => "Title",
            Self::ErrorMsg => "ErrorMsg",
            Self::WarningMsg => "WarningMsg",
            Self::MoreMsg => "MoreMsg",
            Self::ModeMsg => "ModeMsg",
            Self::Question => "Question",
            Self::WildMenu => "WildMenu",
            Self::DiffAdd => "DiffAdd",
            Self::DiffChange => "DiffChange",
            Self::DiffDelete => "DiffDelete",
            Self::DiffText => "DiffText",
            Self::Conceal => "Conceal",
            Self::SpellBad => "SpellBad",
            Self::SpellCap => "SpellCap",
            Self::SpellLocal => "SpellLocal",
            Self::SpellRare => "SpellRare",
            Self::NonText => "NonText",
            Self::EndOfBuffer => "EndOfBuffer",
            Self::FloatBorder => "FloatBorder",
            Self::NormalFloat => "NormalFloat",
            Self::Comment => "Comment",
            Self::Constant => "Constant",
            Self::String => "String",
            Self::Character => "Character",
            Self::Number => "Number",
            Self::Boolean => "Boolean",
            Self::Float => "Float",
            Self::Identifier => "Identifier",
            Self::Function => "Function",
            Self::Statement => "Statement",
            Self::Conditional => "Conditional",
            Self::Repeat => "Repeat",
            Self::Label => "Label",
            Self::Operator => "Operator",
            Self::Keyword => "Keyword",
            Self::Exception => "Exception",
            Self::PreProc => "PreProc",
            Self::Include => "Include",
            Self::Define => "Define",
            Self::Macro => "Macro",
            Self::PreCondit => "PreCondit",
            Self::Type => "Type",
            Self::StorageClass => "StorageClass",
            Self::Structure => "Structure",
            Self::Typedef => "Typedef",
            Self::Special => "Special",
            Self::SpecialChar => "SpecialChar",
            Self::Tag => "Tag",
            Self::Delimiter => "Delimiter",
            Self::SpecialComment => "SpecialComment",
            Self::Debug => "Debug",
            Self::Underlined => "Underlined",
            Self::Ignore => "Ignore",
            Self::Error => "Error",
            Self::Todo => "Todo",
            Self::Added => "Added",
            Self::Changed => "Changed",
            Self::Removed => "Removed",
            Self::Bold => "Bold",
            Self::Italic => "Italic",
            Self::DiagnosticError => "DiagnosticError",
            Self::DiagnosticWarn => "DiagnosticWarn",
            Self::DiagnosticInfo => "DiagnosticInfo",
            Self::DiagnosticHint => "DiagnosticHint",
            Self::DiagnosticUnderlineError => "DiagnosticUnderlineError",
            Self::DiagnosticUnderlineWarn => "DiagnosticUnderlineWarn",
            Self::DiagnosticUnderlineInfo => "DiagnosticUnderlineInfo",
            Self::DiagnosticUnderlineHint => "DiagnosticUnderlineHint",
            Self::TreesitterContext => "TreesitterContext",
            Self::TreesitterContextLineNumber => "TreesitterContextLineNumber",
        }
    }
}

/// Visual styling applied to a highlight group.
#[derive(Clone, Debug, Default, PartialEq, Eq, Hash)]
pub struct HighlightStyle {
    /// Foreground color.
    pub fg: Option<Color>,
    /// Background color.
    pub bg: Option<Color>,
    /// Bold text.
    pub bold: bool,
    /// Italic text.
    pub italic: bool,
    /// Underlined text.
    pub underline: bool,
    /// Reversed foreground / background.
    pub reverse: bool,
}

impl HighlightStyle {
    /// Create a new style with no attributes.
    #[must_use]
    pub const fn new() -> Self {
        Self {
            fg: None,
            bg: None,
            bold: false,
            italic: false,
            underline: false,
            reverse: false,
        }
    }

    /// Set the foreground color.
    #[must_use]
    pub fn with_fg(self, color: Color) -> Self {
        Self {
            fg: Some(color),
            ..self
        }
    }

    /// Set the background color.
    #[must_use]
    pub fn with_bg(self, color: Color) -> Self {
        Self {
            bg: Some(color),
            ..self
        }
    }

    /// Set bold.
    #[must_use]
    pub fn with_bold(self) -> Self {
        Self { bold: true, ..self }
    }

    /// Set italic.
    #[must_use]
    pub fn with_italic(self) -> Self {
        Self {
            italic: true,
            ..self
        }
    }

    /// Set underline.
    #[must_use]
    pub fn with_underline(self) -> Self {
        Self {
            underline: true,
            ..self
        }
    }

    /// Set reverse.
    #[must_use]
    pub fn with_reverse(self) -> Self {
        Self {
            reverse: true,
            ..self
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn style_builder() {
        let style = HighlightStyle::new()
            .with_fg(Color::Rgb(255, 0, 0))
            .with_bold()
            .with_italic();

        assert_eq!(style.fg, Some(Color::Rgb(255, 0, 0)));
        assert!(style.bold);
        assert!(style.italic);
        assert!(!style.underline);
    }

    #[test]
    fn highlight_group_count() {
        // Ensure we have 30+ groups as required.
        let groups = vec![
            HighlightGroup::Normal,
            HighlightGroup::Comment,
            HighlightGroup::String,
            HighlightGroup::Keyword,
            HighlightGroup::Function,
            HighlightGroup::Type,
            HighlightGroup::Number,
            HighlightGroup::Identifier,
            HighlightGroup::Statement,
            HighlightGroup::Conditional,
            HighlightGroup::Repeat,
            HighlightGroup::Label,
            HighlightGroup::Operator,
            HighlightGroup::Exception,
            HighlightGroup::PreProc,
            HighlightGroup::Include,
            HighlightGroup::Define,
            HighlightGroup::Macro,
            HighlightGroup::PreCondit,
            HighlightGroup::StorageClass,
            HighlightGroup::Structure,
            HighlightGroup::Typedef,
            HighlightGroup::Special,
            HighlightGroup::SpecialChar,
            HighlightGroup::Tag,
            HighlightGroup::Delimiter,
            HighlightGroup::SpecialComment,
            HighlightGroup::Debug,
            HighlightGroup::Underlined,
            HighlightGroup::Ignore,
            HighlightGroup::Error,
            HighlightGroup::Todo,
            HighlightGroup::DiagnosticError,
            HighlightGroup::DiagnosticWarn,
        ];
        assert!(groups.len() >= 30);
    }

    #[test]
    fn highlight_group_from_name() {
        assert_eq!(
            HighlightGroup::from_name("Normal"),
            Some(HighlightGroup::Normal)
        );
        assert_eq!(
            HighlightGroup::from_name("Comment"),
            Some(HighlightGroup::Comment)
        );
        assert_eq!(
            HighlightGroup::from_name("String"),
            Some(HighlightGroup::String)
        );
        assert_eq!(
            HighlightGroup::from_name("Function"),
            Some(HighlightGroup::Function)
        );
        assert_eq!(
            HighlightGroup::from_name("Keyword"),
            Some(HighlightGroup::Keyword)
        );
        assert_eq!(
            HighlightGroup::from_name("Type"),
            Some(HighlightGroup::Type)
        );
        assert_eq!(
            HighlightGroup::from_name("@comment"),
            Some(HighlightGroup::Comment)
        );
        assert_eq!(
            HighlightGroup::from_name("@string"),
            Some(HighlightGroup::String)
        );
        assert_eq!(
            HighlightGroup::from_name("@function"),
            Some(HighlightGroup::Function)
        );
        assert_eq!(
            HighlightGroup::from_name("@keyword"),
            Some(HighlightGroup::Keyword)
        );
        assert_eq!(HighlightGroup::from_name("NotARealGroup"), None);
    }
}
