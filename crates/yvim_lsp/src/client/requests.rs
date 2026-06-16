//! LSP request methods.

use std::path::Path;

use crate::util;
use crate::{LspClient, LspError, LspResult};

impl LspClient {
    /// Request hover information.
    pub async fn hover(
        &mut self,
        path: &Path,
        line: u32,
        character: u32,
    ) -> LspResult<Option<serde_json::Value>> {
        self.ensure_initialized()?;
        let caps = self
            .capabilities
            .as_ref()
            .ok_or_else(|| LspError::Other("missing server capabilities".into()))?;
        Self::require_capability(caps.hover_provider, "textDocument/hover")?;

        let uri = util::path_to_uri(path);
        let resp = self
            .request(
                "textDocument/hover",
                serde_json::json!({
                    "textDocument": { "uri": uri },
                    "position": { "line": line, "character": character },
                }),
            )
            .await?;
        Ok(resp.result)
    }

    /// Request goto definition.
    pub async fn goto_definition(
        &mut self,
        path: &Path,
        line: u32,
        character: u32,
    ) -> LspResult<Option<serde_json::Value>> {
        self.ensure_initialized()?;
        let caps = self
            .capabilities
            .as_ref()
            .ok_or_else(|| LspError::Other("missing server capabilities".into()))?;
        Self::require_capability(caps.definition_provider, "textDocument/definition")?;

        let uri = util::path_to_uri(path);
        let resp = self
            .request(
                "textDocument/definition",
                serde_json::json!({
                    "textDocument": { "uri": uri },
                    "position": { "line": line, "character": character },
                }),
            )
            .await?;
        Ok(resp.result)
    }

    /// Request references.
    pub async fn references(
        &mut self,
        path: &Path,
        line: u32,
        character: u32,
    ) -> LspResult<Option<serde_json::Value>> {
        self.ensure_initialized()?;
        let caps = self
            .capabilities
            .as_ref()
            .ok_or_else(|| LspError::Other("missing server capabilities".into()))?;
        Self::require_capability(caps.references_provider, "textDocument/references")?;

        let uri = util::path_to_uri(path);
        let resp = self
            .request(
                "textDocument/references",
                serde_json::json!({
                    "textDocument": { "uri": uri },
                    "position": { "line": line, "character": character },
                    "context": { "includeDeclaration": true },
                }),
            )
            .await?;
        Ok(resp.result)
    }

    /// Request document symbols.
    pub async fn document_symbol(&mut self, path: &Path) -> LspResult<Option<serde_json::Value>> {
        self.ensure_initialized()?;
        let caps = self
            .capabilities
            .as_ref()
            .ok_or_else(|| LspError::Other("missing server capabilities".into()))?;
        Self::require_capability(caps.document_symbol_provider, "textDocument/documentSymbol")?;

        let uri = util::path_to_uri(path);
        let resp = self
            .request(
                "textDocument/documentSymbol",
                serde_json::json!({ "textDocument": { "uri": uri } }),
            )
            .await?;
        Ok(resp.result)
    }

    /// Request completions.
    pub async fn completion(
        &mut self,
        path: &Path,
        line: u32,
        character: u32,
    ) -> LspResult<Option<serde_json::Value>> {
        self.ensure_initialized()?;
        let caps = self
            .capabilities
            .as_ref()
            .ok_or_else(|| LspError::Other("missing server capabilities".into()))?;
        Self::require_capability(caps.completion_provider, "textDocument/completion")?;

        let uri = util::path_to_uri(path);
        let resp = self
            .request(
                "textDocument/completion",
                serde_json::json!({
                    "textDocument": { "uri": uri },
                    "position": { "line": line, "character": character },
                }),
            )
            .await?;
        Ok(resp.result)
    }

    /// Request document formatting.
    pub async fn formatting(&mut self, path: &Path) -> LspResult<Option<serde_json::Value>> {
        self.ensure_initialized()?;
        let caps = self
            .capabilities
            .as_ref()
            .ok_or_else(|| LspError::Other("missing server capabilities".into()))?;
        Self::require_capability(caps.document_formatting_provider, "textDocument/formatting")?;

        let uri = util::path_to_uri(path);
        let resp = self
            .request(
                "textDocument/formatting",
                serde_json::json!({
                    "textDocument": { "uri": uri },
                    "options": { "tabSize": 4, "insertSpaces": true },
                }),
            )
            .await?;
        Ok(resp.result)
    }

    /// Request rename.
    pub async fn rename(
        &mut self,
        path: &Path,
        line: u32,
        character: u32,
        new_name: &str,
    ) -> LspResult<Option<serde_json::Value>> {
        self.ensure_initialized()?;
        let caps = self
            .capabilities
            .as_ref()
            .ok_or_else(|| LspError::Other("missing server capabilities".into()))?;
        Self::require_capability(caps.rename_provider, "textDocument/rename")?;

        let uri = util::path_to_uri(path);
        let resp = self
            .request(
                "textDocument/rename",
                serde_json::json!({
                    "textDocument": { "uri": uri },
                    "position": { "line": line, "character": character },
                    "newName": new_name,
                }),
            )
            .await?;
        Ok(resp.result)
    }

    /// Request code actions.
    pub async fn code_actions(
        &mut self,
        path: &Path,
        start_line: u32,
        start_char: u32,
        end_line: u32,
        end_char: u32,
    ) -> LspResult<Option<serde_json::Value>> {
        self.ensure_initialized()?;
        let caps = self
            .capabilities
            .as_ref()
            .ok_or_else(|| LspError::Other("missing server capabilities".into()))?;
        Self::require_capability(caps.code_action_provider, "textDocument/codeAction")?;

        let uri = util::path_to_uri(path);
        let resp = self
            .request(
                "textDocument/codeAction",
                serde_json::json!({
                    "textDocument": { "uri": uri },
                    "range": {
                        "start": { "line": start_line, "character": start_char },
                        "end": { "line": end_line, "character": end_char },
                    },
                    "context": { "diagnostics": [] },
                }),
            )
            .await?;
        Ok(resp.result)
    }

    /// Request signature help.
    pub async fn signature_help(
        &mut self,
        path: &Path,
        line: u32,
        character: u32,
    ) -> LspResult<Option<serde_json::Value>> {
        self.ensure_initialized()?;
        let caps = self
            .capabilities
            .as_ref()
            .ok_or_else(|| LspError::Other("missing server capabilities".into()))?;
        Self::require_capability(caps.signature_help_provider, "textDocument/signatureHelp")?;

        let uri = util::path_to_uri(path);
        let resp = self
            .request(
                "textDocument/signatureHelp",
                serde_json::json!({
                    "textDocument": { "uri": uri },
                    "position": { "line": line, "character": character },
                }),
            )
            .await?;
        Ok(resp.result)
    }

    /// Request code lenses for a document.
    pub async fn code_lens(&mut self, path: &Path) -> LspResult<Option<serde_json::Value>> {
        self.ensure_initialized()?;
        let caps = self
            .capabilities
            .as_ref()
            .ok_or_else(|| LspError::Other("missing server capabilities".into()))?;
        Self::require_capability(caps.code_lens_provider, "textDocument/codeLens")?;

        let uri = util::path_to_uri(path);
        let resp = self
            .request(
                "textDocument/codeLens",
                serde_json::json!({ "textDocument": { "uri": uri } }),
            )
            .await?;
        Ok(resp.result)
    }

    /// Resolve a code lens that the server marked as unresolved.
    pub async fn resolve_code_lens(
        &mut self,
        code_lens: serde_json::Value,
    ) -> LspResult<Option<serde_json::Value>> {
        self.ensure_initialized()?;
        let resp = self.request("codeLens/resolve", code_lens).await?;
        Ok(resp.result)
    }

    /// Request inlay hints for a document.
    pub async fn inlay_hints(&mut self, path: &Path) -> LspResult<Option<serde_json::Value>> {
        self.ensure_initialized()?;
        let caps = self
            .capabilities
            .as_ref()
            .ok_or_else(|| LspError::Other("missing server capabilities".into()))?;
        Self::require_capability(caps.inlay_hint_provider, "textDocument/inlayHint")?;

        let uri = util::path_to_uri(path);
        let resp = self
            .request(
                "textDocument/inlayHint",
                serde_json::json!({ "textDocument": { "uri": uri } }),
            )
            .await?;
        Ok(resp.result)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::Path;

    use tokio::io::{AsyncRead, AsyncWrite, DuplexStream, split};
    use tokio::sync::mpsc;

    use crate::LspNotification;

    fn client_from_duplex(
        server: DuplexStream,
    ) -> (LspClient, mpsc::UnboundedReceiver<LspNotification>) {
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

    #[tokio::test]
    async fn test_code_lens_request_shape() {
        let (server, client_transport) = tokio::io::duplex(1024);
        let (mut client, _rx) = client_from_duplex(client_transport);
        client.initialized = true;
        client.capabilities = Some(crate::ServerCapabilities {
            code_lens_provider: true,
            ..base_capabilities()
        });

        let (mut server_read, _server_write) = split(server);
        let handle = tokio::spawn(async move {
            let req = read_one_message(&mut server_read).await;
            assert_eq!(req["method"], "textDocument/codeLens");
            assert_eq!(req["params"]["textDocument"]["uri"], "file:///tmp/test.rs");
        });

        let result = client.code_lens(Path::new("/tmp/test.rs")).await;
        // The request will time out because we do not send a response; that is
        // fine for this serialization test.
        assert!(result.is_err());
        handle.await.unwrap();
    }

    #[tokio::test]
    async fn test_inlay_hint_request_shape() {
        let (server, client_transport) = tokio::io::duplex(1024);
        let (mut client, _rx) = client_from_duplex(client_transport);
        client.initialized = true;
        client.capabilities = Some(crate::ServerCapabilities {
            inlay_hint_provider: true,
            ..base_capabilities()
        });

        let (mut server_read, _server_write) = split(server);
        let handle = tokio::spawn(async move {
            let req = read_one_message(&mut server_read).await;
            assert_eq!(req["method"], "textDocument/inlayHint");
            assert_eq!(req["params"]["textDocument"]["uri"], "file:///tmp/test.rs");
        });

        let result = client.inlay_hints(Path::new("/tmp/test.rs")).await;
        assert!(result.is_err());
        handle.await.unwrap();
    }

    #[tokio::test]
    async fn test_resolve_code_lens_request_shape() {
        let (server, client_transport) = tokio::io::duplex(1024);
        let (mut client, _rx) = client_from_duplex(client_transport);
        client.initialized = true;

        let lens = serde_json::json!({ "range": { "start": {"line":0,"character":0}, "end": {"line":0,"character":1} } });
        let (mut server_read, _server_write) = split(server);
        let handle = tokio::spawn(async move {
            let req = read_one_message(&mut server_read).await;
            assert_eq!(req["method"], "codeLens/resolve");
            assert_eq!(req["params"]["range"]["start"]["line"], 0);
        });

        let result = client.resolve_code_lens(lens).await;
        assert!(result.is_err());
        handle.await.unwrap();
    }

    #[tokio::test]
    async fn test_hover_request_shape() {
        let (server, client_transport) = tokio::io::duplex(1024);
        let (mut client, _rx) = client_from_duplex(client_transport);
        client.initialized = true;
        client.capabilities = Some(crate::ServerCapabilities {
            hover_provider: true,
            ..base_capabilities()
        });

        let (mut server_read, _server_write) = split(server);
        let handle = tokio::spawn(async move {
            let req = read_one_message(&mut server_read).await;
            assert_eq!(req["method"], "textDocument/hover");
            assert_eq!(req["params"]["textDocument"]["uri"], "file:///tmp/test.rs");
            assert_eq!(req["params"]["position"]["line"], 1);
            assert_eq!(req["params"]["position"]["character"], 2);
        });

        let result = client.hover(Path::new("/tmp/test.rs"), 1, 2).await;
        assert!(result.is_err());
        handle.await.unwrap();
    }

    #[tokio::test]
    async fn test_goto_definition_request_shape() {
        let (server, client_transport) = tokio::io::duplex(1024);
        let (mut client, _rx) = client_from_duplex(client_transport);
        client.initialized = true;
        client.capabilities = Some(crate::ServerCapabilities {
            definition_provider: true,
            ..base_capabilities()
        });

        let (mut server_read, _server_write) = split(server);
        let handle = tokio::spawn(async move {
            let req = read_one_message(&mut server_read).await;
            assert_eq!(req["method"], "textDocument/definition");
        });

        let result = client
            .goto_definition(Path::new("/tmp/test.rs"), 0, 0)
            .await;
        assert!(result.is_err());
        handle.await.unwrap();
    }

    #[tokio::test]
    async fn test_completion_request_shape() {
        let (server, client_transport) = tokio::io::duplex(1024);
        let (mut client, _rx) = client_from_duplex(client_transport);
        client.initialized = true;
        client.capabilities = Some(crate::ServerCapabilities {
            completion_provider: true,
            ..base_capabilities()
        });

        let (mut server_read, _server_write) = split(server);
        let handle = tokio::spawn(async move {
            let req = read_one_message(&mut server_read).await;
            assert_eq!(req["method"], "textDocument/completion");
            assert_eq!(req["params"]["position"]["line"], 3);
            assert_eq!(req["params"]["position"]["character"], 4);
        });

        let result = client.completion(Path::new("/tmp/test.rs"), 3, 4).await;
        assert!(result.is_err());
        handle.await.unwrap();
    }

    #[tokio::test]
    async fn test_formatting_request_shape() {
        let (server, client_transport) = tokio::io::duplex(1024);
        let (mut client, _rx) = client_from_duplex(client_transport);
        client.initialized = true;
        client.capabilities = Some(crate::ServerCapabilities {
            document_formatting_provider: true,
            ..base_capabilities()
        });

        let (mut server_read, _server_write) = split(server);
        let handle = tokio::spawn(async move {
            let req = read_one_message(&mut server_read).await;
            assert_eq!(req["method"], "textDocument/formatting");
            assert_eq!(req["params"]["options"]["tabSize"], 4);
            assert_eq!(req["params"]["options"]["insertSpaces"], true);
        });

        let result = client.formatting(Path::new("/tmp/test.rs")).await;
        assert!(result.is_err());
        handle.await.unwrap();
    }

    #[tokio::test]
    async fn test_rename_request_shape() {
        let (server, client_transport) = tokio::io::duplex(1024);
        let (mut client, _rx) = client_from_duplex(client_transport);
        client.initialized = true;
        client.capabilities = Some(crate::ServerCapabilities {
            rename_provider: true,
            ..base_capabilities()
        });

        let (mut server_read, _server_write) = split(server);
        let handle = tokio::spawn(async move {
            let req = read_one_message(&mut server_read).await;
            assert_eq!(req["method"], "textDocument/rename");
            assert_eq!(req["params"]["newName"], "new_name");
        });

        let result = client
            .rename(Path::new("/tmp/test.rs"), 0, 0, "new_name")
            .await;
        assert!(result.is_err());
        handle.await.unwrap();
    }

    #[tokio::test]
    async fn test_code_actions_request_shape() {
        let (server, client_transport) = tokio::io::duplex(1024);
        let (mut client, _rx) = client_from_duplex(client_transport);
        client.initialized = true;
        client.capabilities = Some(crate::ServerCapabilities {
            code_action_provider: true,
            ..base_capabilities()
        });

        let (mut server_read, _server_write) = split(server);
        let handle = tokio::spawn(async move {
            let req = read_one_message(&mut server_read).await;
            assert_eq!(req["method"], "textDocument/codeAction");
            assert_eq!(req["params"]["range"]["start"]["line"], 0);
            assert_eq!(req["params"]["range"]["end"]["line"], 1);
            assert_eq!(
                req["params"]["context"]["diagnostics"]
                    .as_array()
                    .unwrap()
                    .len(),
                0
            );
        });

        let result = client
            .code_actions(Path::new("/tmp/test.rs"), 0, 0, 1, 5)
            .await;
        assert!(result.is_err());
        handle.await.unwrap();
    }

    #[tokio::test]
    async fn test_signature_help_request_shape() {
        let (server, client_transport) = tokio::io::duplex(1024);
        let (mut client, _rx) = client_from_duplex(client_transport);
        client.initialized = true;
        client.capabilities = Some(crate::ServerCapabilities {
            signature_help_provider: true,
            ..base_capabilities()
        });

        let (mut server_read, _server_write) = split(server);
        let handle = tokio::spawn(async move {
            let req = read_one_message(&mut server_read).await;
            assert_eq!(req["method"], "textDocument/signatureHelp");
        });

        let result = client.signature_help(Path::new("/tmp/test.rs"), 2, 3).await;
        assert!(result.is_err());
        handle.await.unwrap();
    }

    #[tokio::test]
    async fn test_document_symbol_request_shape() {
        let (server, client_transport) = tokio::io::duplex(1024);
        let (mut client, _rx) = client_from_duplex(client_transport);
        client.initialized = true;
        client.capabilities = Some(crate::ServerCapabilities {
            document_symbol_provider: true,
            ..base_capabilities()
        });

        let (mut server_read, _server_write) = split(server);
        let handle = tokio::spawn(async move {
            let req = read_one_message(&mut server_read).await;
            assert_eq!(req["method"], "textDocument/documentSymbol");
        });

        let result = client.document_symbol(Path::new("/tmp/test.rs")).await;
        assert!(result.is_err());
        handle.await.unwrap();
    }

    #[tokio::test]
    async fn test_references_request_shape() {
        let (server, client_transport) = tokio::io::duplex(1024);
        let (mut client, _rx) = client_from_duplex(client_transport);
        client.initialized = true;
        client.capabilities = Some(crate::ServerCapabilities {
            references_provider: true,
            ..base_capabilities()
        });

        let (mut server_read, _server_write) = split(server);
        let handle = tokio::spawn(async move {
            let req = read_one_message(&mut server_read).await;
            assert_eq!(req["method"], "textDocument/references");
            assert_eq!(req["params"]["context"]["includeDeclaration"], true);
        });

        let result = client.references(Path::new("/tmp/test.rs"), 0, 0).await;
        assert!(result.is_err());
        handle.await.unwrap();
    }

    #[tokio::test]
    async fn test_uninitialized_request_blocked() {
        let (_server, client_transport) = tokio::io::duplex(1024);
        let (mut client, _rx) = client_from_duplex(client_transport);
        // initialized = false, capabilities = None
        let err = client
            .hover(Path::new("/tmp/x.rs"), 0, 0)
            .await
            .unwrap_err();
        assert!(err.to_string().contains("not initialized"));
    }
}
