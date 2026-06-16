use crate::editor::*;

impl Editor {
    pub(crate) fn handle_command_key(
        &mut self,
        key: yvim_core::KeyEvent,
        vim: &mut yvim_vim_engine::VimState,
        ui: &mut yvim_ui::UIManager,
    ) {
        use yvim_core::KeyCode;

        match key.code {
            KeyCode::Escape => {
                vim.exit_command_line();
            }
            KeyCode::Enter => {
                let buf = vim.command_line_buffer.clone();
                vim.exit_command_line();
                if let Some(pattern) = buf.strip_prefix('/') {
                    self.execute_search(ui, pattern, yvim_vim_search::SearchDirection::Forward);
                } else if let Some(pattern) = buf.strip_prefix('?') {
                    self.execute_search(ui, pattern, yvim_vim_search::SearchDirection::Backward);
                } else {
                    let cmd = buf.trim_start_matches(':').to_string();
                    self.execute_command(cmd, ui, vim);
                }
            }
            KeyCode::Backspace if vim.command_line_cursor > 0 => {
                vim.command_line_buffer.remove(vim.command_line_cursor - 1);
                vim.command_line_cursor -= 1;
            }
            KeyCode::Char(c) => {
                vim.command_line_buffer.insert(vim.command_line_cursor, c);
                vim.command_line_cursor += 1;
            }
            _ => {}
        }
    }
}
