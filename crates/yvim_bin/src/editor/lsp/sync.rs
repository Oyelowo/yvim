use super::*;

pub(crate) fn lsp_did_change(editor: &mut Editor, buffer_id: u64) {
    let (path, language_id, text) = {
        let buf = match editor.buffers.iter().find(|b| b.id == buffer_id) {
            Some(b) => b,
            None => return,
        };
        let path = match &buf.path {
            Some(p) => p.clone(),
            None => return,
        };
        let lang = language_id_for_name(&buf.name);
        (path, lang, buf.to_string())
    };

    let handle = editor.tokio_runtime.handle().clone();
    if let Some(client) = editor.lsp_clients.get_mut(&language_id) {
        let version = editor
            .lsp_document_versions
            .get(&buffer_id)
            .copied()
            .unwrap_or(1)
            .saturating_add(1);
        let text_clone = text.clone();
        let _ = handle.block_on(async {
            let changes = vec![yvim_lsp::TextDocumentContentChangeEvent {
                range: None,
                text: text_clone,
            }];
            client.did_change(&path, version, changes).await.ok()
        });
        editor.lsp_document_versions.insert(buffer_id, version);
    }
}

pub(crate) fn lsp_did_open(editor: &mut Editor, buffer_id: u64) {
    let (path, language_id, text) = {
        let buf = match editor.buffers.iter().find(|b| b.id == buffer_id) {
            Some(b) => b,
            None => return,
        };
        let path = match &buf.path {
            Some(p) => p.clone(),
            None => return,
        };
        let lang = language_id_for_name(&buf.name);
        (path, lang, buf.to_string())
    };

    let version = 1;
    editor.lsp_document_versions.insert(buffer_id, version);

    let handle = editor.tokio_runtime.handle().clone();
    if let Some(client) = editor.ensure_lsp_client(&language_id) {
        let _ = handle.block_on(client.did_open(&path, &language_id, version, &text));
    }
}

pub(crate) fn lsp_did_close_buffer(editor: &mut Editor, buffer_id: u64) {
    let (path, language_id) = {
        let buf = match editor.buffers.iter().find(|b| b.id == buffer_id) {
            Some(b) => b,
            None => return,
        };
        let path = match &buf.path {
            Some(p) => p.clone(),
            None => return,
        };
        (path, language_id_for_name(&buf.name))
    };

    let handle = editor.tokio_runtime.handle().clone();
    if let Some(client) = editor.lsp_clients.get_mut(&language_id) {
        let _ = handle.block_on(client.did_close(&path));
    }
    editor.lsp_document_versions.remove(&buffer_id);
}

pub(crate) fn lsp_did_save_buffer(editor: &mut Editor, buffer_id: u64) {
    let (path, language_id, text) = {
        let buf = match editor.buffers.iter().find(|b| b.id == buffer_id) {
            Some(b) => b,
            None => return,
        };
        let path = match &buf.path {
            Some(p) => p.clone(),
            None => return,
        };
        (path, language_id_for_name(&buf.name), buf.to_string())
    };

    let handle = editor.tokio_runtime.handle().clone();
    if let Some(client) = editor.lsp_clients.get_mut(&language_id) {
        let _ = handle.block_on(client.did_save(&path, Some(text)));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn lsp_did_change_missing_buffer_is_noop() {
        let mut editor = Editor::new();
        lsp_did_change(&mut editor, 999);
    }

    #[test]
    fn lsp_did_change_buffer_without_path_is_noop() {
        let mut editor = Editor::new();
        let mut buf = yvim_buffer::Buffer::new(1);
        buf.set_text("fn main() {}");
        editor.buffers.push(buf);
        lsp_did_change(&mut editor, 1);
        assert!(!editor.lsp_document_versions.contains_key(&1));
    }

    #[test]
    fn lsp_did_open_missing_buffer_is_noop() {
        let mut editor = Editor::new();
        lsp_did_open(&mut editor, 999);
    }

    #[test]
    fn lsp_did_close_missing_buffer_is_noop() {
        let mut editor = Editor::new();
        lsp_did_close_buffer(&mut editor, 999);
    }

    #[test]
    fn lsp_did_save_missing_buffer_is_noop() {
        let mut editor = Editor::new();
        lsp_did_save_buffer(&mut editor, 999);
    }
}
