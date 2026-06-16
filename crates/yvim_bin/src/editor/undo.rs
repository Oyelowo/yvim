use super::*;

impl Editor {
    pub(crate) fn begin_undo_group(&self, buffer_id: u64) -> String {
        self.buffers
            .iter()
            .find(|b| b.id == buffer_id)
            .map(|b| b.to_string())
            .unwrap_or_default()
    }

    pub(crate) fn commit_undo_group(&mut self, buffer_id: u64, before: &str) {
        let after = self
            .buffers
            .iter()
            .find(|b| b.id == buffer_id)
            .map(|b| b.to_string())
            .unwrap_or_default();
        if before == after {
            return;
        }
        let tree = self.undo_trees.entry(buffer_id).or_default();
        tree.push(yvim_vim_undo::Change::Replace {
            pos: 0,
            old_text: before.to_string(),
            new_text: after,
        });
    }

    pub(crate) fn undo(&mut self, ui: &mut yvim_ui::UIManager) {
        let buffer_id = {
            let tab = ui.current_tab();
            let win = tab.current_window();
            win.buffer_id
        };
        let change = self
            .undo_trees
            .get_mut(&buffer_id)
            .and_then(|tree| tree.undo().cloned());
        if let Some(change) = change {
            let reverse = change.reverse();
            if let Some(buf) = self.buffers.iter_mut().find(|b| b.id == buffer_id) {
                let mut text = buf.to_string();
                reverse.apply_to_string(&mut text);
                buf.rope = yvim_rope::Rope::from_str(&text);
                buf.dirty = true;
            }
        }
    }

    pub(crate) fn redo(&mut self, ui: &mut yvim_ui::UIManager) {
        let buffer_id = {
            let tab = ui.current_tab();
            let win = tab.current_window();
            win.buffer_id
        };
        let change = self
            .undo_trees
            .get_mut(&buffer_id)
            .and_then(|tree| tree.redo().cloned());
        if let Some(change) = change
            && let Some(buf) = self.buffers.iter_mut().find(|b| b.id == buffer_id)
        {
            let mut text = buf.to_string();
            change.apply_to_string(&mut text);
            buf.rope = yvim_rope::Rope::from_str(&text);
            buf.dirty = true;
        }
    }

    pub(crate) fn undo_time_travel_backward(&mut self, ui: &mut yvim_ui::UIManager) {
        let buffer_id = {
            let tab = ui.current_tab();
            let win = tab.current_window();
            win.buffer_id
        };
        let count = 1; // Default count for g-
        let changes = self
            .undo_trees
            .get_mut(&buffer_id)
            .map(|tree| tree.time_travel_backward(count));
        if let Some(changes) = changes
            && let Some(buf) = self.buffers.iter_mut().find(|b| b.id == buffer_id)
        {
            let mut text = buf.to_string();
            for change in changes {
                change.apply_to_string(&mut text);
            }
            buf.rope = yvim_rope::Rope::from_str(&text);
            buf.dirty = true;
        }
    }

    pub(crate) fn undo_time_travel_forward(&mut self, ui: &mut yvim_ui::UIManager) {
        let buffer_id = {
            let tab = ui.current_tab();
            let win = tab.current_window();
            win.buffer_id
        };
        let count = 1;
        let changes = self
            .undo_trees
            .get_mut(&buffer_id)
            .map(|tree| tree.time_travel_forward(count));
        if let Some(changes) = changes
            && let Some(buf) = self.buffers.iter_mut().find(|b| b.id == buffer_id)
        {
            let mut text = buf.to_string();
            for change in changes {
                change.apply_to_string(&mut text);
            }
            buf.rope = yvim_rope::Rope::from_str(&text);
            buf.dirty = true;
        }
    }

    pub(crate) fn begin_insert_undo(&mut self, ui: &yvim_ui::UIManager) {
        let buffer_id = {
            let tab = ui.current_tab();
            let win = tab.current_window();
            win.buffer_id
        };
        self.insert_undo_buffer = Some(buffer_id);
        self.insert_undo_before = Some(self.begin_undo_group(buffer_id));
        self.insert_log.clear();
    }

    pub(crate) fn commit_insert_undo(&mut self) {
        if let (Some(buffer_id), Some(before)) = (
            self.insert_undo_buffer.take(),
            self.insert_undo_before.take(),
        ) {
            self.commit_undo_group(buffer_id, &before);
            self.refresh_syntax(buffer_id);
            self.lsp_did_change(buffer_id);
            if !self.insert_log.is_empty() {
                self.last_action = Some(LastAction::Insert {
                    actions: self.insert_log.clone(),
                });
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use crate::editor::harness::TestHarness;

    #[test]
    fn begin_undo_group_returns_current_text() {
        let h = TestHarness::new("hello");
        let before = h.editor.begin_undo_group(1);
        assert_eq!(before, "hello");
    }

    #[test]
    fn commit_undo_group_no_change_does_not_record() {
        let mut h = TestHarness::new("hello");
        let before = h.editor.begin_undo_group(1);
        h.editor.commit_undo_group(1, &before);
        assert!(h.editor.undo_trees.get(&1).is_none());
    }

    #[test]
    fn undo_without_history_is_noop() {
        let mut h = TestHarness::new("hello");
        h.editor.undo(&mut h.ui);
        assert_eq!(h.text(), "hello");
    }

    #[test]
    fn redo_without_history_is_noop() {
        let mut h = TestHarness::new("hello");
        h.editor.redo(&mut h.ui);
        assert_eq!(h.text(), "hello");
    }

    #[test]
    fn undo_redo_round_trip() {
        let mut h = TestHarness::new("hello");
        h.feed("ix<Esc>");
        assert_eq!(h.text(), "xhello");
        h.editor.undo(&mut h.ui);
        assert_eq!(h.text(), "hello");
        h.editor.redo(&mut h.ui);
        assert_eq!(h.text(), "xhello");
    }

    #[test]
    fn time_travel_without_tree_is_noop() {
        let mut h = TestHarness::new("hello");
        h.editor.undo_time_travel_backward(&mut h.ui);
        h.editor.undo_time_travel_forward(&mut h.ui);
        assert_eq!(h.text(), "hello");
    }
}
