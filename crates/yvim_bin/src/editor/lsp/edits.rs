use super::*;

pub(crate) fn apply_lsp_edits(
    editor: &mut Editor,
    _ui: &mut yvim_ui::UIManager,
    edits_value: serde_json::Value,
) {
    let mut modified_ids = Vec::new();

    let changes = edits_value
        .get("changes")
        .and_then(|c| c.as_object())
        .cloned();
    if let Some(obj) = changes {
        for (uri, text_edits) in obj {
            let path = uri.strip_prefix("file://").unwrap_or(&uri);
            let path = std::path::PathBuf::from(path);
            if let Some(buf) = editor
                .buffers
                .iter_mut()
                .find(|b| b.path.as_ref() == Some(&path))
                && let Some(edits) = text_edits.as_array()
            {
                let mut sorted_edits: Vec<_> = edits.iter().collect();
                sort_edits_descending(&mut sorted_edits);
                for edit in sorted_edits {
                    apply_single_edit(buf, edit);
                }
                buf.dirty = true;
                modified_ids.push(buf.id);
            }
        }
    }

    if let Some(doc_changes) = edits_value
        .get("documentChanges")
        .and_then(|c| c.as_array())
        .cloned()
    {
        for change in doc_changes {
            if let Some(edits) = change.get("edits").and_then(|e| e.as_array())
                && let Some(uri) = change
                    .get("textDocument")
                    .and_then(|td| td.get("uri"))
                    .and_then(|u| u.as_str())
            {
                let path = uri.strip_prefix("file://").unwrap_or(uri);
                let path = std::path::PathBuf::from(path);
                if let Some(buf) = editor
                    .buffers
                    .iter_mut()
                    .find(|b| b.path.as_ref() == Some(&path))
                {
                    let mut sorted_edits: Vec<_> = edits.iter().collect();
                    sort_edits_descending(&mut sorted_edits);
                    for edit in sorted_edits {
                        apply_single_edit(buf, edit);
                    }
                    buf.dirty = true;
                    modified_ids.push(buf.id);
                }
            }
        }
    }

    // Deduplicate while preserving order.
    let mut seen = std::collections::HashSet::new();
    modified_ids.retain(|id| seen.insert(*id));

    for id in modified_ids {
        editor.refresh_syntax(id);
        editor.lsp_did_change(id);
    }
}

fn apply_single_edit(buf: &mut yvim_buffer::Buffer, edit: &serde_json::Value) {
    if let (Some(range), Some(new_text)) = (
        edit.get("range"),
        edit.get("newText").and_then(|v| v.as_str()),
    ) {
        let start_line = range
            .get("start")
            .and_then(|s| s.get("line"))
            .and_then(|l| l.as_u64())
            .unwrap_or(0) as usize;
        let start_char = range
            .get("start")
            .and_then(|s| s.get("character"))
            .and_then(|c| c.as_u64())
            .unwrap_or(0) as usize;
        let end_line = range
            .get("end")
            .and_then(|s| s.get("line"))
            .and_then(|l| l.as_u64())
            .unwrap_or(0) as usize;
        let end_char = range
            .get("end")
            .and_then(|s| s.get("character"))
            .and_then(|c| c.as_u64())
            .unwrap_or(0) as usize;
        let start_byte = buf.line_col_to_char(start_line, start_char);
        let end_byte = buf.line_col_to_char(end_line, end_char);
        buf.delete_range(start_byte, end_byte);
        buf.insert_str(start_byte, new_text);
    }
}

fn edit_start_position(edit: &serde_json::Value) -> (u64, u64) {
    edit.get("range")
        .and_then(|r| r.get("start"))
        .map(|s| {
            (
                s.get("line").and_then(|l| l.as_u64()).unwrap_or(0),
                s.get("character").and_then(|c| c.as_u64()).unwrap_or(0),
            )
        })
        .unwrap_or((0, 0))
}

fn sort_edits_descending(edits: &mut Vec<&serde_json::Value>) {
    edits.sort_by(|a, b| {
        let a_pos = edit_start_position(a);
        let b_pos = edit_start_position(b);
        b_pos.cmp(&a_pos)
    });
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn edits_sorted_by_start_position_descending() {
        let edits = json!([
            { "range": { "start": { "line": 1, "character": 0 }, "end": { "line": 1, "character": 5 } }, "newText": "a" },
            { "range": { "start": { "line": 2, "character": 0 }, "end": { "line": 2, "character": 5 } }, "newText": "b" },
            { "range": { "start": { "line": 1, "character": 10 }, "end": { "line": 1, "character": 15 } }, "newText": "c" },
        ]);
        let arr = edits.as_array().unwrap();
        let mut sorted: Vec<_> = arr.iter().collect();
        sort_edits_descending(&mut sorted);
        let positions: Vec<_> = sorted.iter().map(|e| edit_start_position(e)).collect();
        assert_eq!(positions, vec![(2, 0), (1, 10), (1, 0)]);
    }

    #[test]
    fn edits_on_same_line_sorted_by_character_descending() {
        let edits = json!([
            { "range": { "start": { "line": 5, "character": 2 }, "end": { "line": 5, "character": 4 } }, "newText": "x" },
            { "range": { "start": { "line": 5, "character": 8 }, "end": { "line": 5, "character": 10 } }, "newText": "y" },
            { "range": { "start": { "line": 5, "character": 4 }, "end": { "line": 5, "character": 6 } }, "newText": "z" },
        ]);
        let arr = edits.as_array().unwrap();
        let mut sorted: Vec<_> = arr.iter().collect();
        sort_edits_descending(&mut sorted);
        let positions: Vec<_> = sorted.iter().map(|e| edit_start_position(e)).collect();
        assert_eq!(positions, vec![(5, 8), (5, 4), (5, 2)]);
    }

    #[test]
    fn apply_single_edit_replaces_text() {
        let mut buf = yvim_buffer::Buffer::new(1);
        buf.set_text("hello world\nsecond line");
        let edit = json!({
            "range": {
                "start": { "line": 0, "character": 6 },
                "end": { "line": 0, "character": 11 }
            },
            "newText": "Rust"
        });
        apply_single_edit(&mut buf, &edit);
        assert_eq!(buf.to_text(), "hello Rust\nsecond line");
    }

    #[test]
    fn apply_lsp_edits_missing_buffer_is_noop() {
        let mut editor = Editor::new();
        let mut ui = yvim_ui::UIManager::new();
        let edits = json!({
            "changes": {
                "file:///missing.rs": [
                    { "range": { "start": { "line": 0, "character": 0 }, "end": { "line": 0, "character": 1 } }, "newText": "x" }
                ]
            }
        });
        apply_lsp_edits(&mut editor, &mut ui, edits);
        assert!(editor.buffers.is_empty());
    }

    #[test]
    fn apply_lsp_edits_malformed_edit_is_noop() {
        let mut editor = Editor::new();
        let mut ui = yvim_ui::UIManager::new();
        let mut buf = yvim_buffer::Buffer::new(1);
        buf.set_text("hello");
        buf.set_path(std::path::Path::new("/tmp/test.rs"));
        editor.buffers.push(buf);
        let edits = json!({
            "changes": {
                "file:///tmp/test.rs": [
                    { "notRange": {} }
                ]
            }
        });
        apply_lsp_edits(&mut editor, &mut ui, edits);
        assert_eq!(editor.buffers[0].to_text(), "hello");
    }

    #[test]
    fn apply_lsp_document_changes() {
        let mut editor = Editor::new();
        let mut ui = yvim_ui::UIManager::new();
        let mut buf = yvim_buffer::Buffer::new(1);
        buf.set_text("alpha beta");
        buf.set_path(std::path::Path::new("/tmp/doc.rs"));
        editor.buffers.push(buf);

        let edits = json!({
            "documentChanges": [
                {
                    "textDocument": { "uri": "file:///tmp/doc.rs" },
                    "edits": [
                        { "range": { "start": { "line": 0, "character": 0 }, "end": { "line": 0, "character": 5 } }, "newText": "ALPHA" }
                    ]
                }
            ]
        });
        apply_lsp_edits(&mut editor, &mut ui, edits);
        assert_eq!(editor.buffers[0].to_text(), "ALPHA beta");
    }
}
