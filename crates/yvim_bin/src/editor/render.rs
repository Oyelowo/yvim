use super::*;

impl Editor {
    pub fn draw(
        &mut self,
        grid: &mut yvim_renderer::Grid,
        ui: &yvim_ui::UIManager,
        vim: &yvim_vim_engine::VimState,
    ) {
        self.process_lsp_notifications();

        // The command line consumes transient messages once per frame.
        let message = self.message.take();
        let message_ref = message.as_deref();

        let ctx = yvim_ui_render::RenderContext {
            ui,
            vim,
            buffers: &self.buffers,
            diagnostics: &self.diagnostics,
            syntax_spans: &self.syntax_spans,
            theme: &self.theme,
            oil_trees: &self.oil_trees,
            search_state: &self.search_state,
            message: message_ref,
            popup: self.popup.as_ref(),
            picker: self.picker.as_ref(),
            menu: self.menu.as_ref(),
            which_key: Some(&self.which_key),
            dashboard: self.dashboard.as_ref(),
            notifications: Some(&self.notifications),
            show_bufferline: true,
            global_statusline: false,
            show_sign_column: true,
            terminals: &self.terminal_manager,
        };

        yvim_ui_render::Compositor::new().render(&ctx, grid);
    }
}
