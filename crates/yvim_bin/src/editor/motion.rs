use super::*;

impl Editor {
    pub(crate) fn resolve_operator_motion(
        &mut self,
        key: yvim_core::KeyEvent,
        ui: &mut yvim_ui::UIManager,
        count: usize,
    ) -> Option<yvim_vim_motions::MotionRange> {
        use yvim_core::KeyCode;

        let (lines, current_line, current_col) = {
            let tab = ui.current_tab();
            let win = tab.current_window();
            let buf = self
                .buffers
                .iter()
                .find(|b| b.id == win.buffer_id)
                .expect("buffer for window");
            let lines: Vec<String> = (0..buf.line_count()).map(|i| buf.line(i)).collect();
            (lines, win.view.cursor.line, win.view.cursor.col)
        };

        let ctx = yvim_vim_motions::MotionContext {
            lines: &lines,
            current_line,
            current_col,
            count,
            line_count: lines.len(),
            screen_height: None,
            top_line: None,
        };

        let mut range = match key.code {
            KeyCode::Char('h') => yvim_vim_motions::motion_h(&ctx),
            KeyCode::Char('j') => yvim_vim_motions::motion_j(&ctx),
            KeyCode::Char('k') => yvim_vim_motions::motion_k(&ctx),
            KeyCode::Char('l') => yvim_vim_motions::motion_l(&ctx),
            KeyCode::Char('w') => yvim_vim_motions::motion_w(&ctx),
            KeyCode::Char('b') => yvim_vim_motions::motion_b(&ctx),
            KeyCode::Char('e') => yvim_vim_motions::motion_e(&ctx),
            KeyCode::Char('W') => yvim_vim_motions::motion_W(&ctx),
            KeyCode::Char('B') => yvim_vim_motions::motion_B(&ctx),
            KeyCode::Char('E') => yvim_vim_motions::motion_E(&ctx),
            KeyCode::Char('0') => yvim_vim_motions::motion_0(&ctx),
            KeyCode::Char('^') => yvim_vim_motions::motion_caret(&ctx),
            KeyCode::Char('$') => yvim_vim_motions::motion_dollar(&ctx),
            KeyCode::Char('G') => yvim_vim_motions::motion_G(&ctx),
            KeyCode::Char('{') => yvim_vim_motions::motion_paragraph_backward(&ctx),
            KeyCode::Char('}') => yvim_vim_motions::motion_paragraph_forward(&ctx),
            KeyCode::Char('(') => yvim_vim_motions::motion_sentence_backward(&ctx),
            KeyCode::Char(')') => yvim_vim_motions::motion_sentence_forward(&ctx),
            KeyCode::Char('|') => yvim_vim_motions::motion_goto_column(&ctx),
            _ => return None,
        };

        // Motion functions return the *destination* as both start and end. When
        // used as an operator range, the range must begin at the cursor.
        range.start_line = current_line;
        range.start_col = current_col;

        // Vim word motions starting in whitespace are special: the operator
        // deletes the whitespace and the target word(s), not just the space
        // before the word. Re-run the motion with count+1 to find the start of
        // the word after the target and use that as the exclusive end.
        if matches!(key.code, KeyCode::Char('w') | KeyCode::Char('W')) {
            let text = lines.get(current_line).map(|s| s.as_str()).unwrap_or("");
            let chars: Vec<char> = text.chars().collect();
            if current_col < chars.len() && chars[current_col].is_whitespace() {
                let next_ctx = yvim_vim_motions::MotionContext {
                    count: count.saturating_add(1),
                    ..ctx
                };
                let next = match key.code {
                    KeyCode::Char('w') => yvim_vim_motions::motion_w(&next_ctx),
                    KeyCode::Char('W') => yvim_vim_motions::motion_W(&next_ctx),
                    _ => unreachable!(),
                };
                if next.end_line == range.end_line && next.end_col > range.end_col {
                    range.end_col = next.end_col;
                }
            }
        }

        Some(range)
    }

    pub(crate) fn resolve_operator_g_motion(
        &mut self,
        key: yvim_core::KeyEvent,
        ui: &mut yvim_ui::UIManager,
        count: usize,
    ) -> Option<yvim_vim_motions::MotionRange> {
        use yvim_core::KeyCode;

        let (lines, current_line, current_col) = {
            let tab = ui.current_tab();
            let win = tab.current_window();
            let buf = self
                .buffers
                .iter()
                .find(|b| b.id == win.buffer_id)
                .expect("buffer for window");
            let lines: Vec<String> = (0..buf.line_count()).map(|i| buf.line(i)).collect();
            (lines, win.view.cursor.line, win.view.cursor.col)
        };

        let ctx = yvim_vim_motions::MotionContext {
            lines: &lines,
            current_line,
            current_col,
            count,
            line_count: lines.len(),
            screen_height: None,
            top_line: None,
        };

        let mut range = match key.code {
            KeyCode::Char('g') => yvim_vim_motions::motion_gg(&ctx),
            KeyCode::Char('e') => yvim_vim_motions::motion_ge(&ctx),
            KeyCode::Char('E') => yvim_vim_motions::motion_gE(&ctx),
            KeyCode::Char('j') => yvim_vim_motions::motion_gj(&ctx),
            KeyCode::Char('k') => yvim_vim_motions::motion_gk(&ctx),
            KeyCode::Char('0') => yvim_vim_motions::motion_g0(&ctx),
            KeyCode::Char('^') => yvim_vim_motions::motion_gcaret(&ctx),
            KeyCode::Char('$') => yvim_vim_motions::motion_gdollar(&ctx),
            _ => return None,
        };

        // Operator ranges start from the cursor.
        range.start_line = current_line;
        range.start_col = current_col;
        Some(range)
    }

    pub(crate) fn resolve_text_object_char(
        &self,
        key: yvim_core::KeyEvent,
        ui: &yvim_ui::UIManager,
        inner: bool,
    ) -> Option<yvim_vim_motions::MotionRange> {
        use yvim_core::KeyCode;

        let tab = ui.current_tab();
        let win = tab.current_window();
        let buf = self.buffers.iter().find(|b| b.id == win.buffer_id)?;
        let lines: Vec<String> = (0..buf.line_count()).map(|i| buf.line(i)).collect();
        let ctx = yvim_vim_motions::MotionContext {
            lines: &lines,
            current_line: win.view.cursor.line,
            current_col: win.view.cursor.col,
            count: 1,
            line_count: lines.len(),
            screen_height: None,
            top_line: None,
        };

        let range = match key.code {
            KeyCode::Char('w') => yvim_vim_motions::text_object_word(&ctx, inner),
            KeyCode::Char('W') => yvim_vim_motions::text_object_big_word(&ctx, inner),
            KeyCode::Char('\'') | KeyCode::Char('"') | KeyCode::Char('`') => {
                if let KeyCode::Char(q) = key.code {
                    yvim_vim_motions::text_object_quote(&ctx, q, inner)
                } else {
                    return None;
                }
            }
            KeyCode::Char('(') | KeyCode::Char(')') => {
                yvim_vim_motions::text_object_bracket(&ctx, '(', ')', inner)
            }
            KeyCode::Char('{') | KeyCode::Char('}') => {
                yvim_vim_motions::text_object_bracket(&ctx, '{', '}', inner)
            }
            KeyCode::Char('[') | KeyCode::Char(']') => {
                yvim_vim_motions::text_object_bracket(&ctx, '[', ']', inner)
            }
            KeyCode::Char('<') | KeyCode::Char('>') => {
                yvim_vim_motions::text_object_bracket(&ctx, '<', '>', inner)
            }
            KeyCode::Char('p') => yvim_vim_motions::text_object_paragraph(&ctx, inner),
            KeyCode::Char('s') => yvim_vim_motions::text_object_sentence(&ctx, inner),
            KeyCode::Char('t') => yvim_vim_motions::text_object_tag(&ctx, inner),
            KeyCode::Char('l') | KeyCode::Char('_') => {
                yvim_vim_motions::text_object_line(&ctx, inner)
            }
            _ => return None,
        };
        Some(range)
    }

    pub(crate) fn execute_motion<F>(
        &mut self,
        vim: &mut yvim_vim_engine::VimState,
        ui: &mut yvim_ui::UIManager,
        f: F,
    ) where
        F: FnOnce(&yvim_vim_motions::MotionContext<'_>) -> yvim_vim_motions::MotionRange,
    {
        let count = vim.take_count();
        self.execute_motion_with_count(vim, ui, count, f);
    }

    pub(crate) fn execute_motion_with_count<F>(
        &mut self,
        _vim: &mut yvim_vim_engine::VimState,
        ui: &mut yvim_ui::UIManager,
        count: usize,
        f: F,
    ) where
        F: FnOnce(&yvim_vim_motions::MotionContext<'_>) -> yvim_vim_motions::MotionRange,
    {
        let tab = ui.current_tab_mut();
        let win = tab.current_window_mut();
        let buffer_id = win.buffer_id;
        let buf = self
            .buffers
            .iter()
            .find(|b| b.id == buffer_id)
            .expect("buffer for window");
        let lines: Vec<String> = (0..buf.line_count()).map(|i| buf.line(i)).collect();
        let ctx = yvim_vim_motions::MotionContext {
            lines: &lines,
            current_line: win.view.cursor.line,
            current_col: win.view.cursor.col,
            count,
            line_count: lines.len(),
            screen_height: None,
            top_line: None,
        };
        let result = f(&ctx);
        let target_line_len = buf.line(result.end_line).chars().count();
        let max_col = target_line_len.saturating_sub(1);
        win.view.cursor.line = result.end_line;
        win.view.cursor.col = result.end_col.min(max_col);
        win.ensure_cursor_visible();
    }

    pub(crate) fn execute_screen_motion<F>(
        &mut self,
        _vim: &mut yvim_vim_engine::VimState,
        ui: &mut yvim_ui::UIManager,
        count: usize,
        f: F,
    ) where
        F: FnOnce(&yvim_vim_motions::MotionContext<'_>) -> yvim_vim_motions::MotionRange,
    {
        let tab = ui.current_tab_mut();
        let win = tab.current_window_mut();
        let buffer_id = win.buffer_id;
        let buf = self
            .buffers
            .iter()
            .find(|b| b.id == buffer_id)
            .expect("buffer for window");
        let lines: Vec<String> = (0..buf.line_count()).map(|i| buf.line(i)).collect();
        let ctx = yvim_vim_motions::MotionContext {
            lines: &lines,
            current_line: win.view.cursor.line,
            current_col: win.view.cursor.col,
            count,
            line_count: lines.len(),
            screen_height: Some(win.content_height()),
            top_line: Some(win.view.top_line),
        };
        let result = f(&ctx);
        let target_line_len = buf.line(result.end_line).chars().count();
        let max_col = target_line_len.saturating_sub(1);
        win.view.cursor.line = result.end_line;
        win.view.cursor.col = result.end_col.min(max_col);
        win.ensure_cursor_visible();
    }

    pub(crate) fn execute_visual_motion<F>(
        &mut self,
        vim: &mut yvim_vim_engine::VimState,
        ui: &mut yvim_ui::UIManager,
        f: F,
    ) where
        F: FnOnce(&yvim_vim_motions::MotionContext<'_>) -> yvim_vim_motions::MotionRange,
    {
        let tab = ui.current_tab_mut();
        let win = tab.current_window_mut();
        let buffer_id = win.buffer_id;
        let buf = self
            .buffers
            .iter()
            .find(|b| b.id == buffer_id)
            .expect("buffer for window");
        let lines: Vec<String> = (0..buf.line_count()).map(|i| buf.line(i)).collect();
        let ctx = yvim_vim_motions::MotionContext {
            lines: &lines,
            current_line: win.view.cursor.line,
            current_col: win.view.cursor.col,
            count: 1,
            line_count: lines.len(),
            screen_height: None,
            top_line: None,
        };
        let result = f(&ctx);
        let target_line_len = buf.line(result.end_line).chars().count();
        let max_col = target_line_len.saturating_sub(1);
        win.view.cursor.line = result.end_line;
        win.view.cursor.col = result.end_col.min(max_col);
        win.ensure_cursor_visible();
        vim.update_visual_cursor(win.view.cursor.line, win.view.cursor.col);
    }
}

#[cfg(test)]
mod tests {
    use crate::editor::harness::TestHarness;
    use yvim_core::{KeyCode, KeyEvent, KeyEventKind, KeyModifiers};

    fn key(c: char) -> KeyEvent {
        KeyEvent::new(KeyCode::Char(c), KeyModifiers::NONE, KeyEventKind::Press)
    }

    #[test]
    fn resolve_operator_motion_unknown_returns_none() {
        let mut h = TestHarness::new("hello");
        let range = h.editor.resolve_operator_motion(key('z'), &mut h.ui, 1);
        assert!(range.is_none());
    }

    #[test]
    fn resolve_operator_motion_sets_start_to_cursor() {
        let mut h = TestHarness::new("hello world");
        h.feed("5l");
        let range = h
            .editor
            .resolve_operator_motion(key('e'), &mut h.ui, 1)
            .unwrap();
        assert_eq!((range.start_line, range.start_col), (0, 5));
        assert_eq!((range.end_line, range.end_col), (0, 10));
    }

    #[test]
    fn execute_motion_clamps_to_line_length() {
        let mut h = TestHarness::new("hi");
        h.feed("$100l");
        assert_eq!(h.cursor(), (0, 1));
    }

    #[test]
    fn resolve_text_object_char_unknown_returns_none() {
        let h = TestHarness::new("hello");
        let range = h.editor.resolve_text_object_char(key('z'), &h.ui, true);
        assert!(range.is_none());
    }

    #[test]
    fn resolve_text_object_char_inner_word() {
        let h = TestHarness::new("hello world");
        let range = h
            .editor
            .resolve_text_object_char(key('w'), &h.ui, true)
            .unwrap();
        assert_eq!((range.start_line, range.start_col), (0, 0));
        assert_eq!((range.end_line, range.end_col), (0, 4));
    }

    #[test]
    fn resolve_operator_g_motion_gg() {
        let mut h = TestHarness::new("a\nb\nc");
        h.feed("G");
        let range = h
            .editor
            .resolve_operator_g_motion(key('g'), &mut h.ui, 1)
            .unwrap();
        assert_eq!(range.end_line, 0);
    }
}
