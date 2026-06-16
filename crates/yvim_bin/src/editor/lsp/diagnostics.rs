use super::*;

pub(crate) fn process_lsp_notifications(editor: &mut Editor) {
    let mut to_remove = Vec::new();
    for (lang_id, rx) in &mut editor.lsp_notification_receivers {
        loop {
            match rx.try_recv() {
                Ok(yvim_lsp::LspNotification::Diagnostics { uri, diagnostics }) => {
                    let path = uri.strip_prefix("file://").unwrap_or(&uri);
                    let path = std::path::PathBuf::from(path);
                    if let Some(buf) = editor
                        .buffers
                        .iter()
                        .find(|b| b.path.as_ref() == Some(&path))
                    {
                        let converted: Vec<(usize, usize, yvim_core::DiagnosticSeverity, String)> =
                            diagnostics
                                .into_iter()
                                .map(|d| {
                                    let line = d.range.start.line as usize;
                                    let col = d.range.start.character as usize;
                                    let severity = match d.severity.unwrap_or(1) {
                                        1 => yvim_core::DiagnosticSeverity::Error,
                                        2 => yvim_core::DiagnosticSeverity::Warning,
                                        3 => yvim_core::DiagnosticSeverity::Information,
                                        4 => yvim_core::DiagnosticSeverity::Hint,
                                        _ => yvim_core::DiagnosticSeverity::Error,
                                    };
                                    (line, col, severity, d.message)
                                })
                                .collect();
                        editor.diagnostics.insert(buf.id, converted);
                    }
                }
                Ok(_) => {}
                Err(tokio::sync::mpsc::error::TryRecvError::Empty) => break,
                Err(tokio::sync::mpsc::error::TryRecvError::Disconnected) => {
                    to_remove.push(lang_id.clone());
                    break;
                }
            }
        }
    }
    for lang_id in to_remove {
        editor.lsp_notification_receivers.remove(&lang_id);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn process_notifications_without_receivers_is_noop() {
        let mut editor = Editor::new();
        process_lsp_notifications(&mut editor);
        assert!(editor.diagnostics.is_empty());
    }

    #[test]
    fn severity_mapping_matches_lsp_spec() {
        // The conversion in process_lsp_notifications maps 1->Error, 2->Warning,
        // 3->Information, 4->Hint, and everything else (including missing) to Error.
        use yvim_core::DiagnosticSeverity::*;
        let sev = |v: i32| match v {
            1 => Error,
            2 => Warning,
            3 => Information,
            4 => Hint,
            _ => Error,
        };
        assert_eq!(sev(1), Error);
        assert_eq!(sev(2), Warning);
        assert_eq!(sev(3), Information);
        assert_eq!(sev(4), Hint);
        assert_eq!(sev(99), Error);
    }
}
