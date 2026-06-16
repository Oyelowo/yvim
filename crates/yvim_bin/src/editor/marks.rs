use super::*;

impl Editor {
    pub(crate) fn set_mark(&mut self, ui: &yvim_ui::UIManager, name: char) {
        let tab = ui.current_tab();
        let win = tab.current_window();
        let buffer_id = win.buffer_id;
        let line = win.view.cursor.line;
        let col = win.view.cursor.col;
        let _ = self.marks.set(name, buffer_id, line, col);
    }

    pub(crate) fn jump_to_mark(&mut self, ui: &mut yvim_ui::UIManager, name: char, exact: bool) {
        let tab = ui.current_tab();
        let win = tab.current_window();
        let buffer_id = win.buffer_id;
        let Some(mark) = self.marks.get(name, buffer_id) else {
            return;
        };
        if !self.buffers.iter().any(|b| b.id == mark.buffer_id) {
            return;
        }
        // Push current position to jumplist before jumping
        self.push_jumplist(ui);
        let tab = ui.current_tab_mut();
        let win = tab.current_window_mut();
        if mark.buffer_id != buffer_id {
            win.buffer_id = mark.buffer_id;
        }
        win.view.cursor.line = mark.pos.line;
        win.view.cursor.col = if exact { mark.pos.col } else { 0 };
        win.ensure_cursor_visible();
    }

    pub(crate) fn push_jumplist(&mut self, ui: &yvim_ui::UIManager) {
        let tab = ui.current_tab();
        let win = tab.current_window();
        let window_id = win.id.0;
        let buffer_id = win.buffer_id;
        let line = win.view.cursor.line;
        let col = win.view.cursor.col;
        self.jumplist
            .get_or_create(window_id)
            .push(yvim_vim_jumplist::Jump {
                buffer_id,
                line,
                col,
            });
    }

    pub(crate) fn jump_back(&mut self, ui: &mut yvim_ui::UIManager) {
        let tab = ui.current_tab();
        let win = tab.current_window();
        let window_id = win.id.0;
        let Some(jl) = self.jumplist.get_mut(window_id) else {
            return;
        };
        let Some(jump) = jl.backward(1).cloned() else {
            return;
        };
        if !self.buffers.iter().any(|b| b.id == jump.buffer_id) {
            return;
        }
        let tab = ui.current_tab_mut();
        let win = tab.current_window_mut();
        if let Some(buf) = self.buffers.iter().find(|b| b.id == jump.buffer_id) {
            win.buffer_id = buf.id;
        }
        win.view.cursor.line = jump.line;
        win.view.cursor.col = jump.col;
        win.ensure_cursor_visible();
    }

    pub(crate) fn jump_forward(&mut self, ui: &mut yvim_ui::UIManager) {
        let tab = ui.current_tab();
        let win = tab.current_window();
        let window_id = win.id.0;
        let Some(jl) = self.jumplist.get_mut(window_id) else {
            return;
        };
        let Some(jump) = jl.forward(1).cloned() else {
            return;
        };
        if !self.buffers.iter().any(|b| b.id == jump.buffer_id) {
            return;
        }
        let tab = ui.current_tab_mut();
        let win = tab.current_window_mut();
        if let Some(buf) = self.buffers.iter().find(|b| b.id == jump.buffer_id) {
            win.buffer_id = buf.id;
        }
        win.view.cursor.line = jump.line;
        win.view.cursor.col = jump.col;
        win.ensure_cursor_visible();
    }
}

#[cfg(test)]
mod tests {
    use crate::editor::harness::TestHarness;

    #[test]
    fn set_and_jump_to_mark() {
        let mut h = TestHarness::new("hello world");
        h.feed("5lma");
        assert_eq!(h.cursor(), (0, 5));
        h.feed("$");
        assert_eq!(h.cursor(), (0, 10));
        h.feed("`a");
        assert_eq!(h.cursor(), (0, 5));
    }

    #[test]
    fn jump_to_mark_line_only_uses_column_zero() {
        let mut h = TestHarness::new("hello world");
        h.feed("5lma$'a");
        assert_eq!(h.cursor(), (0, 0));
    }

    #[test]
    fn jump_to_missing_mark_is_noop() {
        let mut h = TestHarness::new("hello");
        h.feed("`z");
        assert_eq!(h.cursor(), (0, 0));
    }

    #[test]
    fn jump_list_back_and_forward() {
        let mut h = TestHarness::new("a\nb\nc");
        h.feed("G");
        assert_eq!(h.cursor(), (2, 0));
        h.editor.push_jumplist(&h.ui);
        h.feed("gg");
        assert_eq!(h.cursor(), (0, 0));
        h.editor.push_jumplist(&h.ui);
        h.editor.jump_back(&mut h.ui);
        assert_eq!(h.cursor(), (2, 0));
        h.editor.jump_forward(&mut h.ui);
        assert_eq!(h.cursor(), (0, 0));
    }

    #[test]
    fn jump_to_mark_in_deleted_buffer_is_noop() {
        let mut h = TestHarness::new("hello");
        h.feed("maz");
        h.editor.buffers.clear();
        h.feed("`a");
        assert_eq!(h.cursor(), (0, 0));
    }
}
