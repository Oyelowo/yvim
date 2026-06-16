use crate::editor::*;

pub mod motions;

impl Editor {
    pub(crate) fn handle_normal_key(
        &mut self,
        key: yvim_core::KeyEvent,
        vim: &mut yvim_vim_engine::VimState,
        ui: &mut yvim_ui::UIManager,
    ) {
        use yvim_core::{KeyCode, KeyEvent, KeyEventKind, KeyModifiers};

        if self.window_prefix {
            self.window_prefix = false;
            if let KeyCode::Char(c) = key.code {
                match c {
                    'h' | 'j' | 'k' | 'l' => {
                        switch_window(ui.current_tab_mut(), c);
                    }
                    _ => {}
                }
            }
            return;
        }

        // Route input to the leap engine when it is awaiting characters.
        if !self.leap.is_idle() {
            if key.code == KeyCode::Escape {
                self.leap.cancel();
                return;
            }
            if let KeyCode::Char(c) = key.code {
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
                    count: 1,
                    line_count: lines.len(),
                    screen_height: None,
                    top_line: None,
                };
                let result = self.leap.feed(c, &ctx);
                if let yvim_leap::LeapResult::Complete(range) = result {
                    let tab = ui.current_tab_mut();
                    let win = tab.current_window_mut();
                    let buf = self
                        .buffers
                        .iter()
                        .find(|b| b.id == win.buffer_id)
                        .expect("buffer for window");
                    let target_line_len = buf.line(range.end_line).chars().count();
                    let max_col = target_line_len.saturating_sub(1);
                    win.view.cursor.line = range.end_line;
                    win.view.cursor.col = range.end_col.min(max_col);
                    win.ensure_cursor_visible();
                }
            } else {
                self.leap.cancel();
            }
            return;
        }

        // If a prefix key is pending, resolve it before the generic keymap so
        // that the next key is treated as the prefix argument (e.g. `f"`,
        // `"a`, `ma`) rather than as a standalone command.
        if let Some(prefix) = vim.key_buffer.back() {
            match prefix.as_str() {
                "f" | "F" | "t" | "T" | "m" | "'" | "`" | "q" | "@" | "\"" | "g" => {
                    self.handle_normal_pending_or_motion(key, vim, ui);
                    return;
                }
                _ => {}
            }
        }

        match (key.code, key.modifiers) {
            (KeyCode::Char('c'), KeyModifiers::CONTROL) => {
                vim.set_mode(yvim_vim_engine::Mode::Normal);
            }
            (KeyCode::Char('w'), KeyModifiers::CONTROL) => {
                self.window_prefix = true;
            }
            (KeyCode::Char('i'), m) if m.is_empty() => {
                self.begin_insert_undo(ui);
                vim.enter_insert();
            }
            (KeyCode::Char('a'), m) if m.is_empty() => {
                let tab = ui.current_tab_mut();
                let win = tab.current_window_mut();
                let buffer_id = win.buffer_id;
                if let Some(buf) = self.buffers.iter().find(|b| b.id == buffer_id) {
                    let line_len = buf.line(win.view.cursor.line).chars().count();
                    if line_len > 0 {
                        win.view.cursor.col =
                            (win.view.cursor.col + 1).min(line_len.saturating_sub(1));
                    }
                    win.ensure_cursor_visible();
                }
                self.begin_insert_undo(ui);
                vim.enter_insert();
            }
            (KeyCode::Char('I'), m) if m.is_empty() => {
                self.execute_motion(vim, ui, yvim_vim_motions::motion_caret);
                self.begin_insert_undo(ui);
                vim.enter_insert();
            }
            (KeyCode::Char('A'), m) if m.is_empty() => {
                let tab = ui.current_tab_mut();
                let win = tab.current_window_mut();
                let buffer_id = win.buffer_id;
                if let Some(buf) = self.buffers.iter().find(|b| b.id == buffer_id) {
                    win.view.cursor.col = buf.line(win.view.cursor.line).chars().count();
                    win.ensure_cursor_visible();
                }
                self.begin_insert_undo(ui);
                vim.enter_insert();
            }
            (KeyCode::Char('v'), m) if m.is_empty() => {
                let tab = ui.current_tab();
                let win = tab.current_window();
                vim.enter_visual(
                    yvim_vim_engine::VisualMode::Char,
                    win.view.cursor.line,
                    win.view.cursor.col,
                );
            }
            (KeyCode::Char('V'), m) if m.is_empty() => {
                let tab = ui.current_tab();
                let win = tab.current_window();
                vim.enter_visual(
                    yvim_vim_engine::VisualMode::Line,
                    win.view.cursor.line,
                    win.view.cursor.col,
                );
            }
            (KeyCode::Char('v'), KeyModifiers::CONTROL) => {
                let tab = ui.current_tab();
                let win = tab.current_window();
                vim.enter_visual(
                    yvim_vim_engine::VisualMode::Block,
                    win.view.cursor.line,
                    win.view.cursor.col,
                );
            }
            (KeyCode::Char(':'), m) if m.is_empty() => {
                vim.enter_command_line(":");
            }
            (KeyCode::Char('/'), m) if m.is_empty() => {
                vim.enter_command_line("/");
            }
            (KeyCode::Char('?'), m) if m.is_empty() => {
                vim.enter_command_line("?");
            }
            (KeyCode::Char('n'), m) if m.is_empty() => {
                self.repeat_search(ui, true);
            }
            (KeyCode::Char('N'), m) if m.is_empty() => {
                self.repeat_search(ui, false);
            }
            (KeyCode::Char('*'), m) if m.is_empty() => {
                if let Some(word) = self.word_under_cursor(ui) {
                    self.search_state.set_word_search(&word, true);
                    self.repeat_search(ui, true);
                }
            }
            (KeyCode::Char('o'), m) if m.is_empty() => {
                self.open_new_line(vim, ui, false);
            }
            (KeyCode::Char('O'), m) if m.is_empty() => {
                self.open_new_line(vim, ui, true);
            }
            (KeyCode::Char('p'), m) if m.is_empty() => {
                self.paste(vim, ui, false);
            }
            (KeyCode::Char('P'), m) if m.is_empty() => {
                self.paste(vim, ui, true);
            }
            (KeyCode::Char('s'), m) if m.is_empty() => {
                self.leap = yvim_leap::Leap::start(yvim_leap::LeapDirection::Forward);
            }
            (KeyCode::Char('S'), m) if m.is_empty() => {
                vim.start_operator(yvim_vim_engine::Operator::Change, vim.count, vim.register);
                self.handle_operator_pending_key(
                    KeyEvent::new(KeyCode::Char('c'), KeyModifiers::NONE, KeyEventKind::Press),
                    vim,
                    ui,
                );
            }
            (KeyCode::Char('u'), m) if m.is_empty() => {
                self.undo(ui);
            }
            (KeyCode::Char('r'), KeyModifiers::CONTROL) => {
                self.redo(ui);
            }
            (KeyCode::Char('.'), m) if m.is_empty() => {
                self.repeat_last_action(vim, ui);
            }
            (KeyCode::Char('K'), m) if m.is_empty() => {
                self.lsp_hover(ui);
            }
            (KeyCode::Char('r'), m) if m.is_empty() => {
                self.lsp_references(ui);
            }
            (KeyCode::Char('d'), m) if m.is_empty() => {
                vim.start_operator(yvim_vim_engine::Operator::Delete, vim.count, vim.register);
            }
            (KeyCode::Char('c'), m) if m.is_empty() => {
                vim.start_operator(yvim_vim_engine::Operator::Change, vim.count, vim.register);
            }
            (KeyCode::Char('y'), m) if m.is_empty() => {
                vim.start_operator(yvim_vim_engine::Operator::Yank, vim.count, vim.register);
            }
            // Operator aliases that combine an operator with a default motion.
            (KeyCode::Char('D'), m) if m.is_empty() => {
                vim.start_operator(yvim_vim_engine::Operator::Delete, vim.count, vim.register);
                self.handle_operator_pending_key(
                    KeyEvent::new(KeyCode::Char('$'), KeyModifiers::NONE, KeyEventKind::Press),
                    vim,
                    ui,
                );
            }
            (KeyCode::Char('C'), m) if m.is_empty() => {
                vim.start_operator(yvim_vim_engine::Operator::Change, vim.count, vim.register);
                self.handle_operator_pending_key(
                    KeyEvent::new(KeyCode::Char('$'), KeyModifiers::NONE, KeyEventKind::Press),
                    vim,
                    ui,
                );
            }
            (KeyCode::Char('Y'), m) if m.is_empty() => {
                vim.start_operator(yvim_vim_engine::Operator::Yank, vim.count, vim.register);
                self.handle_operator_pending_key(
                    KeyEvent::new(KeyCode::Char('y'), KeyModifiers::NONE, KeyEventKind::Press),
                    vim,
                    ui,
                );
            }
            (KeyCode::Char('>'), m) if m.is_empty() => {
                vim.start_operator(
                    yvim_vim_engine::Operator::ShiftRight,
                    vim.count,
                    vim.register,
                );
            }
            (KeyCode::Char('<'), m) if m.is_empty() => {
                vim.start_operator(
                    yvim_vim_engine::Operator::ShiftLeft,
                    vim.count,
                    vim.register,
                );
            }
            // Register prefix
            (KeyCode::Char('"'), m) if m.is_empty() => {
                vim.push_key("\"".to_string());
            }
            // Set mark
            (KeyCode::Char('m'), m) if m.is_empty() => {
                vim.push_key("m".to_string());
            }
            // Jump to mark exact
            (KeyCode::Char('`'), m) if m.is_empty() => {
                vim.push_key("`".to_string());
            }
            // Jump to mark line
            (KeyCode::Char('\''), m) if m.is_empty() => {
                vim.push_key("'".to_string());
            }
            // Macro recording
            (KeyCode::Char('q'), m) if m.is_empty() => {
                if self.macro_manager.is_recording() {
                    self.macro_manager.stop_recording();
                } else {
                    vim.push_key("q".to_string());
                }
            }
            // Macro playback
            (KeyCode::Char('@'), m) if m.is_empty() => {
                vim.push_key("@".to_string());
            }
            // Find forward
            (KeyCode::Char('f'), m) if m.is_empty() => {
                vim.push_key("f".to_string());
            }
            // Find backward
            (KeyCode::Char('F'), m) if m.is_empty() => {
                vim.push_key("F".to_string());
            }
            // Till forward
            (KeyCode::Char('t'), m) if m.is_empty() => {
                vim.push_key("t".to_string());
            }
            // Till backward
            (KeyCode::Char('T'), m) if m.is_empty() => {
                vim.push_key("T".to_string());
            }
            // Repeat last find forward
            (KeyCode::Char(';'), m) if m.is_empty() => {
                if let Some((target, backward, till)) = self.last_find {
                    let count = vim.take_count();
                    match (backward, till) {
                        (false, false) => self.execute_motion_with_count(vim, ui, count, |ctx| {
                            yvim_vim_motions::motion_f(ctx, target)
                        }),
                        (true, false) => self.execute_motion_with_count(vim, ui, count, |ctx| {
                            yvim_vim_motions::motion_F(ctx, target)
                        }),
                        (false, true) => self.execute_motion_with_count(vim, ui, count, |ctx| {
                            yvim_vim_motions::motion_t(ctx, target)
                        }),
                        (true, true) => self.execute_motion_with_count(vim, ui, count, |ctx| {
                            yvim_vim_motions::motion_T(ctx, target)
                        }),
                    };
                }
            }
            // Repeat last find backward
            (KeyCode::Char(','), m) if m.is_empty() => {
                if let Some((target, backward, till)) = self.last_find {
                    let count = vim.take_count();
                    match (backward, till) {
                        (false, false) => self.execute_motion_with_count(vim, ui, count, |ctx| {
                            yvim_vim_motions::motion_F(ctx, target)
                        }),
                        (true, false) => self.execute_motion_with_count(vim, ui, count, |ctx| {
                            yvim_vim_motions::motion_f(ctx, target)
                        }),
                        (false, true) => self.execute_motion_with_count(vim, ui, count, |ctx| {
                            yvim_vim_motions::motion_T(ctx, target)
                        }),
                        (true, true) => self.execute_motion_with_count(vim, ui, count, |ctx| {
                            yvim_vim_motions::motion_t(ctx, target)
                        }),
                    };
                }
            }
            // Search backward for word under cursor
            (KeyCode::Char('#'), m) if m.is_empty() => {
                if let Some(word) = self.word_under_cursor(ui) {
                    self.search_state.set_word_search(&word, false);
                    self.repeat_search(ui, false);
                }
            }
            // Join lines
            (KeyCode::Char('J'), m) if m.is_empty() => {
                self.join_lines(vim, ui, true);
            }
            // Toggle case under cursor
            (KeyCode::Char('~'), m) if m.is_empty() => {
                self.toggle_case(vim, ui);
            }
            // Jump list backward (C-o)
            (KeyCode::Char('o'), KeyModifiers::CONTROL) => {
                self.jump_back(ui);
            }
            // Jump list forward (C-i)
            (KeyCode::Char('i'), KeyModifiers::CONTROL) => {
                self.jump_forward(ui);
            }
            // Paragraph backward
            (KeyCode::Char('{'), m) if m.is_empty() => {
                self.execute_motion(vim, ui, |ctx| {
                    yvim_vim_motions::motion_paragraph_backward(ctx)
                });
            }
            // Paragraph forward
            (KeyCode::Char('}'), m) if m.is_empty() => {
                self.execute_motion(vim, ui, |ctx| {
                    yvim_vim_motions::motion_paragraph_forward(ctx)
                });
            }
            // Sentence backward
            (KeyCode::Char('('), m) if m.is_empty() => {
                self.execute_motion(vim, ui, |ctx| {
                    yvim_vim_motions::motion_sentence_backward(ctx)
                });
            }
            // Sentence forward
            (KeyCode::Char(')'), m) if m.is_empty() => {
                self.execute_motion(vim, ui, |ctx| {
                    yvim_vim_motions::motion_sentence_forward(ctx)
                });
            }
            // Replace mode
            (KeyCode::Char('R'), m) if m.is_empty() => {
                vim.set_mode(yvim_vim_engine::Mode::Replace);
            }
            // Indent operator
            (KeyCode::Char('='), m) if m.is_empty() => {
                vim.start_operator(yvim_vim_engine::Operator::Indent, vim.count, vim.register);
            }
            // Goto column
            (KeyCode::Char('|'), m) if m.is_empty() => {
                let count = vim.take_count();
                self.execute_motion_with_count(vim, ui, count, |ctx| {
                    yvim_vim_motions::motion_goto_column(ctx)
                });
            }
            (KeyCode::Escape, _) => {
                vim.set_mode(yvim_vim_engine::Mode::Normal);
            }
            _ => self.handle_normal_pending_or_motion(key, vim, ui),
        }
    }

    pub(crate) fn handle_paste_normal(
        &mut self,
        text: &str,
        vim: &mut yvim_vim_engine::VimState,
        ui: &mut yvim_ui::UIManager,
    ) {
        // In normal mode, paste after cursor like `p`
        self.registers.set_unnamed(
            yvim_vim_registers::RegisterContent::from_str(
                text,
                yvim_vim_registers::RegisterType::Charwise,
            ),
            false,
            true,
        );
        self.paste(vim, ui, false);
    }
}
