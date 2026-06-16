use crate::editor::*;

impl Editor {
    pub(crate) fn handle_visual_key(
        &mut self,
        key: yvim_core::KeyEvent,
        vim: &mut yvim_vim_engine::VimState,
        ui: &mut yvim_ui::UIManager,
    ) {
        use yvim_core::KeyCode;

        // Handle pending text object from `i`/`a` in visual mode.
        if let Some(inner) = self.text_object_pending.take() {
            let range = self.resolve_text_object_char(key, ui, inner);
            if let Some(range) = range {
                let tab = ui.current_tab_mut();
                let _win = tab.current_window_mut();
                vim.update_visual_cursor(range.end_line, range.end_col);
            }
            return;
        }
        match (key.code, key.modifiers) {
            (KeyCode::Escape, _) => {
                vim.set_mode(yvim_vim_engine::Mode::Normal);
            }
            (KeyCode::Char('d'), m) if m.is_empty() => {
                self.apply_visual_operator(ui, vim, yvim_vim_engine::Operator::Delete);
            }
            (KeyCode::Char('y'), m) if m.is_empty() => {
                self.apply_visual_operator(ui, vim, yvim_vim_engine::Operator::Yank);
            }
            (KeyCode::Char('c'), m) if m.is_empty() => {
                self.apply_visual_operator(ui, vim, yvim_vim_engine::Operator::Change);
                vim.enter_insert();
            }
            (KeyCode::Char('p'), m) if m.is_empty() => {
                self.paste(vim, ui, false);
            }
            (KeyCode::Char('P'), m) if m.is_empty() => {
                self.paste(vim, ui, true);
            }
            (KeyCode::Char('>'), m) if m.is_empty() => {
                self.apply_visual_operator(ui, vim, yvim_vim_engine::Operator::ShiftRight);
            }
            (KeyCode::Char('<'), m) if m.is_empty() => {
                self.apply_visual_operator(ui, vim, yvim_vim_engine::Operator::ShiftLeft);
            }
            (KeyCode::Char('J'), m) if m.is_empty() => {
                self.apply_visual_operator(ui, vim, yvim_vim_engine::Operator::Join);
            }
            (KeyCode::Char('~'), m) if m.is_empty() => {
                self.apply_visual_operator(ui, vim, yvim_vim_engine::Operator::SwapCase);
            }
            (KeyCode::Char('u'), m) if m.is_empty() => {
                self.apply_visual_operator(ui, vim, yvim_vim_engine::Operator::LowerCase);
            }
            (KeyCode::Char('U'), m) if m.is_empty() => {
                self.apply_visual_operator(ui, vim, yvim_vim_engine::Operator::UpperCase);
            }
            (KeyCode::Char('='), m) if m.is_empty() => {
                self.apply_visual_operator(ui, vim, yvim_vim_engine::Operator::Indent);
            }
            // Flip selection anchor/cursor
            (KeyCode::Char('o'), m) if m.is_empty() => {
                if let Some(ref mut sel) = vim.visual_selection {
                    std::mem::swap(&mut sel.anchor_line, &mut sel.cursor_line);
                    std::mem::swap(&mut sel.anchor_col, &mut sel.cursor_col);
                    let tab = ui.current_tab_mut();
                    let win = tab.current_window_mut();
                    win.view.cursor.line = sel.cursor_line;
                    win.view.cursor.col = sel.cursor_col;
                    win.ensure_cursor_visible();
                }
            }
            // Text-object prefix in visual mode
            (KeyCode::Char('i'), m) if m.is_empty() => {
                self.text_object_pending = Some(true);
            }
            (KeyCode::Char('a'), m) if m.is_empty() => {
                self.text_object_pending = Some(false);
            }
            _ => match key.code {
                KeyCode::Char('h') => {
                    self.execute_visual_motion(vim, ui, yvim_vim_motions::motion_h)
                }
                KeyCode::Char('j') => {
                    self.execute_visual_motion(vim, ui, yvim_vim_motions::motion_j)
                }
                KeyCode::Char('k') => {
                    self.execute_visual_motion(vim, ui, yvim_vim_motions::motion_k)
                }
                KeyCode::Char('l') => {
                    self.execute_visual_motion(vim, ui, yvim_vim_motions::motion_l)
                }
                KeyCode::Char('w') => {
                    self.execute_visual_motion(vim, ui, yvim_vim_motions::motion_w)
                }
                KeyCode::Char('b') => {
                    self.execute_visual_motion(vim, ui, yvim_vim_motions::motion_b)
                }
                KeyCode::Char('e') => {
                    self.execute_visual_motion(vim, ui, yvim_vim_motions::motion_e)
                }
                KeyCode::Char('$') => {
                    self.execute_visual_motion(vim, ui, yvim_vim_motions::motion_dollar)
                }
                KeyCode::Char('G') => {
                    self.execute_visual_motion(vim, ui, yvim_vim_motions::motion_G)
                }
                KeyCode::Char('0') => {
                    self.execute_visual_motion(vim, ui, yvim_vim_motions::motion_0)
                }
                KeyCode::Char('{') => self.execute_visual_motion(vim, ui, |ctx| {
                    yvim_vim_motions::motion_paragraph_backward(ctx)
                }),
                KeyCode::Char('}') => self.execute_visual_motion(vim, ui, |ctx| {
                    yvim_vim_motions::motion_paragraph_forward(ctx)
                }),
                KeyCode::Char('(') => self.execute_visual_motion(vim, ui, |ctx| {
                    yvim_vim_motions::motion_sentence_backward(ctx)
                }),
                KeyCode::Char(')') => self.execute_visual_motion(vim, ui, |ctx| {
                    yvim_vim_motions::motion_sentence_forward(ctx)
                }),
                _ => {}
            },
        }
    }
}
