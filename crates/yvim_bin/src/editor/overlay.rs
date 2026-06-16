//! Modal overlay input dispatch.
//!
//! This module routes keys to the active UI overlay (popup, picker, menu,
//! dashboard, which-key) and translates the overlay's result back into editor
//! actions such as opening a file, executing a command, or closing the overlay.

use std::path::PathBuf;

use yvim_core::{KeyCode, KeyEvent, KeyEventKind, KeyModifiers};
use yvim_ui_menu::{ItemAction, MenuResult};
use yvim_ui_popup::PopupAction;

use super::Editor;

/// Identifies the currently focused modal overlay.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum OverlayKind {
    Popup,
    Picker,
    Menu,
    Dashboard,
    WhichKey,
}

impl Editor {
    /// Return the active overlay, in priority order.
    pub(crate) fn active_overlay(&self) -> Option<OverlayKind> {
        if self.popup.is_some() {
            return Some(OverlayKind::Popup);
        }
        if self.picker.is_some() {
            return Some(OverlayKind::Picker);
        }
        if self.menu.is_some() {
            return Some(OverlayKind::Menu);
        }
        if self.dashboard.is_some() {
            return Some(OverlayKind::Dashboard);
        }
        if self.which_key.is_visible() {
            return Some(OverlayKind::WhichKey);
        }
        None
    }

    /// Dispatch a key to the active overlay.
    ///
    /// Returns `true` if the overlay consumed the key.
    pub(crate) fn handle_overlay_key(
        &mut self,
        key: KeyEvent,
        vim: &mut yvim_vim_engine::VimState,
        ui: &mut yvim_ui::UIManager,
    ) -> bool {
        match self.active_overlay() {
            Some(OverlayKind::Popup) => self.handle_popup_key(key),
            Some(OverlayKind::Picker) => self.handle_picker_key(key, ui),
            Some(OverlayKind::Menu) => self.handle_menu_key(key, ui),
            Some(OverlayKind::Dashboard) => self.handle_dashboard_key(key, vim, ui),
            Some(OverlayKind::WhichKey) => self.handle_which_key_key(key),
            None => false,
        }
    }

    // ------------------------------------------------------------------ popup

    fn handle_popup_key(&mut self, key: KeyEvent) -> bool {
        let Some(popup) = self.popup.as_mut() else {
            return false;
        };
        match popup.handle_key(key) {
            PopupAction::Close => {
                self.popup = None;
                true
            }
            PopupAction::Handled => true,
            PopupAction::Ignored => false,
        }
    }

    // ----------------------------------------------------------------- picker

    fn handle_picker_key(&mut self, key: KeyEvent, ui: &mut yvim_ui::UIManager) -> bool {
        let Some(picker) = self.picker.as_mut() else {
            return false;
        };

        match key.code {
            KeyCode::Escape => {
                self.picker = None;
                true
            }
            KeyCode::Enter => {
                let action = picker.selected().cloned();
                self.picker = None;
                if let Some(item) = action {
                    self.execute_picker_item(&item, ui);
                }
                true
            }
            KeyCode::Down | KeyCode::Tab => {
                picker.move_down();
                true
            }
            KeyCode::Up | KeyCode::BackTab => {
                picker.move_up();
                true
            }
            KeyCode::Home => {
                picker.move_top();
                true
            }
            KeyCode::End => {
                picker.move_bottom();
                true
            }
            KeyCode::Backspace => {
                picker.backspace_query();
                true
            }
            KeyCode::Delete => {
                picker.clear_query();
                true
            }
            KeyCode::Char(c)
                if key.modifiers.is_empty() || key.modifiers == KeyModifiers::SHIFT =>
            {
                picker.append_query(c);
                true
            }
            _ => false,
        }
    }

    fn execute_picker_item(
        &mut self,
        item: &yvim_ui_picker::PickerItem,
        ui: &mut yvim_ui::UIManager,
    ) {
        match item.kind.as_deref() {
            Some("buffer") => {
                if let Some(buf) = self.buffers.iter().find(|b| b.id == item.id as u64) {
                    let id = buf.id;
                    let tab = ui.current_tab_mut();
                    let win = tab.current_window_mut();
                    win.buffer_id = id;
                    win.terminal_id = None;
                    win.ensure_cursor_visible();
                    self.refresh_syntax(id);
                }
            }
            Some("file") | Some("git") | Some("oldfile") | None => {
                let path = PathBuf::from(&item.text);
                let id = self.next_buffer_id;
                self.next_buffer_id += 1;
                let buf = yvim_buffer::Buffer::from_file(id, &path).unwrap_or_else(|_| {
                    let mut b = yvim_buffer::Buffer::new(id);
                    b.set_path(&path);
                    b.name = path
                        .file_name()
                        .map(|n| n.to_string_lossy().to_string())
                        .unwrap_or_else(|| item.text.clone());
                    b
                });
                self.buffers.push(buf);
                let tab = ui.current_tab_mut();
                let win = tab.current_window_mut();
                win.buffer_id = id;
                win.terminal_id = None;
                win.view.cursor.line = 0;
                win.view.cursor.col = 0;
                win.ensure_cursor_visible();
                self.refresh_syntax(id);
                self.lsp_did_open(id);
            }
            _ => {}
        }
    }

    // ------------------------------------------------------------------ menu

    fn handle_menu_key(&mut self, key: KeyEvent, ui: &mut yvim_ui::UIManager) -> bool {
        let Some(menu) = self.menu.as_mut() else {
            return false;
        };
        match menu.handle_key(key) {
            MenuResult::Cancel => {
                self.menu = None;
                true
            }
            MenuResult::Action(action) => {
                self.menu = None;
                self.execute_menu_action(action, ui);
                true
            }
            MenuResult::None => true,
        }
    }

    fn execute_menu_action(&mut self, action: ItemAction, ui: &mut yvim_ui::UIManager) {
        match action {
            ItemAction::Action(id) => match id.as_str() {
                "quit" => self.quit_requested = true,
                "dashboard" => self.show_dashboard(ui),
                "picker_files" => self.show_picker_files(),
                "picker_buffers" => self.show_picker_buffers(),
                "oil" => {
                    let dir = std::env::current_dir().unwrap_or_default();
                    self.open_oil_buffer(ui, &dir);
                }
                _ => self.message = Some(format!("Unknown menu action: {id}")),
            },
            ItemAction::Submenu(sub) => {
                self.menu = Some(*sub);
            }
        }
    }

    // --------------------------------------------------------------- dashboard

    fn handle_dashboard_key(
        &mut self,
        key: KeyEvent,
        _vim: &mut yvim_vim_engine::VimState,
        ui: &mut yvim_ui::UIManager,
    ) -> bool {
        let Some(dashboard) = self.dashboard.take() else {
            return false;
        };

        let notation = Self::key_event_to_notation(&key);

        // Recent-file shortcuts: digits 1-9 select the Nth recent file.
        if let KeyCode::Char(d) = key.code
            && d.is_ascii_digit()
            && key.modifiers.is_empty()
        {
            let idx = (d as usize).saturating_sub('1' as usize);
            if let Some(file) = dashboard.recent_files.get(idx).cloned() {
                self.open_file_path(&file.path, ui);
                return true;
            }
        }

        for (shortcut, _desc) in &dashboard.shortcuts {
            if shortcut.eq_ignore_ascii_case(&notation) {
                match shortcut.as_str() {
                    "e" | "E" => {
                        // Open a new empty buffer.
                        let id = self.next_buffer_id;
                        self.next_buffer_id += 1;
                        self.buffers.push(yvim_buffer::Buffer::new(id));
                        let tab = ui.current_tab_mut();
                        let win = tab.current_window_mut();
                        win.buffer_id = id;
                        win.terminal_id = None;
                        win.view.cursor.line = 0;
                        win.view.cursor.col = 0;
                        win.ensure_cursor_visible();
                    }
                    "q" | "Q" => self.quit_requested = true,
                    _ => {}
                }
                return true;
            }
        }

        // Any other key dismisses the dashboard.
        true
    }

    // ------------------------------------------------------------- which-key

    fn handle_which_key_key(&mut self, key: KeyEvent) -> bool {
        let notation = Self::key_event_to_notation(&key);
        if notation.eq_ignore_ascii_case("<esc>") {
            self.which_key.hide();
            return true;
        }

        let key = yvim_keymap::parser::parse_key_sequence(&notation, "")
            .ok()
            .and_then(|keys| keys.into_iter().next());

        let Some(key) = key else {
            self.which_key.hide();
            return true;
        };

        let result = self.which_key.feed_key(key);
        if self.which_key.current_entries().is_none() {
            // Sequence is no longer valid or resolved to a leaf.
            self.which_key.hide();
        }
        result.is_some()
    }

    // ---------------------------------------------------------------- helpers

    /// Convert a raw key event into the keymap notation used by which-key and
    /// dashboard shortcuts (e.g. `<C-x>`, `<Esc>`, `j`).
    pub(crate) fn key_event_to_notation(key: &KeyEvent) -> String {
        if key.kind != KeyEventKind::Press {
            return String::new();
        }

        let base = match key.code {
            KeyCode::Char(c) => c.to_string(),
            KeyCode::Escape => "Esc".to_string(),
            KeyCode::Enter => "CR".to_string(),
            KeyCode::Tab => "Tab".to_string(),
            KeyCode::Backspace => "BS".to_string(),
            KeyCode::Delete => "Del".to_string(),
            KeyCode::Up => "Up".to_string(),
            KeyCode::Down => "Down".to_string(),
            KeyCode::Left => "Left".to_string(),
            KeyCode::Right => "Right".to_string(),
            KeyCode::Home => "Home".to_string(),
            KeyCode::End => "End".to_string(),
            KeyCode::PageUp => "PageUp".to_string(),
            KeyCode::PageDown => "PageDown".to_string(),
            KeyCode::F(n) => format!("F{n}"),
            _ => return String::new(),
        };

        match key.modifiers {
            KeyModifiers::NONE | KeyModifiers::SHIFT => base,
            KeyModifiers::CONTROL => format!("<C-{base}>"),
            KeyModifiers::ALT => format!("<M-{base}>"),
            KeyModifiers::SUPER => format!("<D-{base}>"),
            KeyModifiers::HYPER => format!("<H-{base}>"),
            KeyModifiers::META => format!("<T-{base}>"),
            _ => format!("<{}-{base}>", modifier_abbrev(key.modifiers)),
        }
    }
}

fn modifier_abbrev(mods: KeyModifiers) -> String {
    let mut parts = Vec::new();
    if mods.contains(KeyModifiers::CONTROL) {
        parts.push('C');
    }
    if mods.contains(KeyModifiers::ALT) {
        parts.push('M');
    }
    if mods.contains(KeyModifiers::SHIFT) {
        parts.push('S');
    }
    if mods.contains(KeyModifiers::SUPER) {
        parts.push('D');
    }
    if mods.contains(KeyModifiers::HYPER) {
        parts.push('H');
    }
    if mods.contains(KeyModifiers::META) {
        parts.push('T');
    }
    parts.into_iter().collect::<String>()
}

impl Editor {
    /// Open a popup overlay with a title and multi-line message.
    pub(crate) fn show_popup_message(&mut self, title: &str, message: &str) {
        let lines: Vec<String> = message.lines().map(|s| s.to_string()).collect();
        let mut popup = yvim_ui_popup::Popup::new(
            lines,
            yvim_ui_popup::PopupSize {
                width: 60,
                height: 10,
            },
        )
        .with_title(title)
        .with_border(yvim_ui_popup::BorderStyle::Rounded)
        .with_shadow(true)
        .with_focus(true);
        popup.position = yvim_ui_popup::PopupPosition::centered_in(
            yvim_ui_popup::PopupSize {
                width: 80,
                height: 24,
            },
            popup.size,
        );
        self.popup = Some(popup);
    }

    /// Open a file-picker overlay rooted at the current working directory.
    pub(crate) fn show_picker_files(&mut self) {
        let root = std::env::current_dir().unwrap_or_else(|_| PathBuf::from("."));
        self.picker = Some(yvim_ui_picker::builtins::find_files(root));
    }

    /// Open a buffer-picker overlay.
    pub(crate) fn show_picker_buffers(&mut self) {
        let buffers: Vec<(usize, String)> = self
            .buffers
            .iter()
            .map(|b| (b.id as usize, b.name.clone()))
            .collect();
        self.picker = Some(yvim_ui_picker::builtins::buffers(&buffers));
    }

    /// Open a sample command menu overlay.
    pub(crate) fn show_menu(&mut self) {
        use yvim_ui_menu::{ActionId, ItemAction, MenuItem};
        let mut menu = yvim_ui_menu::Menu::new("Command Menu");
        menu.add_item(MenuItem {
            label: "Open file picker".to_string(),
            shortcut: "f".to_string(),
            action: ItemAction::Action(ActionId::from("picker_files")),
        });
        menu.add_item(MenuItem {
            label: "Open buffer picker".to_string(),
            shortcut: "b".to_string(),
            action: ItemAction::Action(ActionId::from("picker_buffers")),
        });
        menu.add_item(MenuItem {
            label: "Open dashboard".to_string(),
            shortcut: "d".to_string(),
            action: ItemAction::Action(ActionId::from("dashboard")),
        });
        menu.add_item(MenuItem {
            label: "Open oil tree".to_string(),
            shortcut: "o".to_string(),
            action: ItemAction::Action(ActionId::from("oil")),
        });
        menu.add_item(MenuItem {
            label: "Quit".to_string(),
            shortcut: "q".to_string(),
            action: ItemAction::Action(ActionId::from("quit")),
        });
        self.menu = Some(menu);
    }

    /// Open the startup dashboard overlay.
    pub(crate) fn show_dashboard(&mut self, _ui: &yvim_ui::UIManager) {
        let mut dashboard = yvim_ui_dashboard::Dashboard::new();
        dashboard
            .shortcuts
            .push(("e".to_string(), "New file".to_string()));
        dashboard
            .shortcuts
            .push(("q".to_string(), "Quit".to_string()));

        if let Some(config) = config_dir() {
            let recent_path = config.join("recent_files");
            let _ = dashboard.load_recent_files(&recent_path, 10);
        }

        self.dashboard = Some(dashboard);
    }

    /// Show the startup dashboard when the editor was launched without a file.
    pub(crate) fn show_startup_dashboard(&mut self, ui: &yvim_ui::UIManager) {
        self.show_dashboard(ui);
    }

    /// Post an informational notification.
    pub(crate) fn notify_info(&mut self, msg: impl Into<String>) {
        self.notifications
            .show(msg.into(), yvim_ui_notify::NotifyLevel::Info);
    }

    /// Post a warning notification.
    pub(crate) fn notify_warn(&mut self, msg: impl Into<String>) {
        self.notifications
            .show(msg.into(), yvim_ui_notify::NotifyLevel::Warn);
    }

    /// Post an error notification.
    pub(crate) fn notify_error(&mut self, msg: impl Into<String>) {
        self.notifications
            .show(msg.into(), yvim_ui_notify::NotifyLevel::Error);
    }

    /// Open a file path in the current window, creating a buffer if needed.
    pub(crate) fn open_file_path(&mut self, path: &std::path::Path, ui: &mut yvim_ui::UIManager) {
        let id = self.next_buffer_id;
        self.next_buffer_id += 1;
        let buf = yvim_buffer::Buffer::from_file(id, path).unwrap_or_else(|_| {
            let mut b = yvim_buffer::Buffer::new(id);
            b.set_path(path);
            b.name = path
                .file_name()
                .map(|n| n.to_string_lossy().to_string())
                .unwrap_or_else(|| "[No Name]".to_string());
            b
        });
        self.buffers.push(buf);
        let tab = ui.current_tab_mut();
        let win = tab.current_window_mut();
        win.buffer_id = id;
        win.terminal_id = None;
        win.view.cursor.line = 0;
        win.view.cursor.col = 0;
        win.ensure_cursor_visible();
        self.refresh_syntax(id);
        self.lsp_did_open(id);
    }
}

fn config_dir() -> Option<PathBuf> {
    std::env::var_os("HOME").map(|home| {
        let mut p = PathBuf::from(home);
        p.push(".config/yvim");
        p
    })
}

#[cfg(test)]
mod tests {
    use std::io::Write;
    use std::path::PathBuf;
    use std::time::{Duration, Instant};

    use yvim_core::{KeyCode, KeyEvent, KeyEventKind, KeyModifiers};
    use yvim_keymap::Key;
    use yvim_ui_picker::{Picker, PickerItem};
    use yvim_ui_which_key::WhichKey;

    use crate::editor::harness::TestHarness;

    fn key(code: KeyCode) -> KeyEvent {
        KeyEvent::new(code, KeyModifiers::NONE, KeyEventKind::Press)
    }

    #[test]
    fn popup_command_opens_and_esc_closes() {
        let mut h = TestHarness::new("hello");
        h.feed(":popup hello world<CR>");
        assert!(h.editor.popup.is_some());
        h.feed("<Esc>");
        assert!(h.editor.popup.is_none());
    }

    #[test]
    fn notify_command_posts_notification() {
        let mut h = TestHarness::new("hello");
        h.feed(":notify test message<CR>");
        assert_eq!(h.editor.notifications.len(), 1);
        let rendered = h.editor.notifications.render(80);
        assert!(rendered.iter().any(|line| line.contains("test message")));
    }

    #[test]
    fn picker_files_command_opens_picker() {
        let mut h = TestHarness::new("hello");
        h.feed(":picker files<CR>");
        assert!(h.editor.picker.is_some());
        h.feed("<Esc>");
        assert!(h.editor.picker.is_none());
    }

    #[test]
    fn picker_buffers_command_opens_picker() {
        let mut h = TestHarness::new("alpha");
        h.editor.buffers.push(yvim_buffer::Buffer::new(2));
        h.editor.next_buffer_id += 1;
        h.feed(":picker buffers<CR>");
        assert!(h.editor.picker.is_some());
    }

    #[test]
    fn picker_enter_opens_selected_file() {
        let mut tmp = tempfile::NamedTempFile::new().unwrap();
        write!(tmp, "picker content").unwrap();
        let path = tmp.path().to_path_buf();

        let mut h = TestHarness::new("hello");
        let item = PickerItem {
            id: 0,
            text: path.display().to_string(),
            display: path.display().to_string(),
            preview: None,
            icon: None,
            kind: Some("file".to_string()),
        };
        h.editor.picker = Some(Picker::new(vec![item]));

        h.feed("<CR>");
        assert!(h.editor.picker.is_none());
        assert_eq!(h.text(), "picker content");
    }

    #[test]
    fn picker_enter_switches_to_selected_buffer() {
        let mut h = TestHarness::new("alpha");
        let beta = yvim_buffer::Buffer::new(2);
        h.editor.buffers.push(beta);
        h.editor.next_buffer_id += 1;

        let item = PickerItem {
            id: 2,
            text: "beta".to_string(),
            display: "beta".to_string(),
            preview: None,
            icon: None,
            kind: Some("buffer".to_string()),
        };
        h.editor.picker = Some(Picker::new(vec![item]));

        h.feed("<CR>");
        assert!(h.editor.picker.is_none());
        assert_eq!(h.ui.current_tab().current_window().buffer_id, 2);
    }

    #[test]
    fn menu_command_opens_and_enter_quits() {
        let mut h = TestHarness::new("hello");
        h.feed(":menu<CR>");
        assert!(h.editor.menu.is_some());
        // Move down to the last item ("Quit") and activate it.
        h.feed("jjjj<CR>");
        assert!(h.editor.menu.is_none());
        assert!(h.editor.quit_requested);
    }

    #[test]
    fn menu_picker_files_action_opens_picker() {
        let mut h = TestHarness::new("hello");
        h.feed(":menu<CR>");
        assert!(h.editor.menu.is_some());
        h.feed("f");
        assert!(h.editor.menu.is_none());
        assert!(h.editor.picker.is_some());
    }

    #[test]
    fn dashboard_command_opens_and_esc_closes() {
        let mut h = TestHarness::new("hello");
        h.feed(":dashboard<CR>");
        assert!(h.editor.dashboard.is_some());
        h.feed("<Esc>");
        assert!(h.editor.dashboard.is_none());
    }

    #[test]
    fn startup_dashboard_opens_without_file() {
        let mut h = TestHarness::new("hello");
        assert!(h.editor.dashboard.is_none());
        h.editor.show_startup_dashboard(&h.ui);
        assert!(h.editor.dashboard.is_some());
        assert!(
            h.editor
                .dashboard
                .as_ref()
                .unwrap()
                .shortcuts
                .iter()
                .any(|(k, _)| k == "e")
        );
    }

    #[test]
    fn which_key_overlay_consumes_key_and_hides() {
        let mut h = TestHarness::new("hello");
        let mut wk = WhichKey::new();
        wk.register(&["g"], "Go to", None);
        wk.register(&["g", "d"], "Go to definition", Some("gd"));

        let mut popup = yvim_ui_which_key::WhichKeyPopup::new(wk);
        popup.show_delay_ms = 0;

        let g = Key {
            code: "g".into(),
            modifiers: KeyModifiers::NONE,
        };
        popup.feed_key(g);
        assert!(popup.check_show(Instant::now()));
        assert!(popup.is_visible());

        h.editor.which_key = popup;
        h.editor
            .handle_key(key(KeyCode::Char('d')), &mut h.vim, &mut h.ui);
        assert!(!h.editor.which_key.is_visible());
    }

    #[test]
    fn which_key_esc_closes_overlay() {
        let mut h = TestHarness::new("hello");
        let mut wk = WhichKey::new();
        wk.register(&["g"], "Go to", None);
        wk.register(&["g", "d"], "Go to definition", Some("gd"));

        let mut popup = yvim_ui_which_key::WhichKeyPopup::new(wk);
        popup.show_delay_ms = 0;

        let g = Key {
            code: "g".into(),
            modifiers: KeyModifiers::NONE,
        };
        popup.feed_key(g);
        popup.check_show(Instant::now());
        assert!(popup.is_visible());

        h.editor.which_key = popup;
        h.feed("<Esc>");
        assert!(!h.editor.which_key.is_visible());
    }

    #[test]
    fn which_key_auto_hides_after_idle() {
        let mut h = TestHarness::new("hello");
        let mut wk = WhichKey::new();
        wk.register(&["g", "d"], "Go to definition", Some("gd"));

        let mut popup = yvim_ui_which_key::WhichKeyPopup::new(wk);
        popup.show_delay_ms = 0;
        popup.hide_delay_ms = 10;

        let g = Key {
            code: "g".into(),
            modifiers: KeyModifiers::NONE,
        };
        popup.feed_key(g);
        popup.check_show(Instant::now());
        assert!(popup.is_visible());

        h.editor.which_key = popup;
        std::thread::sleep(Duration::from_millis(25));
        h.editor.which_key.check_hide(Instant::now());
        assert!(!h.editor.which_key.is_visible());
    }

    #[test]
    fn overlay_priority_popup_over_picker() {
        let mut h = TestHarness::new("hello");
        h.editor.popup = Some(yvim_ui_popup::Popup::new(
            vec!["popup".to_string()],
            yvim_ui_popup::PopupSize::new(10, 5),
        ));
        h.editor.picker = Some(yvim_ui_picker::builtins::find_files(PathBuf::from(".")));
        assert_eq!(h.editor.active_overlay(), Some(super::OverlayKind::Popup));
    }

    #[test]
    fn key_event_to_notation_maps_common_keys() {
        use super::Editor;
        assert_eq!(
            Editor::key_event_to_notation(&KeyEvent::new(
                KeyCode::Char('j'),
                KeyModifiers::NONE,
                KeyEventKind::Press,
            )),
            "j"
        );
        assert_eq!(
            Editor::key_event_to_notation(&KeyEvent::new(
                KeyCode::Escape,
                KeyModifiers::NONE,
                KeyEventKind::Press,
            )),
            "Esc"
        );
        assert_eq!(
            Editor::key_event_to_notation(&KeyEvent::new(
                KeyCode::Char('x'),
                KeyModifiers::CONTROL,
                KeyEventKind::Press,
            )),
            "<C-x>"
        );
    }
}
