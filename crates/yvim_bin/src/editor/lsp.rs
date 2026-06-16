use super::*;

pub mod diagnostics;
pub mod edits;
pub mod lifecycle;
pub mod requests;
pub mod sync;

impl Editor {
    pub(crate) fn process_lsp_notifications(&mut self) {
        diagnostics::process_lsp_notifications(self);
    }

    pub(crate) fn ensure_lsp_client(
        &mut self,
        language_id: &str,
    ) -> Option<&mut yvim_lsp::LspClient> {
        lifecycle::ensure_lsp_client(self, language_id)
    }

    pub(crate) fn lsp_did_change(&mut self, buffer_id: u64) {
        sync::lsp_did_change(self, buffer_id);
    }

    pub(crate) fn lsp_did_open(&mut self, buffer_id: u64) {
        sync::lsp_did_open(self, buffer_id);
    }

    pub(crate) fn lsp_did_close_buffer(&mut self, buffer_id: u64) {
        sync::lsp_did_close_buffer(self, buffer_id);
    }

    pub(crate) fn lsp_did_save_buffer(&mut self, buffer_id: u64) {
        sync::lsp_did_save_buffer(self, buffer_id);
    }

    pub(crate) fn lsp_hover(&mut self, ui: &yvim_ui::UIManager) {
        requests::lsp_hover(self, ui);
    }

    pub(crate) fn lsp_goto_definition(&mut self, ui: &mut yvim_ui::UIManager) {
        requests::lsp_goto_definition(self, ui);
    }

    pub(crate) fn lsp_format(&mut self, ui: &mut yvim_ui::UIManager) {
        requests::lsp_format(self, ui);
    }

    pub(crate) fn lsp_rename(&mut self, ui: &mut yvim_ui::UIManager, new_name: &str) {
        requests::lsp_rename(self, ui, new_name);
    }

    pub(crate) fn lsp_references(&mut self, ui: &yvim_ui::UIManager) {
        requests::lsp_references(self, ui);
    }

    pub(crate) fn lsp_document_symbol(&mut self, ui: &yvim_ui::UIManager) {
        requests::lsp_document_symbol(self, ui);
    }

    pub(crate) fn lsp_completion(&mut self, ui: &yvim_ui::UIManager) {
        requests::lsp_completion(self, ui);
    }

    pub(crate) fn lsp_code_actions(&mut self, ui: &yvim_ui::UIManager) {
        requests::lsp_code_actions(self, ui);
    }

    pub(crate) fn lsp_signature_help(&mut self, ui: &yvim_ui::UIManager) {
        requests::lsp_signature_help(self, ui);
    }

    pub(crate) fn lsp_shutdown_all(&mut self) {
        lifecycle::lsp_shutdown_all(self);
    }

    pub(crate) fn apply_lsp_edits(
        &mut self,
        ui: &mut yvim_ui::UIManager,
        edits_value: serde_json::Value,
    ) {
        edits::apply_lsp_edits(self, ui, edits_value);
    }
}
