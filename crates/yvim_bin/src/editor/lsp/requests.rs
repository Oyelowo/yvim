use super::*;

fn current_buffer_position(
    editor: &Editor,
    ui: &yvim_ui::UIManager,
) -> Option<(std::path::PathBuf, String, u32, u32)> {
    let tab = ui.current_tab();
    let win = tab.current_window();
    let buf = editor.buffers.iter().find(|b| b.id == win.buffer_id)?;
    let path = buf.path.as_ref()?.clone();
    Some((
        path,
        language_id_for_name(&buf.name),
        win.view.cursor.line as u32,
        win.view.cursor.col as u32,
    ))
}

pub(crate) fn lsp_hover(editor: &mut Editor, ui: &yvim_ui::UIManager) {
    let (path, language_id, line, character) = match current_buffer_position(editor, ui) {
        Some(p) => p,
        None => return,
    };
    let handle = editor.tokio_runtime.handle().clone();
    if let Some(client) = editor.ensure_lsp_client(&language_id) {
        let result = handle.block_on(async {
            tokio::time::timeout(
                std::time::Duration::from_secs(2),
                client.hover(&path, line, character),
            )
            .await
            .ok()
            .unwrap_or(Ok(None))
        });
        editor.message = result.ok().flatten().and_then(|v| {
            v.get("contents")
                .and_then(|c| {
                    c.as_str()
                        .or_else(|| c.get("value").and_then(|v| v.as_str()))
                })
                .map(|s| s.to_string())
        });
    }
}

pub(crate) fn lsp_goto_definition(editor: &mut Editor, ui: &mut yvim_ui::UIManager) {
    editor.push_jumplist(ui);
    let (path, language_id, line, character) = match current_buffer_position(editor, ui) {
        Some(p) => p,
        None => return,
    };
    let handle = editor.tokio_runtime.handle().clone();
    if let Some(client) = editor.ensure_lsp_client(&language_id) {
        let result = handle.block_on(async {
            tokio::time::timeout(
                std::time::Duration::from_secs(2),
                client.goto_definition(&path, line, character),
            )
            .await
            .ok()
            .unwrap_or(Ok(None))
        });
        if let Ok(Some(value)) = result
            && let Some(loc) = value.get(0).or_else(|| value.as_object().map(|_| &value))
            && let (Some(uri), Some(range)) =
                (loc.get("uri").and_then(|u| u.as_str()), loc.get("range"))
        {
            let target_path = uri.strip_prefix("file://").unwrap_or(uri);
            let target_path = std::path::PathBuf::from(target_path);
            let start = range.get("start");
            let target_line = start
                .and_then(|s| s.get("line"))
                .and_then(|l| l.as_u64())
                .unwrap_or(0) as usize;
            let target_col = start
                .and_then(|s| s.get("character"))
                .and_then(|c| c.as_u64())
                .unwrap_or(0) as usize;

            let tab = ui.current_tab_mut();
            let win = tab.current_window_mut();
            if let Some(buf) = editor
                .buffers
                .iter()
                .find(|b| b.path.as_ref() == Some(&target_path))
            {
                win.buffer_id = buf.id;
            } else if target_path.exists()
                && let Ok(new_buf) =
                    yvim_buffer::Buffer::from_file(editor.next_buffer_id, &target_path)
            {
                editor.next_buffer_id += 1;
                let new_id = new_buf.id;
                editor.buffers.push(new_buf);
                win.buffer_id = new_id;
                editor.refresh_syntax(new_id);
            }
            let win = ui.current_tab_mut().current_window_mut();
            win.view.cursor.line = target_line;
            win.view.cursor.col = target_col;
            win.ensure_cursor_visible();
        }
    }
}

pub(crate) fn lsp_format(editor: &mut Editor, ui: &mut yvim_ui::UIManager) {
    let (path, language_id) = {
        let tab = ui.current_tab();
        let win = tab.current_window();
        let buf = match editor.buffers.iter().find(|b| b.id == win.buffer_id) {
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
    if let Some(client) = editor.ensure_lsp_client(&language_id) {
        let result = handle.block_on(async {
            tokio::time::timeout(std::time::Duration::from_secs(5), client.formatting(&path))
                .await
                .ok()
                .unwrap_or(Ok(None))
        });
        if let Ok(Some(edits)) = result {
            editor.apply_lsp_edits(ui, edits);
        }
    }
}

pub(crate) fn lsp_rename(editor: &mut Editor, ui: &mut yvim_ui::UIManager, new_name: &str) {
    let (path, language_id, line, character) = match current_buffer_position(editor, ui) {
        Some(p) => p,
        None => return,
    };
    let handle = editor.tokio_runtime.handle().clone();
    if let Some(client) = editor.ensure_lsp_client(&language_id) {
        let result = handle.block_on(async {
            tokio::time::timeout(
                std::time::Duration::from_secs(5),
                client.rename(&path, line, character, new_name),
            )
            .await
            .ok()
            .unwrap_or(Ok(None))
        });
        if let Ok(Some(edits)) = result {
            editor.apply_lsp_edits(ui, edits);
        }
    }
}

pub(crate) fn lsp_references(editor: &mut Editor, ui: &yvim_ui::UIManager) {
    let (path, language_id, line, character) = match current_buffer_position(editor, ui) {
        Some(p) => p,
        None => return,
    };
    let handle = editor.tokio_runtime.handle().clone();
    if let Some(client) = editor.ensure_lsp_client(&language_id) {
        let result = handle.block_on(async {
            tokio::time::timeout(
                std::time::Duration::from_secs(2),
                client.references(&path, line, character),
            )
            .await
            .ok()
            .unwrap_or(Ok(None))
        });
        editor.message = result.ok().flatten().and_then(|v| {
            v.as_array()
                .map(|arr| format!("{} references found", arr.len()))
        });
    }
}

pub(crate) fn lsp_document_symbol(editor: &mut Editor, ui: &yvim_ui::UIManager) {
    let (path, language_id) = {
        let tab = ui.current_tab();
        let win = tab.current_window();
        let buf = match editor.buffers.iter().find(|b| b.id == win.buffer_id) {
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
    if let Some(client) = editor.ensure_lsp_client(&language_id) {
        let result = handle.block_on(async {
            tokio::time::timeout(
                std::time::Duration::from_secs(2),
                client.document_symbol(&path),
            )
            .await
            .ok()
            .unwrap_or(Ok(None))
        });
        editor.message = result.ok().flatten().and_then(|v| {
            v.as_array()
                .map(|arr| format!("{} symbols found", arr.len()))
        });
    }
}

pub(crate) fn lsp_completion(editor: &mut Editor, ui: &yvim_ui::UIManager) {
    let (path, language_id, line, character) = match current_buffer_position(editor, ui) {
        Some(p) => p,
        None => return,
    };
    let handle = editor.tokio_runtime.handle().clone();
    if let Some(client) = editor.ensure_lsp_client(&language_id) {
        let result = handle.block_on(async {
            tokio::time::timeout(
                std::time::Duration::from_secs(2),
                client.completion(&path, line, character),
            )
            .await
            .ok()
            .unwrap_or(Ok(None))
        });
        editor.message = result.ok().flatten().and_then(|v| {
            if let Some(arr) = v.as_array() {
                Some(format!("{} completions", arr.len()))
            } else if let Some(obj) = v.as_object() {
                obj.get("items")
                    .and_then(|i| i.as_array())
                    .map(|arr| format!("{} completions", arr.len()))
            } else {
                None
            }
        });
    }
}

pub(crate) fn lsp_code_actions(editor: &mut Editor, ui: &yvim_ui::UIManager) {
    let (path, language_id, line, character) = match current_buffer_position(editor, ui) {
        Some(p) => p,
        None => return,
    };
    let handle = editor.tokio_runtime.handle().clone();
    if let Some(client) = editor.ensure_lsp_client(&language_id) {
        let end_character = character.saturating_add(1);
        let result = handle.block_on(async {
            tokio::time::timeout(
                std::time::Duration::from_secs(2),
                client.code_actions(&path, line, 0, line, end_character),
            )
            .await
            .ok()
            .unwrap_or(Ok(None))
        });
        editor.message = result.ok().flatten().and_then(|v| {
            v.as_array()
                .map(|arr| format!("{} code actions", arr.len()))
        });
    }
}

pub(crate) fn lsp_signature_help(editor: &mut Editor, ui: &yvim_ui::UIManager) {
    let (path, language_id, line, character) = match current_buffer_position(editor, ui) {
        Some(p) => p,
        None => return,
    };
    let handle = editor.tokio_runtime.handle().clone();
    if let Some(client) = editor.ensure_lsp_client(&language_id) {
        let result = handle.block_on(async {
            tokio::time::timeout(
                std::time::Duration::from_secs(2),
                client.signature_help(&path, line, character),
            )
            .await
            .ok()
            .unwrap_or(Ok(None))
        });
        editor.message = result.ok().flatten().and_then(|v| {
            v.get("signatures")
                .and_then(|s| s.as_array())
                .and_then(|arr| arr.first())
                .and_then(|sig| sig.get("label").and_then(|l| l.as_str()))
                .map(|s| s.to_string())
        });
    }
}
