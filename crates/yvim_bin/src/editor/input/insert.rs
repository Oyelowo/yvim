use crate::editor::*;

impl Editor {
    pub(crate) fn handle_insert_key(
        &mut self,
        key: yvim_core::KeyEvent,
        vim: &mut yvim_vim_engine::VimState,
        ui: &mut yvim_ui::UIManager,
    ) {
        use yvim_core::KeyCode;

        match key.code {
            KeyCode::Escape => {
                self.insert_escape_pending = None;
                self.commit_insert_undo();
                vim.set_mode(yvim_vim_engine::Mode::Normal);
                // Move cursor back one char like Vim
                let tab = ui.current_tab_mut();
                let win = tab.current_window_mut();
                if win.view.cursor.col > 0 {
                    win.view.cursor.col -= 1;
                }
            }
            KeyCode::Enter => {
                self.insert_log.push(InsertAction::Newline);
                self.edit_current_buffer(ui, |buf, line, col| {
                    let idx = buf.line_col_to_char(line, col);
                    buf.insert_str(idx, "\n");
                    (line + 1, 0)
                });
            }
            KeyCode::Backspace => {
                self.insert_log.push(InsertAction::Backspace);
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
            KeyCode::Delete => {
                self.insert_log.push(InsertAction::Delete);
                self.edit_current_buffer(ui, |buf, line, col| {
                    let idx = buf.line_col_to_char(line, col);
                    if idx < buf.len() {
                        buf.delete_range(idx, idx + 1);
                    }
                    (line, col)
                });
            }
            KeyCode::Char(c) => {
                if self.insert_escape_pending == Some('j') && (c == 'j' || c == 'k') {
                    // Complete jj/jk escape sequence: remove the prior 'j' and exit insert.
                    self.edit_current_buffer(ui, |buf, line, col| {
                        let idx = buf.line_col_to_char(line, col);
                        if col > 0 {
                            buf.delete_range(idx - 1, idx);
                            (line, col - 1)
                        } else {
                            (line, col)
                        }
                    });
                    // The pending 'j' was recorded in the insert log but is now
                    // deleted from the buffer; remove it so `.` repeat is accurate.
                    if let Some(InsertAction::Type('j')) = self.insert_log.last() {
                        self.insert_log.pop();
                    }
                    self.insert_escape_pending = None;
                    self.commit_insert_undo();
                    vim.set_mode(yvim_vim_engine::Mode::Normal);
                    let tab = ui.current_tab_mut();
                    let win = tab.current_window_mut();
                    if win.view.cursor.col > 0 {
                        win.view.cursor.col -= 1;
                    }
                } else {
                    self.insert_escape_pending = if c == 'j' { Some('j') } else { None };
                    self.insert_log.push(InsertAction::Type(c));
                    self.edit_current_buffer(ui, |buf, line, col| {
                        let idx = buf.line_col_to_char(line, col);
                        buf.insert_char(idx, c);
                        (line, col + 1)
                    });
                }
            }
            _ => {
                self.insert_escape_pending = None;
            }
        }
    }

    pub(crate) fn handle_replace_key(
        &mut self,
        key: yvim_core::KeyEvent,
        vim: &mut yvim_vim_engine::VimState,
        ui: &mut yvim_ui::UIManager,
    ) {
        use yvim_core::KeyCode;

        match key.code {
            KeyCode::Escape => {
                self.commit_insert_undo();
                vim.set_mode(yvim_vim_engine::Mode::Normal);
            }
            KeyCode::Char(c) => {
                self.edit_current_buffer(ui, |buf, line, col| {
                    let text = buf.line(line);
                    let chars: Vec<char> = text.chars().collect();
                    let idx = buf.line_col_to_char(line, col);
                    if col < chars.len() {
                        let old_ch = chars[col];
                        buf.delete_range(idx, idx + old_ch.len_utf8());
                        buf.insert_str(idx, &c.to_string());
                        (line, col + 1)
                    } else {
                        buf.insert_char(idx, c);
                        (line, col + 1)
                    }
                });
            }
            KeyCode::Backspace => {
                self.edit_current_buffer(ui, |buf, line, col| {
                    if col > 0 {
                        let idx = buf.line_col_to_char(line, col);
                        buf.delete_range(idx - 1, idx);
                        (line, col - 1)
                    } else {
                        (line, col)
                    }
                });
            }
            _ => {}
        }
    }

    pub(crate) fn handle_paste_insert(
        &mut self,
        text: &str,
        _vim: &mut yvim_vim_engine::VimState,
        ui: &mut yvim_ui::UIManager,
    ) {
        self.edit_current_buffer(ui, |buf, line, col| {
            let idx = buf.line_col_to_char(line, col);
            buf.insert_str(idx, text);
            let lines: Vec<&str> = text.split('\n').collect();
            if lines.len() > 1 {
                let last_line_len = lines.last().unwrap().chars().count();
                (line + lines.len() - 1, last_line_len)
            } else {
                (line, col + text.chars().count())
            }
        });
    }
}
