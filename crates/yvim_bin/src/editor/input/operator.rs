use super::*;

impl Editor {
    pub(crate) fn handle_operator_pending_key(
        &mut self,
        key: yvim_core::KeyEvent,
        vim: &mut yvim_vim_engine::VimState,
        ui: &mut yvim_ui::UIManager,
    ) {
        use yvim_core::KeyCode;

        // Cancel on Escape.
        if key.code == KeyCode::Escape {
            self.text_object_pending = None;
            self.find_pending = None;
            self.motion_g_prefix = false;
            vim.operator_pending = None;
            vim.set_mode(yvim_vim_engine::Mode::Normal);
            return;
        }

        // Digits build the motion count, unless we are waiting for a find target
        // or text-object specifier.
        if self.find_pending.is_none()
            && self.text_object_pending.is_none()
            && !self.motion_g_prefix
            && let KeyCode::Char(c) = key.code
            && c.is_ascii_digit()
            // `0` is a motion (`0` = start of line), not a count, unless a
            // count has already started (e.g. `d10w`).
            && !(c == '0' && vim.count.is_none())
        {
            vim.push_count(c.to_digit(10).unwrap());
            return;
        }

        // If we are waiting for a find-motion target after `f`/`F`/`t`/`T`, resolve it now.
        if let Some((operator, count, motion_char)) = self.find_pending.take() {
            let Some(range) = (|| {
                let tab = ui.current_tab();
                let win = tab.current_window();
                let buf = self.buffers.iter().find(|b| b.id == win.buffer_id)?;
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
                if let KeyCode::Char(target) = key.code {
                    let range = match motion_char {
                        'f' => yvim_vim_motions::motion_f(&ctx, target),
                        'F' => yvim_vim_motions::motion_F(&ctx, target),
                        't' => yvim_vim_motions::motion_t(&ctx, target),
                        'T' => yvim_vim_motions::motion_T(&ctx, target),
                        _ => return None,
                    };
                    Some(range)
                } else {
                    None
                }
            })() else {
                vim.set_mode(yvim_vim_engine::Mode::Normal);
                return;
            };
            // Find motions return the destination as the start/end. The operator
            // range must start from the cursor.
            let (start_line, start_col) = {
                let tab = ui.current_tab();
                let win = tab.current_window();
                (win.view.cursor.line, win.view.cursor.col)
            };
            self.apply_operator_range(
                ui,
                vim,
                operator,
                start_line,
                range.end_line,
                start_col,
                range.end_col,
                range.inclusive,
                range.linewise,
                matches!(operator, yvim_vim_engine::Operator::Change),
            );
            return;
        }

        // If we are waiting for the text-object specifier after `i`/`a`, resolve it now.
        if let Some(inner) = self.text_object_pending.take() {
            let operator = match vim.operator_pending.take() {
                Some(op) => op.operator,
                None => {
                    vim.set_mode(yvim_vim_engine::Mode::Normal);
                    return;
                }
            };
            let _count = vim.count.take().unwrap_or(1);
            let range = self.resolve_text_object_char(key, ui, inner);
            let Some(range) = range else {
                vim.set_mode(yvim_vim_engine::Mode::Normal);
                return;
            };
            self.apply_operator_range(
                ui,
                vim,
                operator,
                range.start_line,
                range.end_line,
                range.start_col,
                range.end_col,
                range.inclusive,
                range.linewise,
                matches!(operator, yvim_vim_engine::Operator::Change),
            );
            return;
        }

        let operator = match vim.operator_pending.take() {
            Some(op) => op.operator,
            None => {
                vim.set_mode(yvim_vim_engine::Mode::Normal);
                return;
            }
        };
        let count = vim.count.take().unwrap_or(1);

        // `g` prefix in operator-pending mode: preserve operator and wait for the next key.
        if !self.motion_g_prefix
            && let KeyCode::Char('g') = key.code
        {
            self.motion_g_prefix = true;
            vim.start_operator(operator, Some(count), vim.register);
            return;
        }

        // Doubled operator key (e.g. `dd`, `yy`, `cc`, `>>`, `<<`) acts linewise on current line.
        if let KeyCode::Char(c) = key.code {
            let op_char = match operator {
                yvim_vim_engine::Operator::Delete => 'd',
                yvim_vim_engine::Operator::Yank => 'y',
                yvim_vim_engine::Operator::Change => 'c',
                yvim_vim_engine::Operator::ShiftRight => '>',
                yvim_vim_engine::Operator::ShiftLeft => '<',
                yvim_vim_engine::Operator::Indent => '=',
                _ => '\0',
            };
            if c == op_char {
                let tab = ui.current_tab_mut();
                let win = tab.current_window_mut();
                let line = win.view.cursor.line;
                let end_line = (line + count).saturating_sub(1);
                self.apply_operator_range(
                    ui,
                    vim,
                    operator,
                    line,
                    end_line,
                    0,
                    usize::MAX,
                    true,
                    true,
                    matches!(operator, yvim_vim_engine::Operator::Change),
                );
                return;
            }

            // `i` / `a` start a text-object sequence. Preserve the operator for the next key.
            if c == 'i' || c == 'a' {
                self.text_object_pending = Some(c == 'i');
                vim.start_operator(operator, Some(count), vim.register);
                return;
            }
            // `f` / `F` / `t` / `T` start a find motion sequence. Preserve the operator for the next key.
            if c == 'f' || c == 'F' || c == 't' || c == 'T' {
                self.find_pending = Some((operator, count, c));
                vim.start_operator(operator, Some(count), vim.register);
                return;
            }
        }

        // Resolve a motion from the pending key.
        let range = if self.motion_g_prefix {
            self.motion_g_prefix = false;
            self.resolve_operator_g_motion(key, ui, count)
        } else {
            self.resolve_operator_motion(key, ui, count)
        };
        let Some(mut range) = range else {
            // Unknown motion: cancel operator.
            vim.set_mode(yvim_vim_engine::Mode::Normal);
            return;
        };

        // `cw` and `cW` are special: they act like `ce`/`cE` (change up to the
        // end of the word), not like `dw`/`dW`.
        if operator == yvim_vim_engine::Operator::Change
            && matches!(key.code, KeyCode::Char('w') | KeyCode::Char('W'))
        {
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
            range = match key.code {
                KeyCode::Char('w') => yvim_vim_motions::motion_e(&ctx),
                KeyCode::Char('W') => yvim_vim_motions::motion_E(&ctx),
                _ => unreachable!(),
            };
            range.start_line = current_line;
            range.start_col = current_col;
        }

        self.apply_operator_range(
            ui,
            vim,
            operator,
            range.start_line,
            range.end_line,
            range.start_col,
            range.end_col,
            range.inclusive,
            range.linewise,
            matches!(operator, yvim_vim_engine::Operator::Change),
        );
    }
}
