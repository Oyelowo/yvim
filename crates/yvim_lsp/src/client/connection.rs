//! Connection lifecycle and low-level JSON-RPC I/O.

use std::io;
use std::process::Stdio;
use std::sync::Arc;
use std::time::Duration;

use tokio::io::{AsyncBufReadExt, AsyncRead, AsyncReadExt, AsyncWriteExt, BufReader};
use tokio::process::Command;
use tokio::sync::oneshot;

#[cfg(test)]
use tokio::io::AsyncWrite;
#[cfg(test)]
use tokio::sync::mpsc;
use tokio::time::timeout;
use tracing::{error, info, warn};

use yvim_lsp_types::*;

use crate::util;
use crate::{LspClient, LspError, LspResult};

impl LspClient {
    /// Start the server process.
    pub async fn start(&mut self) -> LspResult<()> {
        if self.child.is_some() {
            return Err(LspError::Other("server already started".into()));
        }

        let mut cmd = Command::new(&self.server_cmd);
        cmd.args(&self.server_args)
            .current_dir(&self.root_path)
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped());

        info!(
            "Starting LSP server: {} {:?}",
            self.server_cmd, self.server_args
        );
        let mut child = cmd.spawn()?;

        let stdin = child
            .stdin
            .take()
            .ok_or_else(|| LspError::Other("no stdin".into()))?;
        let stdout = child
            .stdout
            .take()
            .ok_or_else(|| LspError::Other("no stdout".into()))?;
        let stderr = child.stderr.take();

        self.child = Some(child);
        self.stdin = Some(Box::new(stdin));

        self.spawn_reader(Box::new(stdout));

        if let Some(stderr) = stderr {
            tokio::spawn(async move {
                let reader = BufReader::new(stderr);
                let mut lines = reader.lines();
                while let Ok(Some(line)) = lines.next_line().await {
                    warn!("LSP stderr: {}", line);
                }
            });
        }

        Ok(())
    }

    /// Shutdown the server gracefully.
    pub async fn shutdown(&mut self) -> LspResult<()> {
        let _ = self.request("shutdown", serde_json::Value::Null).await;
        let _ = self.notify("exit", serde_json::Value::Null).await;
        self.stdin = None;
        if let Some(mut child) = self.child.take() {
            let _ = timeout(Duration::from_secs(5), child.wait()).await;
        }
        self.initialized = false;
        Ok(())
    }

    /// Send a JSON-RPC request and wait for the response.
    pub(crate) async fn request(
        &mut self,
        method: &str,
        params: serde_json::Value,
    ) -> LspResult<JsonRpcResponse> {
        let id = crate::client::next_id();
        let msg = JsonRpcMessage {
            jsonrpc: "2.0".into(),
            payload: JsonRpcPayload::Request(JsonRpcRequest {
                id: id.clone(),
                method: method.into(),
                params: if params.is_null() { None } else { Some(params) },
            }),
        };
        let body = serde_json::to_string(&msg)?;

        let (tx, rx) = oneshot::channel();
        self.pending.lock().await.insert(id, tx);

        self.send_raw(&body).await?;

        let resp = match timeout(self.request_timeout, rx).await {
            Ok(Ok(r)) => r,
            Ok(Err(_)) => return Err(LspError::Timeout),
            Err(_) => return Err(LspError::Timeout),
        };

        if let Some(err) = resp.error {
            return Err(LspError::Rpc(err));
        }
        Ok(resp)
    }

    /// Send a JSON-RPC notification.
    pub(crate) async fn notify(
        &mut self,
        method: &str,
        params: serde_json::Value,
    ) -> LspResult<()> {
        let msg = JsonRpcMessage {
            jsonrpc: "2.0".into(),
            payload: JsonRpcPayload::Notification(JsonRpcNotification {
                method: method.into(),
                params: if params.is_null() { None } else { Some(params) },
            }),
        };
        let body = serde_json::to_string(&msg)?;
        self.send_raw(&body).await
    }

    /// Returns an error if the client has not completed initialization.
    pub(crate) fn ensure_initialized(&self) -> LspResult<()> {
        if self.initialized {
            Ok(())
        } else {
            Err(LspError::Other("client not initialized".into()))
        }
    }

    /// Returns an error if `enabled` is false, naming the LSP method.
    pub(crate) fn require_capability(enabled: bool, method: &str) -> LspResult<()> {
        if enabled {
            Ok(())
        } else {
            Err(LspError::Other(format!("server does not support {method}")))
        }
    }
}

impl LspClient {
    async fn send_raw(&mut self, body: &str) -> LspResult<()> {
        let header = format!("Content-Length: {}\r\n\r\n{}", body.len(), body);
        let stdin = self.stdin.as_mut().ok_or(LspError::ServerNotRunning)?;
        stdin.write_all(header.as_bytes()).await?;
        stdin.flush().await?;
        Ok(())
    }

    pub(crate) fn spawn_reader(&self, stdout: Box<dyn AsyncRead + Unpin + Send>) {
        let pending = Arc::clone(&self.pending);
        let notification_tx = self.notification_tx.clone();
        tokio::spawn(async move {
            let mut reader = BufReader::new(stdout);
            loop {
                match read_message(&mut reader).await {
                    Ok(buf) => {
                        let text = String::from_utf8_lossy(&buf);
                        match serde_json::from_str::<JsonRpcMessage>(&text) {
                            Ok(JsonRpcMessage {
                                payload: JsonRpcPayload::Response(resp),
                                ..
                            }) => {
                                let mut guard = pending.lock().await;
                                if let Some(tx) = guard.remove(&resp.id) {
                                    let _ = tx.send(resp);
                                }
                            }
                            Ok(JsonRpcMessage {
                                payload: JsonRpcPayload::Notification(notif),
                                ..
                            }) => {
                                util::handle_notification(&notif, &notification_tx);
                            }
                            Ok(_) => {}
                            Err(e) => {
                                warn!("Failed to parse LSP message: {} | body: {}", e, text);
                            }
                        }
                    }
                    Err(e) => {
                        error!("LSP reader error: {}", e);
                        break;
                    }
                }
            }
        });
    }
}

impl LspClient {
    #[cfg(test)]
    pub(crate) fn from_transport(
        reader: Box<dyn AsyncRead + Unpin + Send>,
        writer: Box<dyn AsyncWrite + Unpin + Send>,
        notification_tx: mpsc::UnboundedSender<crate::LspNotification>,
    ) -> Self {
        use std::path::PathBuf;
        let client = Self {
            server_id: 0,
            root_path: PathBuf::new(),
            server_cmd: String::new(),
            server_args: vec![],
            child: None,
            stdin: Some(writer),
            pending: crate::client::PendingMap::default(),
            notification_tx,
            capabilities: None,
            initialized: false,
            request_timeout: std::time::Duration::from_secs(30),
        };
        client.spawn_reader(reader);
        client
    }
}

pub(crate) async fn read_message<R>(reader: &mut BufReader<R>) -> LspResult<Vec<u8>>
where
    R: AsyncRead + Unpin,
{
    let mut content_length: Option<usize> = None;
    loop {
        let mut line = String::new();
        let n = reader.read_line(&mut line).await?;
        if n == 0 {
            return Err(LspError::Io(io::Error::new(
                io::ErrorKind::UnexpectedEof,
                "server closed stream before header",
            )));
        }
        let line = line.trim_end_matches("\r\n").trim_end_matches('\n');
        if line.is_empty() {
            break;
        }
        let Some((key, value)) = line.split_once(':') else {
            continue;
        };
        if key.eq_ignore_ascii_case("Content-Length") {
            content_length = value.trim().parse().ok();
        }
    }
    let len = content_length.ok_or_else(|| {
        LspError::Io(io::Error::new(
            io::ErrorKind::InvalidData,
            "missing or invalid Content-Length",
        ))
    })?;
    let mut buf = vec![0u8; len];
    reader.read_exact(&mut buf).await?;
    Ok(buf)
}

#[cfg(test)]
mod tests;
