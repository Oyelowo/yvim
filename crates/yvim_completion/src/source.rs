//! Completion sources.

use std::collections::HashSet;
use std::future::Future;
use std::path::Path;
use std::pin::Pin;

use tokio::sync::Mutex;
use yvim_buffer::Buffer;
use yvim_lsp::LspClient;

use crate::item::{CompletionItem, CompletionItemKind};

/// A source of completion suggestions.
pub trait CompletionSource: Send + Sync {
    /// Return suggestions for the given buffer position.
    fn complete<'a>(
        &'a self,
        buffer: &'a Buffer,
        line: usize,
        col: usize,
    ) -> Pin<Box<dyn Future<Output = Vec<CompletionItem>> + Send + 'a>>;
}

// ---------------------------------------------------------------------------
// BufferCompletionSource
// ---------------------------------------------------------------------------

/// Completes words found in the current buffer.
#[derive(Clone, Debug, Default)]
pub struct BufferCompletionSource;

impl BufferCompletionSource {
    /// Create a new buffer completion source.
    #[must_use]
    pub fn new() -> Self {
        Self
    }
}

impl CompletionSource for BufferCompletionSource {
    fn complete<'a>(
        &'a self,
        buffer: &'a Buffer,
        line: usize,
        col: usize,
    ) -> Pin<Box<dyn Future<Output = Vec<CompletionItem>> + Send + 'a>> {
        Box::pin(async move {
            let prefix = current_prefix(buffer, line, col);
            if prefix.is_empty() {
                return Vec::new();
            }

            let text = buffer.to_string();
            let words = extract_words(&text);
            let mut seen = HashSet::new();
            let mut items = Vec::new();

            for word in words {
                if word.starts_with(&prefix) && word != prefix && seen.insert(word.clone()) {
                    items.push(CompletionItem::new(word, CompletionItemKind::Text));
                }
            }

            items
        })
    }
}

pub(crate) fn current_prefix(buffer: &Buffer, line: usize, col: usize) -> String {
    let line_text = buffer.line(line);
    let byte_col = line_text
        .char_indices()
        .nth(col)
        .map(|(i, _)| i)
        .unwrap_or(line_text.len());

    let before = &line_text[..byte_col];
    let start = before
        .char_indices()
        .rfind(|(_, c)| !c.is_alphanumeric() && *c != '_')
        .map(|(i, c)| i + c.len_utf8())
        .unwrap_or(0);
    before[start..].to_string()
}

pub(crate) fn extract_words(text: &str) -> Vec<String> {
    let mut words = Vec::new();
    let mut current = String::new();

    for ch in text.chars() {
        if ch.is_alphanumeric() || ch == '_' {
            current.push(ch);
        } else if !current.is_empty() {
            words.push(current.clone());
            current.clear();
        }
    }
    if !current.is_empty() {
        words.push(current);
    }

    words
}

// ---------------------------------------------------------------------------
// PathCompletionSource
// ---------------------------------------------------------------------------

/// Completes file system paths.
#[derive(Clone, Debug, Default)]
pub struct PathCompletionSource;

impl PathCompletionSource {
    /// Create a new path completion source.
    #[must_use]
    pub fn new() -> Self {
        Self
    }
}

impl CompletionSource for PathCompletionSource {
    fn complete<'a>(
        &'a self,
        buffer: &'a Buffer,
        line: usize,
        col: usize,
    ) -> Pin<Box<dyn Future<Output = Vec<CompletionItem>> + Send + 'a>> {
        Box::pin(async move {
            let prefix = current_path_prefix(buffer, line, col);
            if prefix.is_empty() {
                return Vec::new();
            }

            let (dir, file_prefix) = if prefix.ends_with('/') {
                (std::path::PathBuf::from(&prefix), String::new())
            } else {
                let path = std::path::PathBuf::from(&prefix);
                let dir = path.parent().map(|p| p.to_path_buf()).unwrap_or_default();
                let file_prefix = path
                    .file_name()
                    .and_then(|n| n.to_str())
                    .unwrap_or("")
                    .to_string();
                (dir, file_prefix)
            };

            let mut items = Vec::new();
            if let Ok(entries) = std::fs::read_dir(&dir) {
                for entry in entries.flatten() {
                    let name = entry.file_name().to_string_lossy().to_string();
                    if name.starts_with(file_prefix.as_str()) {
                        let label = if entry.file_type().map(|t| t.is_dir()).unwrap_or(false) {
                            format!("{name}/")
                        } else {
                            name.clone()
                        };
                        let kind = if label.ends_with('/') {
                            CompletionItemKind::Folder
                        } else {
                            CompletionItemKind::File
                        };
                        items.push(CompletionItem::new(label, kind).with_detail(name));
                    }
                }
            }

            items
        })
    }
}

fn current_path_prefix(buffer: &Buffer, line: usize, col: usize) -> String {
    let line_text = buffer.line(line);
    let byte_col = line_text
        .char_indices()
        .nth(col)
        .map(|(i, _)| i)
        .unwrap_or(line_text.len());

    let before = &line_text[..byte_col];
    // Find the start of the path by looking for whitespace or common delimiters
    let start = before
        .rfind(|c: char| {
            c.is_whitespace() || c == '"' || c == '\'' || c == '(' || c == ',' || c == '='
        })
        .map(|i| i + 1)
        .unwrap_or(0);
    before[start..].to_string()
}

// ---------------------------------------------------------------------------
// LspCompletionSource
// ---------------------------------------------------------------------------

/// Client abstraction used by [`LspCompletionSource`] to request completions.
///
/// Implemented for `Arc<Mutex<LspClient>>` so real server connections can be
/// used, and the trait makes it easy to inject mock responses in tests.
pub trait LspCompletionClient: Send + Sync {
    /// Request `textDocument/completion` from the LSP server.
    fn completion<'a>(
        &'a self,
        path: &'a Path,
        line: u32,
        character: u32,
    ) -> Pin<Box<dyn Future<Output = yvim_lsp::LspResult<Option<serde_json::Value>>> + Send + 'a>>;
}

impl LspCompletionClient for std::sync::Arc<Mutex<LspClient>> {
    fn completion<'a>(
        &'a self,
        path: &'a Path,
        line: u32,
        character: u32,
    ) -> Pin<Box<dyn Future<Output = yvim_lsp::LspResult<Option<serde_json::Value>>> + Send + 'a>>
    {
        Box::pin(async move {
            let mut client = self.lock().await;
            client.completion(path, line, character).await
        })
    }
}

/// Completes using a connected LSP client.
pub struct LspCompletionSource {
    client: Box<dyn LspCompletionClient>,
}

impl LspCompletionSource {
    /// Create a new LSP completion source backed by the given client.
    #[must_use]
    pub fn new(client: Box<dyn LspCompletionClient>) -> Self {
        Self { client }
    }
}

impl CompletionSource for LspCompletionSource {
    fn complete<'a>(
        &'a self,
        buffer: &'a Buffer,
        line: usize,
        col: usize,
    ) -> Pin<Box<dyn Future<Output = Vec<CompletionItem>> + Send + 'a>> {
        Box::pin(async move {
            let path = match buffer.path.as_ref() {
                Some(p) => p,
                None => return Vec::new(),
            };

            match self.client.completion(path, line as u32, col as u32).await {
                Ok(Some(value)) => parse_lsp_completion_response(value),
                Ok(None) | Err(_) => Vec::new(),
            }
        })
    }
}

fn parse_lsp_completion_response(value: serde_json::Value) -> Vec<CompletionItem> {
    let items: Vec<serde_json::Value> = match value {
        serde_json::Value::Array(arr) => arr,
        serde_json::Value::Object(mut map) => map
            .remove("items")
            .and_then(|v| match v {
                serde_json::Value::Array(arr) => Some(arr),
                _ => None,
            })
            .unwrap_or_default(),
        _ => return Vec::new(),
    };

    items
        .into_iter()
        .filter_map(|item| lsp_item_to_completion_item(&item))
        .collect()
}

fn lsp_item_to_completion_item(value: &serde_json::Value) -> Option<CompletionItem> {
    let label = value.get("label")?.as_str()?.to_string();
    let kind = value
        .get("kind")
        .and_then(|k| k.as_i64())
        .map(map_completion_kind)
        .unwrap_or(CompletionItemKind::Text);
    let detail = value
        .get("detail")
        .and_then(|d| d.as_str())
        .map(String::from);
    let insert_text = value
        .get("insertText")
        .and_then(|t| t.as_str())
        .map(String::from);
    let insert_text_format = value.get("insertTextFormat").and_then(|f| f.as_i64());

    let snippet_source: &str = if let Some(text_edit) = value.get("textEdit") {
        text_edit
            .get("newText")
            .and_then(|t| t.as_str())
            .or(insert_text.as_deref())
            .unwrap_or(&label)
    } else {
        insert_text.as_deref().unwrap_or(&label)
    };

    let expanded_snippet = if insert_text_format == Some(2) {
        yvim_snippets::Snippet::parse(snippet_source)
            .ok()
            .and_then(|snippet| yvim_snippets::ExpandedSnippet::expand(&snippet, &|_| None).ok())
    } else {
        None
    };

    Some(CompletionItem {
        label,
        detail,
        kind,
        insert_text,
        expanded_snippet,
    })
}

fn map_completion_kind(kind: i64) -> CompletionItemKind {
    match kind {
        1 => CompletionItemKind::Text,
        2 => CompletionItemKind::Method,
        3 => CompletionItemKind::Function,
        4 => CompletionItemKind::Constructor,
        5 => CompletionItemKind::Field,
        6 => CompletionItemKind::Variable,
        7 => CompletionItemKind::Class,
        8 => CompletionItemKind::Interface,
        9 => CompletionItemKind::Module,
        10 => CompletionItemKind::Property,
        11 => CompletionItemKind::Unit,
        12 => CompletionItemKind::Value,
        13 => CompletionItemKind::Enum,
        14 => CompletionItemKind::Keyword,
        15 => CompletionItemKind::Snippet,
        16 => CompletionItemKind::Color,
        17 => CompletionItemKind::File,
        18 => CompletionItemKind::Reference,
        19 => CompletionItemKind::Folder,
        20 => CompletionItemKind::EnumMember,
        21 => CompletionItemKind::Constant,
        22 => CompletionItemKind::Struct,
        23 => CompletionItemKind::Event,
        24 => CompletionItemKind::Operator,
        25 => CompletionItemKind::TypeParameter,
        _ => CompletionItemKind::Text,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn make_buffer(text: &str) -> Buffer {
        let mut buf = Buffer::new(1);
        buf.insert_str(0, text);
        buf
    }

    #[tokio::test]
    async fn test_buffer_completion_basic() {
        let buf = make_buffer("hello world help heroic");
        let source = BufferCompletionSource::new();
        let items = source.complete(&buf, 0, 2).await; // "he"
        let labels: Vec<String> = items.iter().map(|i| i.label.clone()).collect();
        assert!(labels.contains(&"hello".to_string()));
        assert!(labels.contains(&"help".to_string()));
        assert!(labels.contains(&"heroic".to_string()));
        assert!(!labels.contains(&"world".to_string()));
    }

    #[tokio::test]
    async fn test_buffer_completion_no_prefix() {
        let buf = make_buffer("foo bar");
        let source = BufferCompletionSource::new();
        let items = source.complete(&buf, 0, 0).await;
        assert!(items.is_empty());
    }

    #[tokio::test]
    async fn test_buffer_completion_at_end_of_word() {
        let buf = make_buffer("hello world help");
        let source = BufferCompletionSource::new();
        // Cursor after "hel" — should still complete
        let items = source.complete(&buf, 0, 3).await;
        let labels: Vec<String> = items.iter().map(|i| i.label.clone()).collect();
        assert!(labels.contains(&"hello".to_string()));
        assert!(labels.contains(&"help".to_string()));
    }

    #[tokio::test]
    async fn test_buffer_completion_no_duplicates() {
        let buf = make_buffer("test test testing");
        let source = BufferCompletionSource::new();
        let items = source.complete(&buf, 0, 4).await; // "test"
        let test_count = items.iter().filter(|i| i.label == "test").count();
        assert_eq!(test_count, 0, "should not include the prefix itself");
    }

    #[tokio::test]
    async fn test_buffer_completion_empty_buffer() {
        let buf = make_buffer("");
        let source = BufferCompletionSource::new();
        let items = source.complete(&buf, 0, 0).await;
        assert!(items.is_empty());
    }

    #[tokio::test]
    async fn test_buffer_completion_single_match() {
        let buf = make_buffer("hello");
        let source = BufferCompletionSource::new();
        let items = source.complete(&buf, 0, 2).await; // "he"
        assert_eq!(items.len(), 1);
        assert_eq!(items[0].label, "hello");
    }

    #[tokio::test]
    async fn test_buffer_completion_no_match() {
        let buf = make_buffer("hello world xy");
        let source = BufferCompletionSource::new();
        let items = source.complete(&buf, 0, 14).await; // "xy" at end
        let labels: Vec<String> = items.iter().map(|i| i.label.clone()).collect();
        // "xy" itself is excluded as the prefix; nothing else starts with "xy".
        assert!(labels.is_empty());
    }

    #[test]
    fn test_extract_words() {
        let words = extract_words("hello_world foo-bar baz");
        assert!(words.contains(&"hello_world".to_string()));
        assert!(words.contains(&"foo".to_string()));
        assert!(words.contains(&"bar".to_string()));
        assert!(words.contains(&"baz".to_string()));
    }

    #[test]
    fn test_extract_words_empty() {
        let words = extract_words("");
        assert!(words.is_empty());
    }

    #[test]
    fn test_extract_words_only_delimiters() {
        let words = extract_words("!@#$%");
        assert!(words.is_empty());
    }

    #[tokio::test]
    async fn test_path_completion_source_empty_prefix() {
        let buf = make_buffer("foo bar");
        let source = PathCompletionSource::new();
        let items = source.complete(&buf, 0, 0).await;
        assert!(items.is_empty());
    }

    #[test]
    fn test_current_prefix_mid_line() {
        let buf = make_buffer("foo bar baz");
        let prefix = current_prefix(&buf, 0, 7); // cursor after "bar "
        assert_eq!(prefix, "bar");
    }

    #[test]
    fn test_current_prefix_start_of_line() {
        let buf = make_buffer("hello");
        let prefix = current_prefix(&buf, 0, 0);
        assert_eq!(prefix, "");
    }

    // -----------------------------------------------------------------------
    // LspCompletionSource tests
    // -----------------------------------------------------------------------

    struct MockLspClient {
        response: Option<serde_json::Value>,
    }

    impl LspCompletionClient for MockLspClient {
        fn completion<'a>(
            &'a self,
            _path: &'a Path,
            _line: u32,
            _character: u32,
        ) -> Pin<Box<dyn Future<Output = yvim_lsp::LspResult<Option<serde_json::Value>>> + Send + 'a>>
        {
            let response = self.response.clone();
            Box::pin(async move { Ok(response) })
        }
    }

    fn make_lsp_buffer_with_path(text: &str, path: &str) -> Buffer {
        let mut buf = Buffer::new(1);
        buf.insert_str(0, text);
        buf.set_path(path);
        buf
    }

    #[tokio::test]
    async fn test_lsp_source_parses_items() {
        let response = serde_json::json!({
            "items": [
                { "label": "alpha", "kind": 6, "detail": "an alpha" },
                { "label": "beta", "kind": 3 },
            ]
        });
        let source = LspCompletionSource::new(Box::new(MockLspClient {
            response: Some(response),
        }));
        let buf = make_lsp_buffer_with_path("al", "/tmp/test.rs");
        let items = source.complete(&buf, 0, 2).await;
        assert_eq!(items.len(), 2);
        assert_eq!(items[0].label, "alpha");
        assert_eq!(items[0].kind, CompletionItemKind::Variable);
        assert_eq!(items[0].detail.as_deref(), Some("an alpha"));
        assert_eq!(items[1].label, "beta");
        assert_eq!(items[1].kind, CompletionItemKind::Function);
    }

    #[tokio::test]
    async fn test_lsp_source_handles_array_response() {
        let response = serde_json::json!([
            { "label": "gamma", "kind": 1 }
        ]);
        let source = LspCompletionSource::new(Box::new(MockLspClient {
            response: Some(response),
        }));
        let buf = make_lsp_buffer_with_path("g", "/tmp/test.rs");
        let items = source.complete(&buf, 0, 1).await;
        assert_eq!(items.len(), 1);
        assert_eq!(items[0].label, "gamma");
    }

    #[tokio::test]
    async fn test_lsp_source_returns_empty_on_error() {
        struct FailingClient;
        impl LspCompletionClient for FailingClient {
            fn completion<'a>(
                &'a self,
                _path: &'a Path,
                _line: u32,
                _character: u32,
            ) -> Pin<
                Box<
                    dyn Future<Output = yvim_lsp::LspResult<Option<serde_json::Value>>> + Send + 'a,
                >,
            > {
                Box::pin(async move { Err(yvim_lsp::LspError::ServerNotRunning) })
            }
        }

        let source = LspCompletionSource::new(Box::new(FailingClient));
        let buf = make_lsp_buffer_with_path("x", "/tmp/test.rs");
        let items = source.complete(&buf, 0, 1).await;
        assert!(items.is_empty());
    }

    #[tokio::test]
    async fn test_lsp_source_requires_buffer_path() {
        let response = serde_json::json!({ "items": [{ "label": "x" }] });
        let source = LspCompletionSource::new(Box::new(MockLspClient {
            response: Some(response),
        }));
        let mut buf = Buffer::new(1);
        buf.insert_str(0, "x");
        // No path set.
        let items = source.complete(&buf, 0, 1).await;
        assert!(items.is_empty());
    }

    #[tokio::test]
    async fn test_lsp_source_snippet_expansion() {
        let response = serde_json::json!({
            "items": [
                {
                    "label": "fn",
                    "kind": 15,
                    "insertText": "fn ${1:name}() { $0 }",
                    "insertTextFormat": 2,
                }
            ]
        });
        let source = LspCompletionSource::new(Box::new(MockLspClient {
            response: Some(response),
        }));
        let buf = make_lsp_buffer_with_path("fn", "/tmp/test.rs");
        let items = source.complete(&buf, 0, 2).await;
        assert_eq!(items.len(), 1);
        let item = &items[0];
        assert_eq!(item.label, "fn");
        assert_eq!(item.kind, CompletionItemKind::Snippet);
        let expanded = item
            .expanded_snippet
            .as_ref()
            .expect("snippet should be expanded");
        assert_eq!(expanded.text, "fn name() { 0 }");
        assert_eq!(expanded.tab_stops.len(), 2);
    }

    #[tokio::test]
    async fn test_lsp_source_ignores_plain_text_snippet() {
        let response = serde_json::json!({
            "items": [
                {
                    "label": "plain",
                    "kind": 1,
                    "insertText": "plain text",
                    "insertTextFormat": 1,
                }
            ]
        });
        let source = LspCompletionSource::new(Box::new(MockLspClient {
            response: Some(response),
        }));
        let buf = make_lsp_buffer_with_path("pl", "/tmp/test.rs");
        let items = source.complete(&buf, 0, 2).await;
        assert_eq!(items.len(), 1);
        assert!(items[0].expanded_snippet.is_none());
    }

    #[test]
    fn test_parse_lsp_completion_response_skips_invalid() {
        let value = serde_json::json!({
            "items": [
                { "label": "ok" },
                { "kind": 1 }, // missing label
            ]
        });
        let items = parse_lsp_completion_response(value);
        assert_eq!(items.len(), 1);
        assert_eq!(items[0].label, "ok");
    }

    #[test]
    fn test_completion_kind_mapping() {
        assert_eq!(map_completion_kind(3), CompletionItemKind::Function);
        assert_eq!(map_completion_kind(99), CompletionItemKind::Text);
    }

    #[test]
    fn test_completion_kind_exhaustive_mapping() {
        let cases = [
            (1, CompletionItemKind::Text),
            (2, CompletionItemKind::Method),
            (3, CompletionItemKind::Function),
            (4, CompletionItemKind::Constructor),
            (5, CompletionItemKind::Field),
            (6, CompletionItemKind::Variable),
            (7, CompletionItemKind::Class),
            (8, CompletionItemKind::Interface),
            (9, CompletionItemKind::Module),
            (10, CompletionItemKind::Property),
            (11, CompletionItemKind::Unit),
            (12, CompletionItemKind::Value),
            (13, CompletionItemKind::Enum),
            (14, CompletionItemKind::Keyword),
            (15, CompletionItemKind::Snippet),
            (16, CompletionItemKind::Color),
            (17, CompletionItemKind::File),
            (18, CompletionItemKind::Reference),
            (19, CompletionItemKind::Folder),
            (20, CompletionItemKind::EnumMember),
            (21, CompletionItemKind::Constant),
            (22, CompletionItemKind::Struct),
            (23, CompletionItemKind::Event),
            (24, CompletionItemKind::Operator),
            (25, CompletionItemKind::TypeParameter),
        ];
        for (kind, expected) in cases {
            assert_eq!(map_completion_kind(kind), expected, "mapping for {kind}");
        }
        assert_eq!(map_completion_kind(0), CompletionItemKind::Text);
        assert_eq!(map_completion_kind(26), CompletionItemKind::Text);
    }

    // -----------------------------------------------------------------------
    // PathCompletionSource tests
    // -----------------------------------------------------------------------

    struct TempDir(std::path::PathBuf);

    impl TempDir {
        fn new(prefix: &str) -> Self {
            use std::sync::atomic::{AtomicUsize, Ordering};
            static COUNTER: AtomicUsize = AtomicUsize::new(0);
            let n = COUNTER.fetch_add(1, Ordering::Relaxed);
            let path =
                std::env::temp_dir().join(format!("{}_{}_{}", prefix, std::process::id(), n));
            std::fs::create_dir_all(&path).unwrap();
            Self(path)
        }

        fn path(&self) -> &std::path::Path {
            &self.0
        }
    }

    impl Drop for TempDir {
        fn drop(&mut self) {
            let _ = std::fs::remove_dir_all(&self.0);
        }
    }

    fn make_path_buffer(prefix: &str) -> Buffer {
        let mut buf = Buffer::new(1);
        buf.insert_str(0, prefix);
        buf
    }

    #[tokio::test]
    async fn test_path_completion_lists_files_and_dirs() {
        let dir = TempDir::new("yvim_completion_path");
        std::fs::write(dir.path().join("alpha.txt"), "a").unwrap();
        std::fs::write(dir.path().join("beta.rs"), "b").unwrap();
        std::fs::create_dir(dir.path().join("gamma")).unwrap();

        let prefix = format!("{}/", dir.path().to_str().unwrap());
        let buf = make_path_buffer(&prefix);
        let source = PathCompletionSource::new();
        let items = source.complete(&buf, 0, prefix.chars().count()).await;

        let mut labels: Vec<String> = items.iter().map(|i| i.label.clone()).collect();
        labels.sort();
        assert_eq!(labels, vec!["alpha.txt", "beta.rs", "gamma/"]);

        let kinds: Vec<CompletionItemKind> = items.iter().map(|i| i.kind).collect();
        assert!(kinds.contains(&CompletionItemKind::Folder));
        assert!(kinds.contains(&CompletionItemKind::File));
    }

    #[tokio::test]
    async fn test_path_completion_respects_file_prefix() {
        let dir = TempDir::new("yvim_completion_path_prefix");
        std::fs::write(dir.path().join("alpha.txt"), "a").unwrap();
        std::fs::write(dir.path().join("beta.rs"), "b").unwrap();

        let prefix = format!("{}/al", dir.path().to_str().unwrap());
        let buf = make_path_buffer(&prefix);
        let source = PathCompletionSource::new();
        let items = source.complete(&buf, 0, prefix.chars().count()).await;

        assert_eq!(items.len(), 1);
        assert_eq!(items[0].label, "alpha.txt");
        assert_eq!(items[0].kind, CompletionItemKind::File);
    }

    #[tokio::test]
    async fn test_path_completion_returns_empty_for_missing_dir() {
        let prefix = "/dev/nonexistent_yvim_completion_dir/";
        let buf = make_path_buffer(prefix);
        let source = PathCompletionSource::new();
        let items = source.complete(&buf, 0, prefix.chars().count()).await;
        assert!(items.is_empty());
    }

    #[tokio::test]
    async fn test_path_completion_after_delimiter() {
        let dir = TempDir::new("yvim_completion_path_delim");
        std::fs::write(dir.path().join("data.json"), "{}").unwrap();

        let path = format!("{}/data", dir.path().display());
        let line = format!("load {}", path);
        let col = line.chars().count();
        let mut buf = Buffer::new(1);
        buf.insert_str(0, &line);

        let source = PathCompletionSource::new();
        let items = source.complete(&buf, 0, col).await;
        assert_eq!(items.len(), 1);
        assert_eq!(items[0].label, "data.json");
    }

    // -----------------------------------------------------------------------
    // LspCompletionSource additional tests
    // -----------------------------------------------------------------------

    #[tokio::test]
    async fn test_lsp_source_uses_textedit_newtext() {
        let response = serde_json::json!({
            "items": [
                {
                    "label": "wrap",
                    "textEdit": { "range": { "start": {"line":0,"character":0}, "end": {"line":0,"character":2} }, "newText": "wrapped" },
                }
            ]
        });
        let source = LspCompletionSource::new(Box::new(MockLspClient {
            response: Some(response),
        }));
        let buf = make_lsp_buffer_with_path("wr", "/tmp/test.rs");
        let items = source.complete(&buf, 0, 2).await;
        assert_eq!(items.len(), 1);
        assert_eq!(items[0].label, "wrap");
        assert_eq!(items[0].insert_text, None);
    }

    #[tokio::test]
    async fn test_lsp_source_falls_back_from_array_textedit() {
        // LSP 3.18 allows `textEdit` to be an array; the current parser only
        // handles objects, so it should fall back to `insertText`.
        let response = serde_json::json!({
            "items": [
                {
                    "label": "fallback",
                    "insertText": "fallback_text",
                    "textEdit": [
                        { "range": { "start": {"line":0,"character":0}, "end": {"line":0,"character":0} }, "newText": "ignored" }
                    ],
                }
            ]
        });
        let source = LspCompletionSource::new(Box::new(MockLspClient {
            response: Some(response),
        }));
        let buf = make_lsp_buffer_with_path("f", "/tmp/test.rs");
        let items = source.complete(&buf, 0, 1).await;
        assert_eq!(items.len(), 1);
        assert_eq!(items[0].insert_text.as_deref(), Some("fallback_text"));
    }

    #[tokio::test]
    async fn test_lsp_source_null_response_returns_empty() {
        let response = serde_json::Value::Null;
        let source = LspCompletionSource::new(Box::new(MockLspClient {
            response: Some(response),
        }));
        let buf = make_lsp_buffer_with_path("x", "/tmp/test.rs");
        let items = source.complete(&buf, 0, 1).await;
        assert!(items.is_empty());
    }

    #[tokio::test]
    async fn test_lsp_source_snippet_with_textedit() {
        let response = serde_json::json!({
            "items": [
                {
                    "label": "struct",
                    "kind": 22,
                    "textEdit": { "range": { "start": {"line":0,"character":0}, "end": {"line":0,"character":0} }, "newText": "struct ${1:Name} { $0 }" },
                    "insertTextFormat": 2,
                }
            ]
        });
        let source = LspCompletionSource::new(Box::new(MockLspClient {
            response: Some(response),
        }));
        let buf = make_lsp_buffer_with_path("s", "/tmp/test.rs");
        let items = source.complete(&buf, 0, 1).await;
        assert_eq!(items.len(), 1);
        assert_eq!(items[0].kind, CompletionItemKind::Struct);
        let expanded = items[0].expanded_snippet.as_ref().expect("snippet");
        assert_eq!(expanded.text, "struct Name { 0 }");
        assert!(!expanded.tab_stops.is_empty());
    }

    // -----------------------------------------------------------------------
    // Property tests
    // -----------------------------------------------------------------------

    use quickcheck::{TestResult, quickcheck};

    #[test]
    fn prop_extract_words_are_word_char_runs() {
        fn prop(s: String) -> bool {
            let words = extract_words(&s);
            for word in &words {
                if word.is_empty() {
                    return false;
                }
                if !word.chars().all(|c| c.is_alphanumeric() || c == '_') {
                    return false;
                }
            }
            // Consecutive words must be separated by at least one non-word char.
            let mut search_start = 0;
            for (i, word) in words.iter().enumerate() {
                let pos = match s[search_start..].find(word) {
                    Some(p) => search_start + p,
                    None => return false,
                };
                if i > 0 {
                    let between = &s[search_start..pos];
                    if between.is_empty()
                        || between.chars().all(|c| c.is_alphanumeric() || c == '_')
                    {
                        return false;
                    }
                }
                search_start = pos + word.len();
            }
            true
        }
        quickcheck(prop as fn(String) -> bool);
    }

    #[test]
    fn prop_extract_words_roundtrip_on_word_lists() {
        fn prop(words: Vec<String>) -> TestResult {
            let words: Vec<String> = words
                .into_iter()
                .filter(|w| !w.is_empty() && w.chars().all(|c| c.is_alphanumeric() || c == '_'))
                .collect();
            if words.is_empty() {
                return TestResult::discard();
            }
            let text = words.join(" ");
            TestResult::from_bool(extract_words(&text) == words)
        }
        quickcheck(prop as fn(Vec<String>) -> TestResult);
    }

    #[test]
    fn prop_current_prefix_col_zero_is_empty() {
        fn prop(text: String) -> bool {
            let buf = make_buffer(&text);
            current_prefix(&buf, 0, 0).is_empty()
        }
        quickcheck(prop as fn(String) -> bool);
    }

    #[test]
    fn prop_current_prefix_contains_only_word_chars() {
        fn prop(text: String, col: usize) -> TestResult {
            if text.contains('\n') {
                return TestResult::discard();
            }
            let buf = make_buffer(&text);
            let line = buf.line(0);
            let max_col = line.chars().count();
            let col = col.min(max_col);
            let prefix = current_prefix(&buf, 0, col);
            TestResult::from_bool(
                prefix.chars().all(|c| c.is_alphanumeric() || c == '_')
                    && prefix.chars().count() <= col,
            )
        }
        quickcheck(prop as fn(String, usize) -> TestResult);
    }

    #[test]
    fn prop_current_prefix_is_suffix_of_line_before_col() {
        fn prop(text: String, col: usize) -> TestResult {
            if text.contains('\n') {
                return TestResult::discard();
            }
            let buf = make_buffer(&text);
            let line = buf.line(0);
            let max_col = line.chars().count();
            let col = col.min(max_col);
            let prefix = current_prefix(&buf, 0, col);

            let byte_col = line
                .char_indices()
                .nth(col)
                .map(|(i, _)| i)
                .unwrap_or(line.len());
            let before = &line[..byte_col];
            TestResult::from_bool(before.ends_with(&prefix))
        }
        quickcheck(prop as fn(String, usize) -> TestResult);
    }

    #[test]
    fn prop_buffer_completion_matches_expected_set() {
        fn prop(text: String, col: usize) -> TestResult {
            if text.contains('\n') {
                return TestResult::discard();
            }
            let buf = make_buffer(&text);
            let line = buf.line(0);
            let max_col = line.chars().count();
            let col = col.min(max_col);
            let prefix = current_prefix(&buf, 0, col);

            let runtime = tokio::runtime::Runtime::new().expect("tokio runtime");
            let source = BufferCompletionSource::new();
            let items = runtime.block_on(source.complete(&buf, 0, col));

            if prefix.is_empty() {
                return TestResult::from_bool(items.is_empty());
            }

            let mut seen = std::collections::HashSet::new();
            let expected: Vec<String> = extract_words(&text)
                .into_iter()
                .filter(|w| w.starts_with(&prefix) && w != &prefix && seen.insert(w.clone()))
                .collect();

            let actual: Vec<String> = items.into_iter().map(|i| i.label).collect();
            TestResult::from_bool(actual == expected)
        }
        quickcheck(prop as fn(String, usize) -> TestResult);
    }
}
