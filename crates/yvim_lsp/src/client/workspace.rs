//! Workspace-level lifecycle and request methods.

use tracing::info;

use crate::util;
use crate::{LspClient, LspError, LspResult, ServerCapabilities};

impl LspClient {
    /// Send initialize request and return server capabilities.
    pub async fn initialize(&mut self) -> LspResult<ServerCapabilities> {
        if self.initialized {
            return Err(LspError::Other("already initialized".into()));
        }

        let root_uri = util::path_to_uri(&self.root_path);
        let params = serde_json::json!({
            "processId": std::process::id(),
            "rootPath": self.root_path.to_string_lossy().to_string(),
            "rootUri": root_uri,
            "capabilities": {
                "textDocument": {
                    "synchronization": { "dynamicRegistration": false, "willSave": false, "willSaveWaitUntil": false, "didSave": true },
                    "completion": { "dynamicRegistration": false, "completionItem": { "snippetSupport": false } },
                    "hover": { "dynamicRegistration": false },
                    "definition": { "dynamicRegistration": false },
                    "documentHighlight": { "dynamicRegistration": false },
                    "documentSymbol": { "dynamicRegistration": false },
                    "codeAction": { "dynamicRegistration": false },
                    "formatting": { "dynamicRegistration": false },
                    "rename": { "dynamicRegistration": false },
                    "publishDiagnostics": { "relatedInformation": false },
                },
                "workspace": {
                    "applyEdit": false,
                    "workspaceEdit": { "documentChanges": false },
                }
            },
            "workspaceFolders": [{ "uri": root_uri, "name": "root" }],
        });

        let resp = self.request("initialize", params).await?;
        let result = resp
            .result
            .ok_or_else(|| LspError::Other("initialize returned error".into()))?;
        let caps = util::parse_capabilities(&result);
        self.capabilities = Some(caps.clone());

        self.notify("initialized", serde_json::json!({})).await?;
        self.initialized = true;

        info!("LSP server {} initialized", self.server_id);
        Ok(caps)
    }

    /// Notify the server that client configuration changed.
    pub async fn did_change_configuration(&mut self, settings: serde_json::Value) -> LspResult<()> {
        self.ensure_initialized()?;
        self.notify(
            "workspace/didChangeConfiguration",
            serde_json::json!({ "settings": settings }),
        )
        .await
    }

    /// Request workspace symbols.
    pub async fn workspace_symbol(&mut self, query: &str) -> LspResult<Option<serde_json::Value>> {
        self.ensure_initialized()?;
        let caps = self
            .capabilities
            .as_ref()
            .ok_or_else(|| LspError::Other("missing server capabilities".into()))?;
        Self::require_capability(caps.workspace_symbol_provider, "workspace/symbol")?;

        let resp = self
            .request("workspace/symbol", serde_json::json!({ "query": query }))
            .await?;
        Ok(resp.result)
    }
}

#[cfg(test)]
mod tests {
    use tokio::io::{AsyncRead, AsyncWrite, DuplexStream, split};
    use tokio::sync::mpsc;

    use crate::LspClient;

    fn base_capabilities() -> crate::ServerCapabilities {
        crate::ServerCapabilities {
            hover_provider: false,
            definition_provider: false,
            completion_provider: false,
            document_formatting_provider: false,
            document_range_formatting_provider: false,
            rename_provider: false,
            code_action_provider: false,
            code_lens_provider: false,
            document_highlight_provider: false,
            document_symbol_provider: false,
            workspace_symbol_provider: false,
            references_provider: false,
            implementation_provider: false,
            type_definition_provider: false,
            color_provider: false,
            folding_range_provider: false,
            execute_command_provider: false,
            semantic_tokens_provider: false,
            inlay_hint_provider: false,
            signature_help_provider: false,
        }
    }

    fn client_from_duplex(
        server: DuplexStream,
    ) -> (LspClient, mpsc::UnboundedReceiver<crate::LspNotification>) {
        let (server_read, server_write) = split(server);
        let (tx, rx) = mpsc::unbounded_channel();
        let mut client = LspClient::from_transport(
            Box::new(server_read) as Box<dyn AsyncRead + Unpin + Send>,
            Box::new(server_write) as Box<dyn AsyncWrite + Unpin + Send>,
            tx,
        );
        client.request_timeout = std::time::Duration::from_millis(100);
        (client, rx)
    }

    async fn read_one_message(
        read_half: &mut tokio::io::ReadHalf<DuplexStream>,
    ) -> serde_json::Value {
        use crate::client::connection::read_message;
        use tokio::io::BufReader;
        let mut reader = BufReader::new(read_half);
        let buf = read_message(&mut reader).await.expect("read message");
        serde_json::from_slice(&buf).expect("valid json")
    }

    #[tokio::test]
    async fn test_initialize_already_initialized_fails() {
        let (_server, client_transport) = tokio::io::duplex(1024);
        let (mut client, _rx) = client_from_duplex(client_transport);
        client.initialized = true;
        let err = client.initialize().await.unwrap_err();
        assert!(err.to_string().contains("already initialized"));
    }

    #[tokio::test]
    async fn test_did_change_configuration_shape() {
        let (server, client_transport) = tokio::io::duplex(1024);
        let (mut client, _rx) = client_from_duplex(client_transport);
        client.initialized = true;

        let (mut server_read, _server_write) = split(server);
        let handle = tokio::spawn(async move {
            let req = read_one_message(&mut server_read).await;
            assert_eq!(req["method"], "workspace/didChangeConfiguration");
            assert_eq!(req["params"]["settings"]["rust"]["analyzer"], "on");
        });

        client
            .did_change_configuration(serde_json::json!({ "rust": { "analyzer": "on" } }))
            .await
            .expect("notification sends without error");
        handle.await.unwrap();
    }

    #[tokio::test]
    async fn test_workspace_symbol_request_shape() {
        let (server, client_transport) = tokio::io::duplex(1024);
        let (mut client, _rx) = client_from_duplex(client_transport);
        client.initialized = true;
        client.capabilities = Some(crate::ServerCapabilities {
            workspace_symbol_provider: true,
            ..base_capabilities()
        });

        let (mut server_read, _server_write) = split(server);
        let handle = tokio::spawn(async move {
            let req = read_one_message(&mut server_read).await;
            assert_eq!(req["method"], "workspace/symbol");
            assert_eq!(req["params"]["query"], "foo");
        });

        let result = client.workspace_symbol("foo").await;
        assert!(result.is_err());
        handle.await.unwrap();
    }
}
