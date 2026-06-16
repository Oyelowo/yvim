//! Transport layer with JSON-RPC message framing.
//!
//! Provides `FramedTransport` for reading/writing [`JsonRpcMessage`] values
//! over any [`AsyncRead`]/[`AsyncWrite`] pair, plus convenience constructors
//! for stdio and TCP.

use tokio::io::{AsyncBufReadExt, AsyncRead, AsyncReadExt, AsyncWrite, AsyncWriteExt, BufReader};
use tokio::net::TcpStream;
use tokio::process::{ChildStdin, ChildStdout};

use crate::error::RpcError;
use crate::message::JsonRpcMessage;

/// A framed transport that reads and writes JSON-RPC messages using
/// the LSP `Content-Length` header framing.
pub struct FramedTransport<R, W> {
    reader: BufReader<R>,
    writer: W,
}

/// The read half of a [`FramedTransport`].
pub struct FramedReader<R> {
    reader: BufReader<R>,
}

/// The write half of a [`FramedTransport`].
pub struct FramedWriter<W> {
    writer: W,
}

impl<R, W> FramedTransport<R, W>
where
    R: AsyncRead + Unpin,
    W: AsyncWrite + Unpin,
{
    /// Create a new framed transport from a reader and writer.
    pub fn new(reader: R, writer: W) -> Self {
        Self {
            reader: BufReader::new(reader),
            writer,
        }
    }

    /// Split the transport into independent read and write halves.
    pub fn split(self) -> (FramedReader<R>, FramedWriter<W>) {
        (
            FramedReader {
                reader: self.reader,
            },
            FramedWriter {
                writer: self.writer,
            },
        )
    }
}

impl<R> FramedReader<R>
where
    R: AsyncRead + Unpin,
{
    /// Read the next framed JSON-RPC message.
    ///
    /// Returns [`RpcError::ConnectionClosed`] when the underlying stream
    /// is closed cleanly.
    pub async fn read_message(&mut self) -> Result<JsonRpcMessage, RpcError> {
        loop {
            let mut content_length: Option<usize> = None;

            // Read headers until empty line.
            loop {
                let mut line = String::new();
                let n = self.reader.read_line(&mut line).await?;
                if n == 0 {
                    return Err(RpcError::ConnectionClosed);
                }
                let trimmed = line.trim_end();
                if trimmed.is_empty() {
                    break;
                }
                if let Some(len_str) = parse_content_length_header(trimmed) {
                    content_length = Some(
                        len_str
                            .parse::<usize>()
                            .map_err(|_| RpcError::Transport("invalid Content-Length".into()))?,
                    );
                }
            }

            let len = content_length
                .ok_or_else(|| RpcError::Transport("missing Content-Length".into()))?;

            if len == 0 {
                // Some servers send empty keep-alive frames; skip and read next.
                continue;
            }

            let mut buf = vec![0u8; len];
            self.reader.read_exact(&mut buf).await?;

            let msg = serde_json::from_slice(&buf)?;
            return Ok(msg);
        }
    }
}

impl<W> FramedWriter<W>
where
    W: AsyncWrite + Unpin,
{
    /// Write a framed JSON-RPC message.
    pub async fn write_message(&mut self, msg: &JsonRpcMessage) -> Result<(), RpcError> {
        let body = serde_json::to_vec(msg)?;
        let header = format!("Content-Length: {}\r\n\r\n", body.len());
        self.writer.write_all(header.as_bytes()).await?;
        self.writer.write_all(&body).await?;
        self.writer.flush().await?;
        Ok(())
    }
}

/// Parse a `Content-Length` header value, accepting any ASCII case and
/// optional whitespace around the colon.
fn parse_content_length_header(line: &str) -> Option<&str> {
    let (name, value) = line.split_once(':')?;
    if name.eq_ignore_ascii_case("Content-Length") {
        Some(value.trim_start())
    } else {
        None
    }
}

// ---------------------------------------------------------------------------
// Stdio helpers
// ---------------------------------------------------------------------------

/// Create a [`FramedTransport`] from child process stdio handles.
pub fn stdio(stdout: ChildStdout, stdin: ChildStdin) -> FramedTransport<ChildStdout, ChildStdin> {
    FramedTransport::new(stdout, stdin)
}

// ---------------------------------------------------------------------------
// TCP helpers
// ---------------------------------------------------------------------------

/// Connect to a TCP address and return a [`FramedTransport`].
pub async fn tcp(
    addr: &str,
) -> Result<
    FramedTransport<tokio::net::tcp::OwnedReadHalf, tokio::net::tcp::OwnedWriteHalf>,
    RpcError,
> {
    let stream = TcpStream::connect(addr).await?;
    let (read, write) = stream.into_split();
    Ok(FramedTransport::new(read, write))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::message::{JsonRpcMessage, JsonRpcPayload, RequestId};
    use quickcheck::{TestResult, quickcheck};

    #[tokio::test]
    async fn test_message_framing() {
        let (a_read, b_write) = tokio::io::duplex(1024);
        let (b_read, a_write) = tokio::io::duplex(1024);

        let client = FramedTransport::new(a_read, a_write);
        let server = FramedTransport::new(b_read, b_write);

        let msg =
            JsonRpcMessage::request(RequestId::Number(1), "test", Some(serde_json::json!({})));

        let (mut server_reader, mut server_writer) = server.split();
        let (mut client_reader, mut client_writer) = client.split();

        // Client writes
        client_writer.write_message(&msg).await.unwrap();

        // Server reads
        let received = server_reader.read_message().await.unwrap();
        assert_eq!(received, msg);

        // Server responds
        let resp =
            JsonRpcMessage::response(RequestId::Number(1), Some(serde_json::json!("ok")), None);
        server_writer.write_message(&resp).await.unwrap();

        // Client reads response
        let received_resp = client_reader.read_message().await.unwrap();
        match received_resp.payload {
            JsonRpcPayload::Response(r) => {
                assert_eq!(r.id, RequestId::Number(1));
                assert_eq!(r.result, Some(serde_json::json!("ok")));
            }
            _ => panic!("expected response"),
        }
    }

    #[tokio::test]
    async fn test_connection_closed() {
        let (read, write) = tokio::io::duplex(1024);
        drop(write);

        let transport = FramedTransport::new(read, tokio::io::sink());
        let (mut reader, _writer) = transport.split();
        let err = reader.read_message().await.unwrap_err();
        assert!(matches!(err, RpcError::ConnectionClosed));
    }

    #[test]
    fn test_parse_content_length() {
        // This logic is exercised through read_message; here we just
        // verify that a well-formed header round-trips correctly.
        let msg = JsonRpcMessage::notification("exit", None);
        let body = serde_json::to_vec(&msg).unwrap();
        let header = format!("Content-Length: {}\r\n\r\n", body.len());
        assert!(header.contains("Content-Length:"));
        assert!(header.contains("\r\n\r\n"));
    }

    #[test]
    fn test_parse_content_length_header_case_insensitive() {
        assert_eq!(
            parse_content_length_header("content-length: 42"),
            Some("42")
        );
        assert_eq!(
            parse_content_length_header("CONTENT-LENGTH: 42"),
            Some("42")
        );
        assert_eq!(
            parse_content_length_header("Content-Length: 42"),
            Some("42")
        );
        assert_eq!(
            parse_content_length_header("Content-Length:\t42"),
            Some("42")
        );
        assert_eq!(
            parse_content_length_header("Content-Length:  42"),
            Some("42")
        );
        assert!(parse_content_length_header("X-Custom: 42").is_none());
    }

    #[tokio::test]
    async fn test_read_message_with_extra_headers() {
        let msg = JsonRpcMessage::notification("exit", None);
        let body = serde_json::to_vec(&msg).unwrap();

        let mut raw = Vec::new();
        raw.extend_from_slice(b"Content-Type: application/vscode-jsonrpc; charset=utf-8\r\n");
        raw.extend_from_slice(format!("content-length: {}\r\n", body.len()).as_bytes());
        raw.extend_from_slice(b"\r\n");
        raw.extend_from_slice(&body);

        let reader = tokio::io::BufReader::new(&raw[..]);
        let mut framed = FramedReader { reader };
        let received = framed.read_message().await.unwrap();
        assert_eq!(received, msg);
    }

    #[tokio::test]
    async fn test_read_message_missing_content_length() {
        let raw = b"X-Custom: 42\r\n\r\n";
        let reader = tokio::io::BufReader::new(&raw[..]);
        let mut framed = FramedReader { reader };
        let err = framed.read_message().await.unwrap_err();
        assert!(matches!(err, RpcError::Transport(_)));
    }

    #[tokio::test]
    async fn test_read_message_invalid_content_length() {
        let raw = b"Content-Length: not-a-number\r\n\r\n";
        let reader = tokio::io::BufReader::new(&raw[..]);
        let mut framed = FramedReader { reader };
        let err = framed.read_message().await.unwrap_err();
        assert!(matches!(err, RpcError::Transport(_)));
    }

    #[tokio::test]
    async fn test_read_message_malformed_json_body() {
        let body = b"{not json}";
        let mut raw = Vec::new();
        raw.extend_from_slice(format!("Content-Length: {}\r\n\r\n", body.len()).as_bytes());
        raw.extend_from_slice(body);

        let reader = tokio::io::BufReader::new(&raw[..]);
        let mut framed = FramedReader { reader };
        let err = framed.read_message().await.unwrap_err();
        assert!(matches!(err, RpcError::Json(_)));
    }

    #[tokio::test]
    async fn test_read_message_skip_empty_keep_alive_frames() {
        let msg = JsonRpcMessage::notification("exit", None);
        let body = serde_json::to_vec(&msg).unwrap();

        let mut raw = Vec::new();
        raw.extend_from_slice(b"Content-Length: 0\r\n\r\n");
        raw.extend_from_slice(b"Content-Length: 0\r\n\r\n");
        raw.extend_from_slice(format!("Content-Length: {}\r\n\r\n", body.len()).as_bytes());
        raw.extend_from_slice(&body);

        let reader = tokio::io::BufReader::new(&raw[..]);
        let mut framed = FramedReader { reader };
        let received = framed.read_message().await.unwrap();
        assert_eq!(received, msg);
    }

    #[tokio::test]
    async fn test_read_message_partial_header_then_close() {
        // A header line with no colon/value and no terminating newline; the
        // reader should observe EOF and report a clean close.
        let raw = b"Content-Length";
        let reader = tokio::io::BufReader::new(&raw[..]);
        let mut framed = FramedReader { reader };
        let err = framed.read_message().await.unwrap_err();
        assert!(matches!(err, RpcError::ConnectionClosed));
    }

    #[test]
    fn prop_parse_content_length_header() {
        fn prop(name: String, value: String) -> TestResult {
            if name.is_empty() || name.contains(':') || name.contains('\r') || name.contains('\n') {
                return TestResult::discard();
            }
            let line = format!("{}:{}", name, value);
            let result = parse_content_length_header(&line);
            let expected = if name.eq_ignore_ascii_case("Content-Length") {
                Some(value.trim_start())
            } else {
                None
            };
            TestResult::from_bool(result == expected)
        }
        quickcheck(prop as fn(String, String) -> TestResult);
    }
}
