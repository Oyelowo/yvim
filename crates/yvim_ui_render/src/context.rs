//! Render context: read-only view of editor state needed for drawing.

use std::collections::HashMap;

use yvim_buffer::Buffer;
use yvim_colors::Theme;
use yvim_core::{Color, DiagnosticSeverity};
use yvim_syntax::HighlightSpan;
use yvim_ui::{UIManager, WindowId};
use yvim_ui_dashboard::Dashboard;
use yvim_ui_menu::Menu;
use yvim_ui_notify::NotifyManager;
use yvim_ui_picker::Picker;
use yvim_ui_popup::Popup;
use yvim_ui_terminal::TerminalManager;
use yvim_ui_tree::FileTree;
use yvim_ui_which_key::WhichKeyPopup;
use yvim_vim_engine::VimState;
use yvim_vim_search::SearchState;

use crate::theme::{group_fg, theme_color_to_core};

/// Read-only snapshot of editor state used by the compositor.
pub struct RenderContext<'a> {
    /// Window / tabpage manager.
    pub ui: &'a UIManager,
    /// Vim engine state (mode, visual selection, command line).
    pub vim: &'a VimState,
    /// All open buffers.
    pub buffers: &'a [Buffer],
    /// LSP diagnostics keyed by buffer id.
    pub diagnostics: &'a HashMap<u64, Vec<(usize, usize, DiagnosticSeverity, String)>>,
    /// Cached syntax highlight spans keyed by buffer id.
    pub syntax_spans: &'a HashMap<u64, Vec<HighlightSpan>>,
    /// Active color theme.
    pub theme: &'a Theme,
    /// Oil-style file trees keyed by buffer id.
    pub oil_trees: &'a HashMap<u64, FileTree>,
    /// Search state for highlighting matches.
    pub search_state: &'a SearchState,
    /// Transient message shown on the command line.
    pub message: Option<&'a str>,
    /// Optional popup overlay.
    pub popup: Option<&'a Popup>,
    /// Optional picker overlay.
    pub picker: Option<&'a Picker>,
    /// Optional menu overlay.
    pub menu: Option<&'a Menu>,
    /// Optional which-key overlay.
    pub which_key: Option<&'a WhichKeyPopup>,
    /// Optional dashboard overlay.
    pub dashboard: Option<&'a Dashboard>,
    /// Notification manager for transient messages.
    pub notifications: Option<&'a NotifyManager>,
    /// Terminal emulator manager.
    pub terminals: &'a TerminalManager,
    /// Whether to draw the top bufferline.
    pub show_bufferline: bool,
    /// Whether to use a single global statusline above the command line.
    pub global_statusline: bool,
    /// Whether to draw the sign column in windows.
    pub show_sign_column: bool,
}

impl<'a> RenderContext<'a> {
    /// Look up a buffer by id.
    #[must_use]
    pub fn resolve_buffer(&self, id: u64) -> Option<&'a Buffer> {
        self.buffers.iter().find(|b| b.id == id)
    }

    /// Look up a terminal emulator by id.
    #[must_use]
    pub fn resolve_terminal(&self, id: u64) -> Option<&yvim_ui_terminal::TerminalEmulator> {
        self.terminals.get(id)
    }

    /// Return diagnostics for a buffer, if any.
    #[must_use]
    pub fn diagnostics_for_buffer(
        &self,
        id: u64,
    ) -> Option<&'a [(usize, usize, DiagnosticSeverity, String)]> {
        self.diagnostics.get(&id).map(|v| v.as_slice())
    }

    /// Resolve a syntax highlight color at a byte offset.
    #[must_use]
    pub fn syntax_color(&self, buf_id: u64, byte_offset: usize) -> Option<Color> {
        let spans = self.syntax_spans.get(&buf_id)?;
        for span in spans {
            if span.start <= byte_offset && byte_offset < span.end {
                return self
                    .theme
                    .get(span.group)
                    .and_then(|s| s.fg.as_ref())
                    .map(theme_color_to_core);
            }
        }
        None
    }

    /// Return search match ranges for a single buffer line.
    #[must_use]
    pub fn line_search_ranges(&self, buf: &Buffer, line: usize) -> Vec<(usize, usize)> {
        crate::buffer_text::line_search_ranges(self.search_state, buf, line)
    }

    /// Count diagnostics by severity for a buffer.
    #[must_use]
    pub fn diagnostic_counts(&self, buf_id: u64) -> (usize, usize, usize, usize) {
        let mut errors = 0;
        let mut warnings = 0;
        let mut info = 0;
        let mut hints = 0;
        if let Some(diags) = self.diagnostics.get(&buf_id) {
            for (_, _, severity, _) in diags {
                match severity {
                    DiagnosticSeverity::Error => errors += 1,
                    DiagnosticSeverity::Warning => warnings += 1,
                    DiagnosticSeverity::Information => info += 1,
                    DiagnosticSeverity::Hint => hints += 1,
                }
            }
        }
        (errors, warnings, info, hints)
    }

    /// Return the active window id and its buffer id for the current tabpage.
    #[must_use]
    pub fn active_window(&self) -> (WindowId, Option<u64>) {
        let tab = self.ui.current_tab();
        let id = tab.current_window;
        let buf_id = tab.windows.get(&id).map(|w| w.buffer_id);
        (id, buf_id)
    }

    /// Resolve the default foreground color from the theme.
    #[must_use]
    pub fn default_fg(&self) -> Color {
        theme_color_to_core(&self.theme.foreground)
    }

    /// Resolve the default background color from the theme.
    #[must_use]
    pub fn default_bg(&self) -> Color {
        theme_color_to_core(&self.theme.background)
    }

    /// Resolve the sign column foreground color from the theme.
    #[must_use]
    pub fn sign_column_fg(&self) -> Color {
        group_fg(self.theme, yvim_colors::HighlightGroup::SignColumn)
    }

    /// Resolve the line number foreground color from the theme.
    #[must_use]
    pub fn line_nr_fg(&self) -> Color {
        group_fg(self.theme, yvim_colors::HighlightGroup::LineNr)
    }

    /// Resolve the current line number foreground color from the theme.
    #[must_use]
    pub fn cursor_line_nr_fg(&self) -> Color {
        group_fg(self.theme, yvim_colors::HighlightGroup::CursorLineNr)
    }

    /// Resolve the end-of-buffer `~` color from the theme.
    #[must_use]
    pub fn end_of_buffer_fg(&self) -> Color {
        group_fg(self.theme, yvim_colors::HighlightGroup::EndOfBuffer)
    }
}
