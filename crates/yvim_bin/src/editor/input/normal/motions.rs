use crate::editor::*;

impl Editor {
    pub(crate) fn handle_normal_pending_or_motion(
        &mut self,
        key: yvim_core::KeyEvent,
        vim: &mut yvim_vim_engine::VimState,
        ui: &mut yvim_ui::UIManager,
    ) {
        use yvim_core::KeyCode;

        // Digits form a count
        if let KeyCode::Char(c) = key.code
            && c.is_ascii_digit()
        {
            if c == '0' && vim.count.is_none() {
                self.execute_motion(vim, ui, yvim_vim_motions::motion_0);
            } else {
                vim.push_count(c.to_digit(10).unwrap());
            }
            return;
        }

        // Handle pending prefixes
        if let KeyCode::Char(c) = key.code {
            // Register prefix "
            if vim.key_buffer.back() == Some(&"\"".to_string()) {
                vim.clear_keys();
                vim.register = Some(c);
                return;
            }
            // Set mark
            if vim.key_buffer.back() == Some(&"m".to_string()) {
                vim.clear_keys();
                self.set_mark(ui, c);
                return;
            }
            // Jump to mark exact
            if vim.key_buffer.back() == Some(&"`".to_string()) {
                vim.clear_keys();
                self.jump_to_mark(ui, c, true);
                return;
            }
            // Jump to mark line
            if vim.key_buffer.back() == Some(&"'".to_string()) {
                vim.clear_keys();
                self.jump_to_mark(ui, c, false);
                return;
            }
            // Macro recording start
            if vim.key_buffer.back() == Some(&"q".to_string()) {
                vim.clear_keys();
                let _ = self.macro_manager.start_recording(c);
                return;
            }
            // Macro playback
            if vim.key_buffer.back() == Some(&"@".to_string()) {
                vim.clear_keys();
                if c == '@' {
                    let _ = self.macro_manager.playback_last();
                } else {
                    let _ = self.macro_manager.playback(c);
                }
                return;
            }
            // Find forward
            if vim.key_buffer.back() == Some(&"f".to_string()) {
                vim.clear_keys();
                self.last_find = Some((c, false, false));
                self.execute_motion(vim, ui, |ctx| yvim_vim_motions::motion_f(ctx, c));
                return;
            }
            // Find backward
            if vim.key_buffer.back() == Some(&"F".to_string()) {
                vim.clear_keys();
                self.last_find = Some((c, true, false));
                self.execute_motion(vim, ui, |ctx| yvim_vim_motions::motion_F(ctx, c));
                return;
            }
            // Till forward
            if vim.key_buffer.back() == Some(&"t".to_string()) {
                vim.clear_keys();
                self.last_find = Some((c, false, true));
                self.execute_motion(vim, ui, |ctx| yvim_vim_motions::motion_t(ctx, c));
                return;
            }
            // Till backward
            if vim.key_buffer.back() == Some(&"T".to_string()) {
                vim.clear_keys();
                self.last_find = Some((c, true, true));
                self.execute_motion(vim, ui, |ctx| yvim_vim_motions::motion_T(ctx, c));
                return;
            }
            // g prefix
            if vim.key_buffer.back() == Some(&"g".to_string()) {
                vim.clear_keys();
                match c {
                    'g' => self.execute_motion(vim, ui, yvim_vim_motions::motion_gg),
                    'd' => self.lsp_goto_definition(ui),
                    'J' => self.join_lines(vim, ui, false),
                    '~' => {
                        vim.start_operator(
                            yvim_vim_engine::Operator::SwapCase,
                            vim.count,
                            vim.register,
                        );
                    }
                    'u' => {
                        vim.start_operator(
                            yvim_vim_engine::Operator::LowerCase,
                            vim.count,
                            vim.register,
                        );
                    }
                    'U' => {
                        vim.start_operator(
                            yvim_vim_engine::Operator::UpperCase,
                            vim.count,
                            vim.register,
                        );
                    }
                    'q' => {
                        vim.start_operator(
                            yvim_vim_engine::Operator::Format,
                            vim.count,
                            vim.register,
                        );
                    }
                    'e' => {
                        self.execute_motion(vim, ui, yvim_vim_motions::motion_ge);
                    }
                    'E' => {
                        self.execute_motion(vim, ui, yvim_vim_motions::motion_gE);
                    }
                    'j' => {
                        self.execute_motion(vim, ui, yvim_vim_motions::motion_gj);
                    }
                    'k' => {
                        self.execute_motion(vim, ui, yvim_vim_motions::motion_gk);
                    }
                    '-' => {
                        self.undo_time_travel_backward(ui);
                    }
                    '+' => {
                        self.undo_time_travel_forward(ui);
                    }
                    'S' => {
                        self.lsp_document_symbol(ui);
                    }
                    'A' => {
                        self.lsp_code_actions(ui);
                    }
                    '?' => {
                        self.lsp_signature_help(ui);
                    }
                    '*' => {
                        if let Some(word) = self.word_under_cursor(ui) {
                            self.search_state.set_word_search_no_boundary(&word);
                            self.repeat_search(ui, true);
                        }
                    }
                    '#' => {
                        if let Some(word) = self.word_under_cursor(ui) {
                            self.search_state.set_word_search_no_boundary(&word);
                            self.repeat_search(ui, false);
                        }
                    }
                    _ => {}
                }
                return;
            } else if c == 'g' {
                vim.push_key("g".to_string());
                return;
            }
        }

        // Cancel any other pending prefix
        if !vim.key_buffer.is_empty() {
            vim.clear_keys();
        }

        match key.code {
            KeyCode::Char('h') => self.execute_motion(vim, ui, yvim_vim_motions::motion_h),
            KeyCode::Char('j') => self.execute_motion(vim, ui, yvim_vim_motions::motion_j),
            KeyCode::Char('k') => self.execute_motion(vim, ui, yvim_vim_motions::motion_k),
            KeyCode::Char('l') => self.execute_motion(vim, ui, yvim_vim_motions::motion_l),
            KeyCode::Char('w') => self.execute_motion(vim, ui, yvim_vim_motions::motion_w),
            KeyCode::Char('b') => self.execute_motion(vim, ui, yvim_vim_motions::motion_b),
            KeyCode::Char('e') => self.execute_motion(vim, ui, yvim_vim_motions::motion_e),
            KeyCode::Char('^') => self.execute_motion(vim, ui, yvim_vim_motions::motion_caret),
            KeyCode::Char('$') => self.execute_motion(vim, ui, yvim_vim_motions::motion_dollar),
            KeyCode::Char('G') => self.execute_motion(vim, ui, yvim_vim_motions::motion_G),
            KeyCode::Char('H') => {
                let count = vim.take_count();
                self.execute_screen_motion(vim, ui, count, yvim_vim_motions::motion_H);
            }
            KeyCode::Char('M') => {
                let count = vim.take_count();
                self.execute_screen_motion(vim, ui, count, yvim_vim_motions::motion_M);
            }
            KeyCode::Char('L') => {
                let count = vim.take_count();
                self.execute_screen_motion(vim, ui, count, yvim_vim_motions::motion_L);
            }
            _ => {}
        }
    }
}
