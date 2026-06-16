use super::*;

impl Editor {
    pub(crate) fn open_new_line(
        &mut self,
        vim: &mut yvim_vim_engine::VimState,
        ui: &mut yvim_ui::UIManager,
        above: bool,
    ) {
        let buffer_id = {
            let tab = ui.current_tab();
            let win = tab.current_window();
            win.buffer_id
        };
        let before = self.begin_undo_group(buffer_id);
        let tab = ui.current_tab_mut();
        let win = tab.current_window_mut();
        let buf = self
            .buffers
            .iter_mut()
            .find(|b| b.id == buffer_id)
            .expect("buffer for window");
        let line = win.view.cursor.line;
        let insert_line = if above { line } else { line + 1 };
        let char_idx = buf.line_to_char(insert_line.min(buf.line_count()));
        buf.insert_str(char_idx, "\n");
        buf.dirty = true;
        win.view.cursor.line = insert_line;
        win.view.cursor.col = 0;
        win.ensure_cursor_visible();
        vim.enter_insert();
        self.begin_insert_undo(ui);
        self.commit_undo_group(buffer_id, &before);
        self.refresh_syntax(buffer_id);
    }

    pub(crate) fn paste(
        &mut self,
        vim: &mut yvim_vim_engine::VimState,
        ui: &mut yvim_ui::UIManager,
        before: bool,
    ) {
        // Resolve the content to paste *before* deleting a visual selection,
        // because the deletion would overwrite the unnamed register.
        let mut content = self.registers.get_unnamed().clone();
        if content.is_empty()
            && let Some(text) = self.clipboard.get_text()
        {
            content = yvim_vim_registers::RegisterContent::from_str(
                &text,
                yvim_vim_registers::RegisterType::Charwise,
            );
        }

        // In visual mode, paste replaces the current selection.
        if vim.mode.is_visual() {
            self.apply_visual_operator(ui, vim, yvim_vim_engine::Operator::Delete);
            // Deleting leaves us in normal mode. Continue below to paste the
            // content that was in the register before the deletion.
        }

        let buffer_id = {
            let tab = ui.current_tab();
            let win = tab.current_window();
            win.buffer_id
        };
        let before_text = self.begin_undo_group(buffer_id);
        if content.is_empty() {
            return;
        }

        let tab = ui.current_tab_mut();
        let win = tab.current_window_mut();
        let buffer_id = win.buffer_id;
        let buf = self
            .buffers
            .iter_mut()
            .find(|b| b.id == buffer_id)
            .expect("buffer for window");
        let line = win.view.cursor.line;
        let col = win.view.cursor.col;

        match content.reg_type {
            yvim_vim_registers::RegisterType::Linewise => {
                let insert_line = if before { line } else { line + 1 };
                let char_idx = buf.line_to_char(insert_line.min(buf.line_count()));
                let mut text = content.to_text();
                // When pasting after the last line of a file that does not end
                // in a newline, the yanked line(s) must start on a new line.
                if insert_line == buf.line_count()
                    && !buf.is_empty()
                    && !buf.to_text().ends_with('\n')
                {
                    text.insert(0, '\n');
                }
                buf.insert_str(char_idx, &text);
                buf.dirty = true;
                win.view.cursor.line = insert_line;
                // Cursor lands on the first non-whitespace character of the
                // pasted line, matching Vim behavior.
                let first_pasted_line = text.trim_start_matches('\n').lines().next().unwrap_or("");
                win.view.cursor.col = first_pasted_line
                    .chars()
                    .position(|c| !c.is_whitespace())
                    .unwrap_or(0);
            }
            _ => {
                let text = content.to_text();
                let line_len = buf.line(line).chars().count();
                // Compute the column where the first pasted character will
                // appear. `before` inserts before the cursor; otherwise we
                // insert after it, clamping to the end of the line.
                let insert_col = if before {
                    col.min(line_len)
                } else {
                    (col + 1).min(line_len)
                };
                let char_idx = buf.line_col_to_char(line, insert_col);
                buf.insert_str(char_idx.min(buf.len()), &text);
                buf.dirty = true;
                // Place the cursor on the last character of the pasted text.
                // For multi-line charwise pastes this is the last character
                // of the last pasted line.
                let pasted_lines: Vec<&str> = text.lines().collect();
                let last_line_len = pasted_lines.last().map(|s| s.chars().count()).unwrap_or(0);
                if pasted_lines.len() > 1 {
                    win.view.cursor.line = line + pasted_lines.len() - 1;
                    win.view.cursor.col = last_line_len.saturating_sub(1);
                } else {
                    win.view.cursor.col = insert_col + last_line_len.saturating_sub(1);
                }
            }
        }
        win.ensure_cursor_visible();
        vim.set_mode(yvim_vim_engine::Mode::Normal);
        self.commit_undo_group(buffer_id, &before_text);
        self.refresh_syntax(buffer_id);
        self.lsp_did_change(buffer_id);
    }

    pub(crate) fn join_lines(
        &mut self,
        vim: &mut yvim_vim_engine::VimState,
        ui: &mut yvim_ui::UIManager,
        add_space: bool,
    ) {
        let buffer_id = {
            let tab = ui.current_tab();
            let win = tab.current_window();
            win.buffer_id
        };
        let before = self.begin_undo_group(buffer_id);
        let tab = ui.current_tab_mut();
        let win = tab.current_window_mut();
        let buf = match self.buffers.iter_mut().find(|b| b.id == buffer_id) {
            Some(b) => b,
            None => return,
        };
        let line = win.view.cursor.line;
        let count = vim.take_count().max(1);
        let lines: Vec<String> = (0..buf.line_count()).map(|i| buf.line(i)).collect();
        let ctx = yvim_vim_operators::OperatorContext {
            lines: &lines,
            start_line: line,
            start_col: 0,
            end_line: (line + count).min(lines.len().saturating_sub(1)),
            end_col: usize::MAX,
            inclusive: true,
            linewise: true,
        };
        let result = yvim_vim_operators::op_join(&ctx, add_space);
        buf.rope = yvim_rope::Rope::from_str(&result.new_text);
        buf.dirty = true;
        win.view.cursor.line = result.cursor_line;
        win.view.cursor.col = result.cursor_col;
        win.ensure_cursor_visible();
        self.commit_undo_group(buffer_id, &before);
        self.refresh_syntax(buffer_id);
        self.lsp_did_change(buffer_id);
    }

    pub(crate) fn toggle_case(
        &mut self,
        _vim: &mut yvim_vim_engine::VimState,
        ui: &mut yvim_ui::UIManager,
    ) {
        let buffer_id = {
            let tab = ui.current_tab();
            let win = tab.current_window();
            win.buffer_id
        };
        let before = self.begin_undo_group(buffer_id);
        self.edit_current_buffer(ui, |buf, line, col| {
            let text = buf.line(line);
            let chars: Vec<char> = text.chars().collect();
            if col < chars.len() {
                let idx = buf.line_col_to_char(line, col);
                let ch = chars[col];
                let new_ch = if ch.is_lowercase() {
                    ch.to_uppercase().next().unwrap_or(ch)
                } else {
                    ch.to_lowercase().next().unwrap_or(ch)
                };
                buf.delete_range(idx, idx + ch.len_utf8());
                buf.insert_str(idx, &new_ch.to_string());
                (line, col + 1)
            } else {
                (line, col)
            }
        });
        self.commit_undo_group(buffer_id, &before);
        self.refresh_syntax(buffer_id);
    }

    pub(crate) fn repeat_last_action(
        &mut self,
        vim: &mut yvim_vim_engine::VimState,
        ui: &mut yvim_ui::UIManager,
    ) {
        let action = match self.last_action.clone() {
            Some(a) => a,
            None => return,
        };
        match action {
            LastAction::Operator { op, range } => {
                self.apply_operator_range(
                    ui,
                    vim,
                    op,
                    range.start_line,
                    range.end_line,
                    range.start_col,
                    range.end_col,
                    range.inclusive,
                    range.linewise,
                    matches!(op, yvim_vim_engine::Operator::Change),
                );
            }
            LastAction::Insert { actions } => {
                let buffer_id = {
                    let tab = ui.current_tab();
                    let win = tab.current_window();
                    win.buffer_id
                };
                let before = self.begin_undo_group(buffer_id);
                for action in actions {
                    match action {
                        InsertAction::Type(c) => {
                            self.edit_current_buffer(ui, |buf, line, col| {
                                let idx = buf.line_col_to_char(line, col);
                                buf.insert_char(idx, c);
                                (line, col + 1)
                            });
                        }
                        InsertAction::Backspace => {
                            self.edit_current_buffer(ui, |buf, line, col| {
                                if col > 0 {
                                    let idx = buf.line_col_to_char(line, col);
                                    buf.delete_range(idx - 1, idx);
                                    (line, col - 1)
                                } else if line > 0 {
                                    let prev_len = buf.line(line - 1).chars().count();
                                    let idx = buf.line_to_char(line);
                                    buf.delete_range(idx - 1, idx);
                                    (line - 1, prev_len)
                                } else {
                                    (line, col)
                                }
                            });
                        }
                        InsertAction::Delete => {
                            self.edit_current_buffer(ui, |buf, line, col| {
                                let idx = buf.line_col_to_char(line, col);
                                if idx < buf.len() {
                                    buf.delete_range(idx, idx + 1);
                                }
                                (line, col)
                            });
                        }
                        InsertAction::Newline => {
                            self.edit_current_buffer(ui, |buf, line, col| {
                                let idx = buf.line_col_to_char(line, col);
                                buf.insert_str(idx, "\n");
                                (line + 1, 0)
                            });
                        }
                    }
                }
                self.commit_undo_group(buffer_id, &before);
                self.refresh_syntax(buffer_id);
            }
        }
    }

    pub(crate) fn open_oil_buffer(&mut self, ui: &mut yvim_ui::UIManager, dir: &std::path::Path) {
        let mut tree = yvim_ui_tree::FileTree::new(dir);
        tree.enter_oil_mode();
        let id = self.next_buffer_id;
        self.next_buffer_id += 1;
        let mut buf = yvim_buffer::Buffer::new(id);
        buf.name = format!("oil://{}", dir.display());
        buf.rope = yvim_rope::Rope::from_str(&tree.oil_buffer.join("\n"));
        buf.dirty = false;
        self.buffers.push(buf);
        self.oil_trees.insert(id, tree);
        let tab = ui.current_tab_mut();
        let win = tab.current_window_mut();
        win.buffer_id = id;
        win.view.cursor.line = 0;
        win.view.cursor.col = 0;
        win.ensure_cursor_visible();
    }
}

#[cfg(test)]
mod tests {
    use crate::editor::harness::TestHarness;

    #[test]
    fn open_line_below_and_above() {
        let mut h = TestHarness::new("hello");
        h.feed("ox<Esc>");
        assert_eq!(h.text(), "hello\nx");
        assert_eq!(h.cursor(), (1, 0));

        let mut h = TestHarness::new("hello");
        h.feed("Ox<Esc>");
        assert_eq!(h.text(), "x\nhello");
        assert_eq!(h.cursor(), (0, 0));
    }

    #[test]
    fn paste_empty_register_does_nothing() {
        let mut h = TestHarness::new("hello");
        h.editor.registers.clear();
        h.editor.clipboard = yvim_clipboard::Clipboard::with_provider(yvim_clipboard::NoopProvider);
        h.feed("p");
        assert_eq!(h.text(), "hello");
    }

    #[test]
    fn paste_linewise_at_eof_without_trailing_newline() {
        let mut h = TestHarness::new("alpha");
        h.feed("yyP");
        assert_eq!(h.text(), "alpha\nalpha");
    }

    #[test]
    fn paste_charwise_multiline() {
        let mut h = TestHarness::new("a\nb");
        h.feed("0y$jp");
        assert_eq!(h.text(), "a\nba");
    }

    #[test]
    fn join_lines_no_space() {
        let mut h = TestHarness::new("hello\nworld");
        h.feed("gJ");
        assert_eq!(h.text(), "helloworld");
    }

    #[test]
    fn toggle_case_upper_to_lower() {
        let mut h = TestHarness::new("Hello");
        h.feed("~");
        assert_eq!(h.text(), "hello");
        assert_eq!(h.cursor(), (0, 1));
    }

    #[test]
    fn toggle_case_at_end_of_line_toggles_last_char() {
        let mut h = TestHarness::new("hi");
        h.feed("$~");
        assert_eq!(h.text(), "hI");
    }

    #[test]
    fn repeat_last_action_inserts_text() {
        let mut h = TestHarness::new("hello");
        h.feed("ix<Esc>");
        assert_eq!(h.text(), "xhello");
        h.feed("0.");
        assert_eq!(h.text(), "xxhello");
    }

    #[test]
    fn repeat_last_action_with_no_action_is_noop() {
        let mut h = TestHarness::new("hello");
        h.feed(".");
        assert_eq!(h.text(), "hello");
    }
}
