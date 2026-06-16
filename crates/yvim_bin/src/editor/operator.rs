use super::*;

impl Editor {
    pub(crate) fn apply_visual_operator(
        &mut self,
        ui: &mut yvim_ui::UIManager,
        vim: &mut yvim_vim_engine::VimState,
        op: yvim_vim_engine::Operator,
    ) {
        let selection = match vim.visual_selection.take() {
            Some(s) => s,
            None => return,
        };
        let (sl, el, sc, ec) = selection.normalized();
        let linewise = matches!(selection.mode, yvim_vim_engine::VisualMode::Line);
        self.apply_operator_range(
            ui,
            vim,
            op,
            sl,
            el,
            sc,
            ec,
            true,
            linewise,
            matches!(op, yvim_vim_engine::Operator::Change),
        );
    }

    #[allow(clippy::too_many_arguments)] // internal dispatcher; parameter count mirrors Vim operator semantics
    pub(crate) fn apply_operator_range(
        &mut self,
        ui: &mut yvim_ui::UIManager,
        vim: &mut yvim_vim_engine::VimState,
        op: yvim_vim_engine::Operator,
        start_line: usize,
        end_line: usize,
        start_col: usize,
        end_col: usize,
        inclusive: bool,
        linewise: bool,
        enter_insert: bool,
    ) {
        let buffer_id = {
            let tab = ui.current_tab();
            let win = tab.current_window();
            win.buffer_id
        };

        // Normalize reversed ranges. Motions can move backward (e.g. `b`, `0`, `^`,
        // `F`, `gg`), but operators always delete from the earlier bound to the
        // later one.
        let (mut start_line, mut start_col, mut end_line, mut end_col) =
            (start_line, start_col, end_line, end_col);
        if linewise && start_line > end_line {
            std::mem::swap(&mut start_line, &mut end_line);
        } else if !linewise {
            if start_line > end_line {
                std::mem::swap(&mut start_line, &mut end_line);
                std::mem::swap(&mut start_col, &mut end_col);
            } else if start_line == end_line && start_col > end_col {
                std::mem::swap(&mut start_col, &mut end_col);
            }
        }

        let before = self.begin_undo_group(buffer_id);

        let tab = ui.current_tab_mut();
        let win = tab.current_window_mut();
        let buf = match self.buffers.iter_mut().find(|b| b.id == buffer_id) {
            Some(b) => b,
            None => return,
        };

        let lines: Vec<String> = (0..buf.line_count()).map(|i| buf.line(i)).collect();

        let ctx = yvim_vim_operators::OperatorContext {
            lines: &lines,
            start_line,
            start_col,
            end_line,
            end_col,
            inclusive,
            linewise,
        };

        let result = match op {
            yvim_vim_engine::Operator::Delete => yvim_vim_operators::op_delete(&ctx),
            yvim_vim_engine::Operator::Yank => yvim_vim_operators::op_yank(&ctx),
            yvim_vim_engine::Operator::Change => yvim_vim_operators::op_change(&ctx),
            yvim_vim_engine::Operator::ShiftRight => yvim_vim_operators::op_shift_right(&ctx, 4),
            yvim_vim_engine::Operator::ShiftLeft => yvim_vim_operators::op_shift_left(&ctx, 4),
            yvim_vim_engine::Operator::Indent => yvim_vim_operators::op_indent(&ctx, 4, false),
            yvim_vim_engine::Operator::UpperCase => yvim_vim_operators::op_upper_case(&ctx),
            yvim_vim_engine::Operator::LowerCase => yvim_vim_operators::op_lower_case(&ctx),
            yvim_vim_engine::Operator::SwapCase => yvim_vim_operators::op_swap_case(&ctx),
            yvim_vim_engine::Operator::Format => yvim_vim_operators::op_format(&ctx, 80),
            yvim_vim_engine::Operator::Join => yvim_vim_operators::op_join(&ctx, true),
            yvim_vim_engine::Operator::JoinNoSpace => yvim_vim_operators::op_join(&ctx, false),
            _ => return,
        };

        if let Some(yanked) = result.yanked_text {
            let reg_type = if linewise {
                yvim_vim_registers::RegisterType::Linewise
            } else {
                yvim_vim_registers::RegisterType::Charwise
            };
            let content = yvim_vim_registers::RegisterContent::from_str(&yanked, reg_type);
            if let Some(reg) = vim.register {
                self.registers.set(reg, content.clone());
            }
            self.registers.set_unnamed(
                content.clone(),
                true,
                matches!(op, yvim_vim_engine::Operator::Yank),
            );
            let _ = self.clipboard.set_text(&content.to_text());
        }

        if !matches!(op, yvim_vim_engine::Operator::Yank) {
            buf.rope = yvim_rope::Rope::from_str(&result.new_text);
            buf.dirty = true;
            win.view.cursor.line = result.cursor_line;
            win.view.cursor.col = result.cursor_col;
            // For `change`, the cursor is placed where insert mode begins; the
            // line will be extended by typing, so do not clamp here.
            if !enter_insert {
                let target_line_len = buf.line(win.view.cursor.line).chars().count();
                let max_col = target_line_len.saturating_sub(1);
                win.view.cursor.col = win.view.cursor.col.min(max_col);
            }
            win.ensure_cursor_visible();
        }

        if enter_insert {
            vim.set_mode(yvim_vim_engine::Mode::Insert);
            self.begin_insert_undo(ui);
        } else {
            vim.set_mode(yvim_vim_engine::Mode::Normal);
        }

        if !matches!(op, yvim_vim_engine::Operator::Yank) {
            self.last_action = Some(LastAction::Operator {
                op,
                range: yvim_vim_motions::MotionRange {
                    start_line,
                    start_col,
                    end_line,
                    end_col,
                    inclusive,
                    linewise,
                },
            });
        }

        self.commit_undo_group(buffer_id, &before);
        self.refresh_syntax(buffer_id);
        self.lsp_did_change(buffer_id);
        vim.register = None;
    }

    pub(crate) fn edit_current_buffer<F>(&mut self, ui: &mut yvim_ui::UIManager, mut f: F)
    where
        F: FnMut(&mut yvim_buffer::Buffer, usize, usize) -> (usize, usize),
    {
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
        let (new_line, new_col) = f(buf, line, col);
        win.view.cursor.line = new_line;
        win.view.cursor.col = new_col;
        win.ensure_cursor_visible();
    }
}

#[cfg(test)]
mod tests {
    use crate::editor::harness::TestHarness;

    #[test]
    fn apply_operator_range_missing_buffer_does_not_panic() {
        let mut h = TestHarness::new("hello");
        let ui = &mut h.ui;
        let win = ui.current_tab_mut().current_window_mut();
        win.buffer_id = 999;
        h.editor.apply_operator_range(
            ui,
            &mut h.vim,
            yvim_vim_engine::Operator::Delete,
            0,
            0,
            0,
            4,
            true,
            false,
            false,
        );
        assert_eq!(h.mode(), yvim_vim_engine::Mode::Normal);
    }

    #[test]
    fn edit_current_buffer_updates_cursor() {
        let mut h = TestHarness::new("hello");
        h.editor.edit_current_buffer(&mut h.ui, |buf, line, col| {
            buf.insert_str(buf.line_col_to_char(line, col), "XYZ");
            (line, col + 3)
        });
        assert_eq!(h.text(), "XYZhello");
        assert_eq!(h.cursor(), (0, 3));
    }

    #[test]
    fn apply_visual_operator_yank_does_not_change_text() {
        let mut h = TestHarness::new("hello world");
        h.feed("ve");
        h.editor
            .apply_visual_operator(&mut h.ui, &mut h.vim, yvim_vim_engine::Operator::Yank);
        assert_eq!(h.text(), "hello world");
        assert_eq!(h.register_text('"'), "hello");
    }
}
