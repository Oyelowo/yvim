use super::*;

impl Editor {
    pub(crate) fn execute_search(
        &mut self,
        ui: &mut yvim_ui::UIManager,
        pattern: &str,
        direction: yvim_vim_search::SearchDirection,
    ) {
        self.push_jumplist(ui);
        if pattern.is_empty() {
            return;
        }
        self.search_state
            .set_pattern(yvim_vim_search::SearchPattern {
                pattern: pattern.to_string(),
                direction,
                ..Default::default()
            });
        let tab = ui.current_tab();
        let win = tab.current_window();
        let buf = match self.buffers.iter().find(|b| b.id == win.buffer_id) {
            Some(b) => b,
            None => return,
        };
        let text = buf.to_string();
        self.search_state.current_matches = self.search_state.find_all(&text);
        let cursor_char = buf.line_col_to_char(win.view.cursor.line, win.view.cursor.col);
        let result = match direction {
            yvim_vim_search::SearchDirection::Forward => {
                self.search_state.search_forward(&text, cursor_char)
            }
            yvim_vim_search::SearchDirection::Backward => {
                self.search_state.search_backward(&text, cursor_char)
            }
        };
        if let Some(m) = result {
            let (line, col) = buf.char_to_line_col(m.start);
            let tab = ui.current_tab_mut();
            let win = tab.current_window_mut();
            win.view.cursor.line = line;
            win.view.cursor.col = col;
            win.ensure_cursor_visible();
        }
    }

    pub(crate) fn repeat_search(&mut self, ui: &mut yvim_ui::UIManager, forward: bool) {
        if self.search_state.pattern.pattern.is_empty() {
            return;
        }
        if self.search_state.cached_regex.is_none() {
            self.search_state.cached_regex = self.search_state.pattern.to_regex().ok();
        }
        let tab = ui.current_tab();
        let win = tab.current_window();
        let buf = match self.buffers.iter().find(|b| b.id == win.buffer_id) {
            Some(b) => b,
            None => return,
        };
        let text = buf.to_string();
        self.search_state.current_matches = self.search_state.find_all(&text);
        let cursor_char = buf.line_col_to_char(win.view.cursor.line, win.view.cursor.col);
        let result = if forward {
            self.search_state.next(&text, cursor_char)
        } else {
            self.search_state.prev(&text, cursor_char)
        };
        if let Some(m) = result {
            let (line, col) = buf.char_to_line_col(m.start);
            let tab = ui.current_tab_mut();
            let win = tab.current_window_mut();
            win.view.cursor.line = line;
            win.view.cursor.col = col;
            win.ensure_cursor_visible();
        }
    }

    pub(crate) fn word_under_cursor(&self, ui: &yvim_ui::UIManager) -> Option<String> {
        let tab = ui.current_tab();
        let win = tab.current_window();
        let buf = self.buffers.iter().find(|b| b.id == win.buffer_id)?;
        let line = buf.line(win.view.cursor.line);
        let chars: Vec<char> = line.chars().collect();
        if chars.is_empty() {
            return None;
        }
        let col = win.view.cursor.col.min(chars.len() - 1);
        let is_word_char = |c: char| c.is_alphanumeric() || c == '_';
        if !is_word_char(chars[col]) {
            return None;
        }
        let mut start = col;
        while start > 0 && is_word_char(chars[start - 1]) {
            start -= 1;
        }
        let mut end = col + 1;
        while end < chars.len() && is_word_char(chars[end]) {
            end += 1;
        }
        Some(chars[start..end].iter().collect())
    }
}

#[cfg(test)]
mod tests {
    use crate::editor::harness::TestHarness;

    #[test]
    fn execute_search_empty_pattern_is_noop() {
        let mut h = TestHarness::new("hello world");
        h.editor
            .execute_search(&mut h.ui, "", yvim_vim_search::SearchDirection::Forward);
        assert_eq!(h.cursor(), (0, 0));
        assert!(h.editor.search_state.current_matches.is_empty());
    }

    #[test]
    fn repeat_search_without_pattern_is_noop() {
        let mut h = TestHarness::new("hello world");
        h.editor.repeat_search(&mut h.ui, true);
        assert_eq!(h.cursor(), (0, 0));
    }

    #[test]
    fn word_under_cursor_rejects_non_word_char() {
        let mut h = TestHarness::new("  hello");
        h.feed("0");
        assert_eq!(h.editor.word_under_cursor(&h.ui), None);
    }

    #[test]
    fn word_under_cursor_extracts_word() {
        let mut h = TestHarness::new("hello world");
        assert_eq!(h.editor.word_under_cursor(&h.ui), Some("hello".to_string()));
        h.feed("w");
        assert_eq!(h.editor.word_under_cursor(&h.ui), Some("world".to_string()));
    }
}
