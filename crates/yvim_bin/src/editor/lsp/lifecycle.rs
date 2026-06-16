use super::*;

pub(crate) fn ensure_lsp_client<'a>(
    editor: &'a mut Editor,
    language_id: &str,
) -> Option<&'a mut yvim_lsp::LspClient> {
    if !editor.lsp_clients.contains_key(language_id) {
        let (cmd, args) = match language_id {
            "rust" => ("rust-analyzer", vec![]),
            "python" => ("pylsp", vec![]),
            "javascript" | "typescript" => {
                ("typescript-language-server", vec!["--stdio".to_string()])
            }
            "go" => ("gopls", vec![]),
            _ => return None,
        };
        let root = std::env::current_dir().unwrap_or_default();
        let (mut client, notifications) = yvim_lsp::LspClient::new(1, &root, cmd, args);
        let started = editor.tokio_runtime.handle().block_on(async {
            client.start().await.ok()?;
            let _ = client.initialize().await.ok()?;
            Some(())
        });
        if started.is_some() {
            editor.lsp_clients.insert(language_id.to_string(), client);
            editor
                .lsp_notification_receivers
                .insert(language_id.to_string(), notifications);
        }
    }
    editor.lsp_clients.get_mut(language_id)
}

pub(crate) fn lsp_shutdown_all(editor: &mut Editor) {
    let handle = editor.tokio_runtime.handle().clone();
    for client in editor.lsp_clients.values_mut() {
        let _ = handle.block_on(async {
            tokio::time::timeout(std::time::Duration::from_secs(3), client.shutdown())
                .await
                .ok()
        });
    }
    editor.lsp_clients.clear();
    editor.lsp_notification_receivers.clear();
}
