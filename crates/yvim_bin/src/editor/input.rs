use super::*;

pub mod command;
pub mod insert;
pub mod normal;
pub mod operator;
pub mod visual;

impl Editor {
    pub fn handle_mouse(
        &mut self,
        mouse: yvim_core::MouseEvent,
        vim: &mut yvim_vim_engine::VimState,
        ui: &mut yvim_ui::UIManager,
    ) {
        use yvim_core::{MouseButton, MouseEventKind};
        let tab = ui.current_tab_mut();
        let active_win_id = tab.current_window;
        let active_win = match tab.windows.get_mut(&active_win_id) {
            Some(w) => w,
            None => return,
        };
        match mouse.kind {
            MouseEventKind::Down if mouse.button == Some(MouseButton::Left) => {
                let col = mouse.column as usize;
                let row = mouse.row as usize;
                let signcol_width = 2;
                let line_num_width = if active_win.options.number { 4 } else { 0 };
                let text_x = active_win.x + signcol_width + line_num_width;
                let content_y = active_win.content_y();
                if row >= content_y
                    && row < content_y + active_win.content_height()
                    && col >= text_x
                {
                    let rel_line = row - content_y;
                    let rel_col = col.saturating_sub(text_x) + active_win.view.left_col;
                    let target_line = (active_win.view.top_line + rel_line).min(
                        self.buffers
                            .iter()
                            .find(|b| b.id == active_win.buffer_id)
                            .map(|b| b.line_count().saturating_sub(1))
                            .unwrap_or(0),
                    );
                    let target_col = rel_col;
                    active_win.view.cursor.line = target_line;
                    active_win.view.cursor.col = target_col;
                    active_win.ensure_cursor_visible();
                    if vim.mode.is_visual() {
                        vim.update_visual_cursor(target_line, target_col);
                    }
                }
            }
            MouseEventKind::ScrollUp if active_win.view.top_line > 0 => {
                active_win.view.top_line = active_win.view.top_line.saturating_sub(3);
            }
            MouseEventKind::ScrollDown => {
                let buf_lines = self
                    .buffers
                    .iter()
                    .find(|b| b.id == active_win.buffer_id)
                    .map(|b| b.line_count())
                    .unwrap_or(0);
                active_win.view.top_line =
                    (active_win.view.top_line + 3).min(buf_lines.saturating_sub(1));
            }
            _ => {}
        }
    }

    pub fn handle_key(
        &mut self,
        key: yvim_core::KeyEvent,
        vim: &mut yvim_vim_engine::VimState,
        ui: &mut yvim_ui::UIManager,
    ) {
        use yvim_core::{KeyCode, KeyModifiers};
        use yvim_vim_engine::Mode;

        // Terminal-mode escape sequence: C-\ C-n returns to Normal mode from any state.
        if self.terminal_escape_pending {
            self.terminal_escape_pending = false;
            if matches!(
                (key.code, key.modifiers),
                (KeyCode::Char('n'), KeyModifiers::CONTROL)
                    | (KeyCode::Char('n'), KeyModifiers::NONE)
            ) {
                vim.set_mode(Mode::Normal);
                return;
            }
            // Fall through and process the second key normally.
        } else if matches!(
            (key.code, key.modifiers),
            (KeyCode::Char('\\'), KeyModifiers::CONTROL)
        ) {
            self.terminal_escape_pending = true;
            return;
        }

        // Modal overlays consume keys before the normal mode dispatch.
        if self.handle_overlay_key(key, vim, ui) {
            return;
        }

        match vim.mode {
            Mode::Normal => self.handle_normal_key(key, vim, ui),
            Mode::Visual(_) => self.handle_visual_key(key, vim, ui),
            Mode::Insert => self.handle_insert_key(key, vim, ui),
            Mode::Replace => self.handle_replace_key(key, vim, ui),
            Mode::CommandLine => self.handle_command_key(key, vim, ui),
            Mode::OperatorPending => self.handle_operator_pending_key(key, vim, ui),
            Mode::Terminal => self.handle_terminal_key(key, ui),
            _ => {}
        }
    }

    pub(crate) fn handle_terminal_key(
        &mut self,
        key: yvim_core::KeyEvent,
        ui: &yvim_ui::UIManager,
    ) {
        if self.terminal_escape_pending {
            return;
        }
        let Some(id) = self.active_terminal_id(ui) else {
            return;
        };
        let bytes = yvim_ui_terminal::input::encode_key_event(&key);
        if !bytes.is_empty() {
            let _ = self.terminal_manager.send_input(id, &bytes);
        }
    }

    pub(crate) fn handle_paste(
        &mut self,
        text: &str,
        vim: &mut yvim_vim_engine::VimState,
        ui: &mut yvim_ui::UIManager,
    ) {
        use yvim_vim_engine::Mode;

        match vim.mode {
            Mode::Insert | Mode::Replace => self.handle_paste_insert(text, vim, ui),
            _ => self.handle_paste_normal(text, vim, ui),
        }
    }
}

#[cfg(test)]
mod tests {
    use crate::editor::harness::TestHarness;
    use yvim_core::{KeyCode, KeyEvent, KeyEventKind, KeyModifiers, MouseButton, MouseEventKind};

    #[test]
    fn handle_key_dispatches_by_mode() {
        let mut h = TestHarness::new("hello");
        h.feed("i");
        assert_eq!(h.mode(), yvim_vim_engine::Mode::Insert);
        h.feed("x");
        assert_eq!(h.text(), "xhello");
        h.feed("<Esc>v");
        assert!(h.mode().is_visual());
        h.feed("<Esc>:");
        assert!(h.mode().is_command_line());
        h.feed("<Esc>");
        assert_eq!(h.mode(), yvim_vim_engine::Mode::Normal);
    }

    #[test]
    fn mouse_left_click_moves_cursor() {
        let mut h = TestHarness::new("abc\ndefghi");
        h.ui.resize_all(80, 24);
        let ev = yvim_core::MouseEvent::new(
            MouseEventKind::Down,
            8,
            1,
            KeyModifiers::NONE,
            Some(MouseButton::Left),
        );
        h.editor.handle_mouse(ev, &mut h.vim, &mut h.ui);
        assert_eq!(h.cursor(), (1, 2));
    }

    #[test]
    fn mouse_scroll_down_moves_top_line() {
        let mut h = TestHarness::new("a\nb\nc\nd\ne\nf\ng\nh\ni\nj");
        let win = h.ui.current_tab_mut().current_window_mut();
        win.view.top_line = 0;
        win.height = 4;
        let ev = yvim_core::MouseEvent::new(
            MouseEventKind::ScrollDown,
            0,
            0,
            KeyModifiers::NONE,
            Some(MouseButton::ScrollDown),
        );
        h.editor.handle_mouse(ev, &mut h.vim, &mut h.ui);
        assert_eq!(h.ui.current_tab().current_window().view.top_line, 3);
    }

    #[test]
    fn handle_paste_in_insert_mode_inserts_text() {
        let mut h = TestHarness::new("hello");
        h.feed("i");
        h.editor.handle_paste("XYZ", &mut h.vim, &mut h.ui);
        assert_eq!(h.text(), "XYZhello");
    }

    #[test]
    fn handle_paste_in_normal_mode_pastes_after_cursor() {
        let mut h = TestHarness::new("hello");
        h.editor.handle_paste("XYZ", &mut h.vim, &mut h.ui);
        assert_eq!(h.text(), "hXYZello");
    }

    #[test]
    fn unrecognized_key_in_normal_mode_is_noop() {
        let mut h = TestHarness::new("hello");
        let ev = KeyEvent::new(KeyCode::F(1), KeyModifiers::NONE, KeyEventKind::Press);
        h.editor.handle_key(ev, &mut h.vim, &mut h.ui);
        assert_eq!(h.text(), "hello");
        assert_eq!(h.cursor(), (0, 0));
    }

    #[test]
    fn control_backslash_n_returns_to_normal_from_insert() {
        let mut h = TestHarness::new("hello");
        h.feed("iworld<C-\\><C-n>");
        assert_eq!(h.text(), "worldhello");
        assert_eq!(h.mode(), yvim_vim_engine::Mode::Normal);
    }

    #[test]
    fn control_backslash_n_returns_to_normal_from_visual() {
        let mut h = TestHarness::new("hello world");
        h.feed("vw<C-\\><C-n>");
        assert_eq!(h.mode(), yvim_vim_engine::Mode::Normal);
        assert!(!h.mode().is_visual());
    }

    #[test]
    fn control_backslash_alone_is_consumed_and_pending() {
        let mut h = TestHarness::new("hello");
        h.feed("i<C-\\>");
        assert!(h.editor.terminal_escape_pending);
        assert_eq!(h.mode(), yvim_vim_engine::Mode::Insert);
    }

    #[test]
    fn terminal_key_forwards_bytes() {
        let mut h = TestHarness::new("hello");
        let mock = yvim_ui_terminal::MockProcess::new();
        let term_id = h.editor.terminal_manager.create("/tmp", 80, 24);
        h.editor
            .terminal_manager
            .attach_process(term_id, Box::new(mock.clone()));

        let win = h.ui.current_tab_mut().current_window_mut();
        win.terminal_id = Some(term_id);

        h.vim.set_mode(yvim_vim_engine::Mode::Terminal);
        let key = KeyEvent::new(KeyCode::Char('a'), KeyModifiers::NONE, KeyEventKind::Press);
        let expected = yvim_ui_terminal::input::encode_key_event(&key);
        h.editor.handle_terminal_key(key, &h.ui);
        assert_eq!(mock.written_input(), expected);
    }

    #[test]
    fn terminal_command_opens_terminal() {
        let mut h = TestHarness::new("hello");
        h.feed(":term<CR>");
        assert_eq!(h.mode(), yvim_vim_engine::Mode::Terminal);
        assert!(h.ui.current_tab().current_window().terminal_id.is_some());
    }

    #[test]
    fn terminal_shell_echo_roundtrip() {
        use std::time::{Duration, Instant};

        let mut h = TestHarness::new("hello");
        h.feed(":term<CR>");
        let term_id =
            h.ui.current_tab()
                .current_window()
                .terminal_id
                .expect("terminal created");

        h.editor
            .terminal_manager
            .send_input(term_id, b"echo yvim-terminal-test\n")
            .expect("send to shell");

        let deadline = Instant::now() + Duration::from_secs(5);
        let mut found = false;
        while Instant::now() < deadline {
            if let Some(term) = h.editor.terminal_manager.get_mut(term_id) {
                term.read_and_process_output();
                let lines = term.rows_as_strings();
                if lines.iter().any(|l| l.contains("yvim-terminal-test")) {
                    found = true;
                    break;
                }
            }
            std::thread::sleep(Duration::from_millis(20));
        }
        assert!(found, "shell output did not appear on terminal screen");
    }

    #[test]
    fn bdelete_closes_terminal() {
        let mut h = TestHarness::new("hello");
        h.feed(":term<CR>");
        let term_id =
            h.ui.current_tab()
                .current_window()
                .terminal_id
                .expect("terminal created");
        h.feed("<C-\\><C-n>:bd<CR>");
        assert!(h.editor.terminal_manager.get(term_id).is_none());
        assert!(h.ui.current_tab().current_window().terminal_id.is_none());
        assert_ne!(h.ui.current_tab().current_window().buffer_id, 0);
    }
}
