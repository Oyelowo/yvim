//! yvim — World-class Neovim-like terminal editor built entirely in Rust.

pub(crate) use std::collections::HashMap;
pub(crate) use std::path::PathBuf;

pub mod commands;
pub mod edit;
pub mod input;
pub mod lsp;
pub mod marks;
pub mod motion;
pub mod operator;
pub mod overlay;
pub mod render;
pub mod search;
pub mod syntax;
pub mod undo;

#[cfg(test)]
pub mod harness;

pub struct Editor {
    pub buffers: Vec<yvim_buffer::Buffer>,
    pub quit_requested: bool,
    pub window_prefix: bool,
    pub search_state: yvim_vim_search::SearchState,
    pub registers: yvim_vim_registers::RegisterManager,
    /// Pending first char of an insert-mode escape sequence (e.g. `jj`, `jk`).
    pub insert_escape_pending: Option<char>,
    /// True after the first key of the terminal-mode escape sequence `C-\`.
    pub terminal_escape_pending: bool,
    pub clipboard: yvim_clipboard::Clipboard,
    /// Leap/flit/hop-style 2-character motion engine.
    pub leap: yvim_leap::Leap,
    /// Active oil.nvim-style file trees keyed by buffer id.
    pub oil_trees: HashMap<u64, yvim_ui_tree::FileTree>,
    /// Undo trees keyed by buffer id.
    pub undo_trees: HashMap<u64, yvim_vim_undo::UndoTree>,
    /// Buffer id whose undo group was opened on entering Insert mode.
    pub insert_undo_buffer: Option<u64>,
    /// Text snapshot before entering Insert mode.
    pub insert_undo_before: Option<String>,
    /// Last repeatable action for `.` repeat.
    pub last_action: Option<LastAction>,
    /// Pending text object state: `Some(true)` = inner, `Some(false)` = around.
    pub text_object_pending: Option<bool>,
    /// Log of insert-mode actions for `.` repeat.
    pub insert_log: Vec<InsertAction>,
    /// Active color theme for syntax highlighting.
    pub theme: yvim_colors::Theme,
    /// Cached syntax highlight spans keyed by buffer id.
    pub syntax_spans: HashMap<u64, Vec<yvim_syntax::HighlightSpan>>,
    /// Tokio runtime for async LSP operations.
    pub tokio_runtime: tokio::runtime::Runtime,
    /// Terminal emulator manager.
    pub terminal_manager: yvim_ui_terminal::TerminalManager,
    /// Active LSP clients keyed by language id.
    pub lsp_clients: HashMap<String, yvim_lsp::LspClient>,
    /// Transient message shown on the command line (e.g. hover results).
    pub message: Option<String>,
    /// Monotonically increasing buffer id counter.
    pub next_buffer_id: u64,
    /// Mark manager for local and global marks.
    pub marks: yvim_vim_marks::MarkManager,
    /// Jump list manager per window.
    pub jumplist: yvim_vim_jumplist::JumplistManager,
    /// Macro recording/playback manager.
    pub macro_manager: yvim_vim_macros::MacroManager,
    /// Pending register selection (e.g. after `"a`).
    #[allow(dead_code)]
    // wired through keymap but not yet consumed in the current engine state
    pub register_pending: Option<char>,
    /// Last find motion target for `;` and `,` repeat.
    pub last_find: Option<(char, bool, bool)>, // (target, backward, till)
    /// LSP diagnostics keyed by buffer id: (line, col, severity, message).
    pub diagnostics: HashMap<u64, Vec<(usize, usize, yvim_core::DiagnosticSeverity, String)>>,
    /// Optional popup overlay.
    pub popup: Option<yvim_ui_popup::Popup>,
    /// Optional picker overlay.
    pub picker: Option<yvim_ui_picker::Picker>,
    /// Optional menu overlay.
    pub menu: Option<yvim_ui_menu::Menu>,
    /// Which-key popup.
    pub which_key: yvim_ui_which_key::WhichKeyPopup,
    /// Optional startup dashboard overlay.
    pub dashboard: Option<yvim_ui_dashboard::Dashboard>,
    /// Transient notification manager.
    pub notifications: yvim_ui_notify::NotifyManager,
    /// Built-in and user help topic registry.
    pub help_registry: yvim_docs::HelpRegistry,
    /// Pending macro keys to replay.
    #[allow(dead_code)] // queued by macro playback; replay loop integration pending
    pub macro_replay_queue: Vec<yvim_core::KeyEvent>,
    /// Pending find motion in operator-pending mode: (operator, count, motion_char).
    pub find_pending: Option<(yvim_vim_engine::Operator, usize, char)>,
    /// Pending `g` prefix in operator-pending mode (e.g. `dgg`, `dge`).
    pub motion_g_prefix: bool,
    /// LSP notification receivers keyed by language id.
    pub lsp_notification_receivers:
        HashMap<String, tokio::sync::mpsc::UnboundedReceiver<yvim_lsp::LspNotification>>,
    /// Per-buffer LSP text document version counters.
    pub lsp_document_versions: HashMap<u64, i32>,
}

#[derive(Clone, Debug)]
pub enum LastAction {
    Operator {
        op: yvim_vim_engine::Operator,
        range: yvim_vim_motions::MotionRange,
    },
    Insert {
        actions: Vec<InsertAction>,
    },
}

#[derive(Clone, Debug)]
pub enum InsertAction {
    /// Type a character.
    Type(char),
    /// Delete the character before the cursor (Backspace).
    Backspace,
    /// Delete the character under the cursor (Delete).
    Delete,
    /// Insert a newline (Enter).
    Newline,
}

impl Editor {
    pub fn new() -> Self {
        Self {
            buffers: Vec::new(),
            quit_requested: false,
            window_prefix: false,
            search_state: yvim_vim_search::SearchState::new(),
            registers: yvim_vim_registers::RegisterManager::new(),
            insert_escape_pending: None,
            terminal_escape_pending: false,
            clipboard: yvim_clipboard::Clipboard::new(),
            leap: yvim_leap::Leap::default(),
            oil_trees: HashMap::new(),
            undo_trees: HashMap::new(),
            insert_undo_buffer: None,
            insert_undo_before: None,
            last_action: None,
            text_object_pending: None,
            insert_log: Vec::new(),
            theme: yvim_colors::default_dark(),
            syntax_spans: HashMap::new(),
            tokio_runtime: tokio::runtime::Runtime::new().expect("tokio runtime"),
            terminal_manager: yvim_ui_terminal::TerminalManager::new(),
            lsp_clients: HashMap::new(),
            message: None,
            next_buffer_id: 2,
            marks: yvim_vim_marks::MarkManager::new(),
            jumplist: yvim_vim_jumplist::JumplistManager::new(),
            macro_manager: yvim_vim_macros::MacroManager::new(),
            register_pending: None,
            last_find: None,
            diagnostics: HashMap::new(),
            popup: None,
            picker: None,
            menu: None,
            which_key: yvim_ui_which_key::WhichKeyPopup::new(yvim_ui_which_key::WhichKey::new()),
            dashboard: None,
            notifications: yvim_ui_notify::NotifyManager::new(),
            help_registry: {
                let mut reg = yvim_docs::HelpRegistry::new();
                yvim_docs::register_builtins(&mut reg);
                let _ = yvim_docs::loader::load_user_docs(&mut reg);
                reg
            },
            macro_replay_queue: Vec::new(),
            find_pending: None,
            motion_g_prefix: false,
            lsp_notification_receivers: HashMap::new(),
            lsp_document_versions: HashMap::new(),
        }
    }

    pub(crate) fn open_terminal(
        &mut self,
        ui: &mut yvim_ui::UIManager,
        vim: &mut yvim_vim_engine::VimState,
    ) {
        const SIGN_COLUMN_WIDTH: usize = 2;
        const LINE_NUMBER_WIDTH: usize = 4;

        let win = ui.current_tab_mut().current_window_mut();
        let line_num_width = if win.options.number {
            LINE_NUMBER_WIDTH
        } else {
            0
        };
        let cols = win.width.saturating_sub(SIGN_COLUMN_WIDTH + line_num_width);
        let rows = win.content_height();
        let cwd = std::env::current_dir().unwrap_or_default();

        let term_id = self.terminal_manager.create(cwd.clone(), cols, rows);
        let _ = self.tokio_runtime.block_on(async {
            if let Some(term) = self.terminal_manager.get_mut(term_id) {
                term.spawn().await
            } else {
                Ok(())
            }
        });

        let buf_id = self.next_buffer_id;
        self.next_buffer_id += 1;
        let mut buf = yvim_buffer::Buffer::new_with_type(buf_id, yvim_core::BufferType::Terminal);
        buf.name = "terminal".to_string();
        buf.set_path(&cwd);
        self.buffers.push(buf);

        let win = ui.current_tab_mut().current_window_mut();
        win.buffer_id = buf_id;
        win.terminal_id = Some(term_id);
        win.options.number = false;

        vim.set_mode(yvim_vim_engine::Mode::Terminal);
    }

    pub(crate) fn active_terminal_id(&self, ui: &yvim_ui::UIManager) -> Option<u64> {
        ui.current_tab().current_window().terminal_id
    }

    pub(crate) fn poll_terminals(&mut self) -> bool {
        let ids = self.terminal_manager.list();
        let mut any = false;
        for id in ids {
            if let Some(term) = self.terminal_manager.get_mut(id)
                && term.read_and_process_output()
            {
                any = true;
            }
        }
        any
    }

    pub(crate) fn resize_terminals(&mut self, ui: &yvim_ui::UIManager) {
        const SIGN_COLUMN_WIDTH: usize = 2;
        const LINE_NUMBER_WIDTH: usize = 4;
        for win in ui.current_tab().windows.values() {
            if let Some(id) = win.terminal_id {
                let line_num_width = if win.options.number {
                    LINE_NUMBER_WIDTH
                } else {
                    0
                };
                let cols = win.width.saturating_sub(SIGN_COLUMN_WIDTH + line_num_width);
                let rows = win.content_height();
                let _ = self.terminal_manager.resize(id, cols, rows);
            }
        }
    }
}

impl Default for Editor {
    fn default() -> Self {
        Self::new()
    }
}

pub(crate) fn switch_window(tab: &mut yvim_ui::Tabpage, direction: char) {
    let current = tab.current_window();
    let cx = current.x + current.width / 2;
    let cy = current.y + current.height / 2;
    let mut best: Option<(yvim_ui::WindowId, usize)> = None;
    for (id, win) in &tab.windows {
        if *id == tab.current_window {
            continue;
        }
        let wx = win.x + win.width / 2;
        let wy = win.y + win.height / 2;
        let dx = wx as isize - cx as isize;
        let dy = wy as isize - cy as isize;
        let in_direction = match direction {
            'h' => dx < 0 && dy.abs() <= (current.height / 2 + win.height / 2) as isize,
            'j' => dy > 0 && dx.abs() <= (current.width / 2 + win.width / 2) as isize,
            'k' => dy < 0 && dx.abs() <= (current.width / 2 + win.width / 2) as isize,
            'l' => dx > 0 && dy.abs() <= (current.height / 2 + win.height / 2) as isize,
            _ => false,
        };
        if in_direction {
            let dist = (dx.abs() + dy.abs()) as usize;
            if best.map(|(_, d)| dist < d).unwrap_or(true) {
                best = Some((*id, dist));
            }
        }
    }
    if let Some((id, _)) = best {
        tab.current_window = id;
    }
}

pub(crate) fn language_id_for_name(name: &str) -> String {
    let name = name.to_lowercase();
    if name.ends_with(".rs") {
        "rust".to_string()
    } else if name.ends_with(".py") {
        "python".to_string()
    } else if name.ends_with(".js") || name.ends_with(".jsx") {
        "javascript".to_string()
    } else if name.ends_with(".ts") || name.ends_with(".tsx") {
        "typescript".to_string()
    } else if name.ends_with(".go") {
        "go".to_string()
    } else if name.ends_with(".c") || name.ends_with(".h") {
        "c".to_string()
    } else if name.ends_with(".cpp") || name.ends_with(".cc") || name.ends_with(".hpp") {
        "cpp".to_string()
    } else {
        "plaintext".to_string()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn editor_new_initial_state() {
        let editor = Editor::new();
        assert!(editor.buffers.is_empty());
        assert!(!editor.quit_requested);
        assert_eq!(editor.next_buffer_id, 2);
        assert!(editor.message.is_none());
        assert!(editor.lsp_clients.is_empty());
        assert!(editor.syntax_spans.is_empty());
    }

    #[test]
    fn editor_default_matches_new() {
        let a = Editor::new();
        let b = Editor::default();
        assert_eq!(a.next_buffer_id, b.next_buffer_id);
        assert_eq!(a.buffers.len(), b.buffers.len());
    }

    #[test]
    fn language_id_for_known_extensions() {
        assert_eq!(language_id_for_name("main.rs"), "rust");
        assert_eq!(language_id_for_name("MAIN.RS"), "rust");
        assert_eq!(language_id_for_name("script.py"), "python");
        assert_eq!(language_id_for_name("app.js"), "javascript");
        assert_eq!(language_id_for_name("app.jsx"), "javascript");
        assert_eq!(language_id_for_name("app.ts"), "typescript");
        assert_eq!(language_id_for_name("app.tsx"), "typescript");
        assert_eq!(language_id_for_name("main.go"), "go");
        assert_eq!(language_id_for_name("file.c"), "c");
        assert_eq!(language_id_for_name("file.h"), "c");
        assert_eq!(language_id_for_name("file.cpp"), "cpp");
        assert_eq!(language_id_for_name("file.cc"), "cpp");
        assert_eq!(language_id_for_name("file.hpp"), "cpp");
    }

    #[test]
    fn language_id_for_unknown_is_plaintext() {
        assert_eq!(language_id_for_name("README.md"), "plaintext");
        assert_eq!(language_id_for_name(""), "plaintext");
    }

    #[test]
    fn language_id_is_lowercase_and_never_empty() {
        fn prop(name: String) -> bool {
            let id = language_id_for_name(&name);
            !id.is_empty() && id.chars().all(|c| c.is_lowercase())
        }
        quickcheck::quickcheck(prop as fn(String) -> bool);
    }

    #[test]
    fn switch_window_moves_in_direction() {
        let mut tab = yvim_ui::Tabpage::new(yvim_ui::TabpageId(1), 80, 24);
        tab.split(yvim_ui::SplitDirection::Horizontal, 0.5);
        let ids: Vec<yvim_ui::WindowId> = tab.windows.keys().copied().collect();
        assert_eq!(ids.len(), 2);
        let left = *ids.iter().min_by_key(|id| tab.windows[id].x).unwrap();
        let right = *ids.iter().max_by_key(|id| tab.windows[id].x).unwrap();
        tab.current_window = right;
        switch_window(&mut tab, 'h');
        assert_eq!(tab.current_window, left);
        switch_window(&mut tab, 'l');
        assert_eq!(tab.current_window, right);
    }

    #[test]
    fn switch_window_no_match_is_noop() {
        let mut tab = yvim_ui::Tabpage::new(yvim_ui::TabpageId(1), 80, 24);
        let original = tab.current_window;
        switch_window(&mut tab, 'h');
        assert_eq!(tab.current_window, original);
        switch_window(&mut tab, 'z');
        assert_eq!(tab.current_window, original);
    }
}
