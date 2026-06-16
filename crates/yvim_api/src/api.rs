//! YvimApi — external API for integrations.

use crate::{ApiError, Result};
use serde::{Deserialize, Serialize};
use serde_json::Value;

/// External-facing API for controlling YVIM.
///
/// `YvimApi` is used by test frameworks, external integrations, and the
/// JSON-RPC server. It holds lightweight references/callbacks to the actual
/// editor state. In this stub implementation the state is simulated so that
/// the API surface is complete and testable.
#[derive(Debug, Clone)]
pub struct YvimApi {
    state: ApiState,
}

#[derive(Debug, Clone, Default)]
struct ApiState {
    buffers: Vec<BufferInfo>,
    current_buffer: usize,
    next_buffer_id: u64,
    keys_sent: Vec<String>,
    commands_executed: Vec<String>,
}

/// Information about an open buffer.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct BufferInfo {
    /// Buffer ID.
    pub id: u64,
    /// File path (if any).
    pub path: Option<String>,
    /// Buffer name.
    pub name: String,
    /// Whether the buffer has been modified.
    pub modified: bool,
    /// Current cursor line.
    pub line: usize,
    /// Current cursor column.
    pub col: usize,
}

impl YvimApi {
    /// Create a new API instance with no open buffers.
    pub fn new() -> Self {
        Self {
            state: ApiState::default(),
        }
    }

    /// Open a file in a new buffer.
    pub fn open_file(&mut self, path: impl AsRef<str>) -> Result<BufferInfo> {
        let path_str = path.as_ref().to_string();
        let id = self.state.next_buffer_id;
        self.state.next_buffer_id += 1;
        let name = std::path::Path::new(&path_str)
            .file_name()
            .and_then(|n| n.to_str())
            .unwrap_or(&path_str)
            .to_string();

        let info = BufferInfo {
            id,
            path: Some(path_str),
            name,
            modified: false,
            line: 0,
            col: 0,
        };

        self.state.buffers.push(info.clone());
        self.state.current_buffer = self.state.buffers.len() - 1;
        Ok(info)
    }

    /// Send a key sequence to the editor.
    pub fn send_keys(&mut self, keys: impl AsRef<str>) -> Result<()> {
        let keys = keys.as_ref();
        if keys.is_empty() {
            return Err(ApiError::InvalidKeys("empty key sequence".into()));
        }
        self.state.keys_sent.push(keys.to_string());
        Ok(())
    }

    /// Get information about the current buffer.
    pub fn get_current_buffer(&self) -> Result<BufferInfo> {
        self.state
            .buffers
            .get(self.state.current_buffer)
            .cloned()
            .ok_or_else(|| ApiError::BufferNotFound("no current buffer".into()))
    }

    /// Execute an ex command.
    pub fn execute_command(&mut self, command: impl AsRef<str>) -> Result<Value> {
        let cmd = command.as_ref().trim();
        if cmd.is_empty() {
            return Err(ApiError::UnknownCommand("empty command".into()));
        }

        self.state.commands_executed.push(cmd.to_string());

        // Simple built-in command dispatch
        if cmd == ":q" || cmd == ":quit" {
            return Ok(serde_json::json!({"status": "quitting"}));
        }
        if cmd == ":w" || cmd == ":write" {
            if let Some(buf) = self.state.buffers.get_mut(self.state.current_buffer) {
                buf.modified = false;
            }
            return Ok(serde_json::json!({"status": "written"}));
        }
        if cmd == ":e" || cmd == ":edit" {
            return Ok(serde_json::json!({"status": "edited", "path": null}));
        }
        if cmd.starts_with(":e ") || cmd.starts_with(":edit ") {
            let path = cmd.split_once(' ').map(|x| x.1).unwrap_or("").trim();
            let info = self.open_file(path)?;
            return Ok(serde_json::json!(info));
        }

        Ok(serde_json::json!({"status": "executed", "command": cmd}))
    }

    /// Return the list of all open buffers.
    pub fn list_buffers(&self) -> Vec<BufferInfo> {
        self.state.buffers.clone()
    }

    /// Switch to a buffer by ID.
    pub fn switch_buffer(&mut self, id: u64) -> Result<()> {
        let idx = self
            .state
            .buffers
            .iter()
            .position(|b| b.id == id)
            .ok_or_else(|| ApiError::BufferNotFound(format!("id={}", id)))?;
        self.state.current_buffer = idx;
        Ok(())
    }

    /// Close a buffer by ID.
    pub fn close_buffer(&mut self, id: u64) -> Result<()> {
        let idx = self
            .state
            .buffers
            .iter()
            .position(|b| b.id == id)
            .ok_or_else(|| ApiError::BufferNotFound(format!("id={}", id)))?;
        self.state.buffers.remove(idx);
        if self.state.current_buffer >= self.state.buffers.len() && !self.state.buffers.is_empty() {
            self.state.current_buffer = self.state.buffers.len() - 1;
        }
        Ok(())
    }

    /// Return all key sequences that have been sent.
    pub fn keys_sent(&self) -> &[String] {
        &self.state.keys_sent
    }

    /// Return all commands that have been executed.
    pub fn commands_executed(&self) -> &[String] {
        &self.state.commands_executed
    }

    /// Clear the key and command history.
    pub fn clear_history(&mut self) {
        self.state.keys_sent.clear();
        self.state.commands_executed.clear();
    }
}

impl Default for YvimApi {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use quickcheck::{TestResult, quickcheck};

    #[test]
    fn test_open_file() {
        let mut api = YvimApi::new();
        let buf = api.open_file("/tmp/test.txt").unwrap();
        assert_eq!(buf.name, "test.txt");
        assert_eq!(buf.id, 0);
    }

    #[test]
    fn test_get_current_buffer() {
        let mut api = YvimApi::new();
        api.open_file("/tmp/a.txt").unwrap();
        let buf = api.get_current_buffer().unwrap();
        assert_eq!(buf.name, "a.txt");
    }

    #[test]
    fn test_get_current_buffer_empty() {
        let api = YvimApi::new();
        assert!(api.get_current_buffer().is_err());
    }

    #[test]
    fn test_send_keys() {
        let mut api = YvimApi::new();
        api.send_keys("jjj").unwrap();
        api.send_keys("k").unwrap();
        assert_eq!(api.keys_sent(), &["jjj", "k"]);
    }

    #[test]
    fn test_send_empty_keys_fails() {
        let mut api = YvimApi::new();
        assert!(api.send_keys("").is_err());
    }

    #[test]
    fn test_execute_command_write() {
        let mut api = YvimApi::new();
        api.open_file("/tmp/x.txt").unwrap();
        let result = api.execute_command(":w").unwrap();
        assert_eq!(result["status"], "written");
    }

    #[test]
    fn test_execute_command_quit() {
        let mut api = YvimApi::new();
        let result = api.execute_command(":q").unwrap();
        assert_eq!(result["status"], "quitting");
    }

    #[test]
    fn test_execute_command_edit() {
        let mut api = YvimApi::new();
        let result = api.execute_command(":e /tmp/new.txt").unwrap();
        assert_eq!(result["name"], "new.txt");
    }

    #[test]
    fn test_execute_empty_command_fails() {
        let mut api = YvimApi::new();
        assert!(api.execute_command("").is_err());
    }

    #[test]
    fn test_execute_command_write_prefix_only() {
        let mut api = YvimApi::new();
        api.open_file("/tmp/x.txt").unwrap();
        // :writeanything should not be treated as :write.
        let result = api.execute_command(":writeanything").unwrap();
        assert_eq!(result["status"], "executed");
        assert_eq!(result["command"], ":writeanything");
    }

    #[test]
    fn test_execute_command_wq_not_write() {
        let mut api = YvimApi::new();
        api.open_file("/tmp/x.txt").unwrap();
        let result = api.execute_command(":wq").unwrap();
        assert_eq!(result["status"], "executed");
        assert_eq!(result["command"], ":wq");
    }

    #[test]
    fn test_execute_command_edit_no_path() {
        let mut api = YvimApi::new();
        let result = api.execute_command(":e").unwrap();
        assert_eq!(result["status"], "edited");
    }

    #[test]
    fn test_switch_buffer() {
        let mut api = YvimApi::new();
        api.open_file("/tmp/a.txt").unwrap();
        api.open_file("/tmp/b.txt").unwrap();
        api.switch_buffer(0).unwrap();
        let buf = api.get_current_buffer().unwrap();
        assert_eq!(buf.name, "a.txt");
    }

    #[test]
    fn test_switch_buffer_missing() {
        let mut api = YvimApi::new();
        assert!(api.switch_buffer(99).is_err());
    }

    #[test]
    fn test_close_buffer() {
        let mut api = YvimApi::new();
        api.open_file("/tmp/a.txt").unwrap();
        api.open_file("/tmp/b.txt").unwrap();
        api.close_buffer(0).unwrap();
        assert_eq!(api.list_buffers().len(), 1);
    }

    #[test]
    fn test_list_buffers() {
        let mut api = YvimApi::new();
        api.open_file("/tmp/1.txt").unwrap();
        api.open_file("/tmp/2.txt").unwrap();
        let buffers = api.list_buffers();
        assert_eq!(buffers.len(), 2);
    }

    #[test]
    fn test_clear_history() {
        let mut api = YvimApi::new();
        api.send_keys("x").unwrap();
        api.execute_command(":q").unwrap();
        api.clear_history();
        assert!(api.keys_sent().is_empty());
        assert!(api.commands_executed().is_empty());
    }

    #[test]
    fn test_default_equals_new() {
        let a = YvimApi::new();
        let b = YvimApi::default();
        assert_eq!(a.list_buffers(), b.list_buffers());
        assert_eq!(a.keys_sent(), b.keys_sent());
        assert_eq!(a.commands_executed(), b.commands_executed());
    }

    #[test]
    fn test_clone_preserves_isolation() {
        let mut a = YvimApi::new();
        a.open_file("/tmp/a.txt").unwrap();
        let mut b = a.clone();
        b.send_keys("x").unwrap();
        assert!(a.keys_sent().is_empty());
        assert_eq!(b.keys_sent(), &["x"]);
    }

    #[test]
    fn test_open_file_empty_path() {
        let mut api = YvimApi::new();
        let buf = api.open_file("").unwrap();
        assert_eq!(buf.path, Some("".to_string()));
        assert_eq!(buf.name, "");
        assert_eq!(buf.id, 0);
    }

    #[test]
    fn test_open_file_path_with_no_file_name() {
        let mut api = YvimApi::new();
        let path = "/";
        let buf = api.open_file(path).unwrap();
        assert_eq!(buf.path, Some(path.to_string()));
        assert_eq!(buf.name, path);
    }

    #[test]
    fn test_open_file_id_unique_after_close() {
        let mut api = YvimApi::new();
        let a = api.open_file("/tmp/a.txt").unwrap();
        let b = api.open_file("/tmp/b.txt").unwrap();
        api.close_buffer(a.id).unwrap();
        let c = api.open_file("/tmp/c.txt").unwrap();
        assert_eq!(a.id, 0);
        assert_eq!(b.id, 1);
        assert_eq!(c.id, 2);
        let ids: std::collections::HashSet<_> = api.list_buffers().iter().map(|b| b.id).collect();
        assert_eq!(ids.len(), api.list_buffers().len());
    }

    #[test]
    fn test_close_only_buffer_empties_state() {
        let mut api = YvimApi::new();
        let buf = api.open_file("/tmp/a.txt").unwrap();
        api.close_buffer(buf.id).unwrap();
        assert!(api.list_buffers().is_empty());
        assert!(api.get_current_buffer().is_err());
    }

    #[test]
    fn test_close_current_buffer_moves_to_previous_when_last() {
        let mut api = YvimApi::new();
        api.open_file("/tmp/a.txt").unwrap();
        let b = api.open_file("/tmp/b.txt").unwrap();
        api.close_buffer(b.id).unwrap();
        let current = api.get_current_buffer().unwrap();
        assert_eq!(current.name, "a.txt");
    }

    #[test]
    fn test_close_buffer_before_current_keeps_current_valid() {
        let mut api = YvimApi::new();
        let a = api.open_file("/tmp/a.txt").unwrap();
        api.open_file("/tmp/b.txt").unwrap();
        let c = api.open_file("/tmp/c.txt").unwrap();
        api.close_buffer(a.id).unwrap();
        assert_eq!(api.get_current_buffer().unwrap().id, c.id);
    }

    #[test]
    fn test_get_current_buffer_after_close_all() {
        let mut api = YvimApi::new();
        let a = api.open_file("/tmp/a.txt").unwrap();
        let b = api.open_file("/tmp/b.txt").unwrap();
        api.close_buffer(a.id).unwrap();
        api.close_buffer(b.id).unwrap();
        assert!(api.get_current_buffer().is_err());
    }

    #[test]
    fn test_switch_to_current_buffer() {
        let mut api = YvimApi::new();
        let a = api.open_file("/tmp/a.txt").unwrap();
        api.open_file("/tmp/b.txt").unwrap();
        api.switch_buffer(a.id).unwrap();
        assert_eq!(api.get_current_buffer().unwrap().id, a.id);
    }

    #[test]
    fn test_execute_command_whitespace_only_fails() {
        let mut api = YvimApi::new();
        assert!(api.execute_command("   ").is_err());
        assert!(api.execute_command("\t\n").is_err());
    }

    #[test]
    fn test_execute_command_leading_and_trailing_whitespace() {
        let mut api = YvimApi::new();
        let result = api.execute_command("  :q  ").unwrap();
        assert_eq!(result["status"], "quitting");
        assert_eq!(api.commands_executed(), &[":q"]);
    }

    #[test]
    fn test_execute_command_write_without_buffer() {
        let mut api = YvimApi::new();
        let result = api.execute_command(":w").unwrap();
        assert_eq!(result["status"], "written");
    }

    #[test]
    fn test_execute_command_unknown() {
        let mut api = YvimApi::new();
        let result = api.execute_command(":foo").unwrap();
        assert_eq!(result["status"], "executed");
        assert_eq!(result["command"], ":foo");
    }

    #[test]
    fn test_keys_sent_preserves_whitespace() {
        let mut api = YvimApi::new();
        api.send_keys("   ").unwrap();
        assert_eq!(api.keys_sent(), &["   "]);
    }

    quickcheck! {
        fn prop_open_file_adds_buffer(path: String) -> bool {
            let mut api = YvimApi::new();
            let before = api.list_buffers().len();
            let info = api.open_file(&path).unwrap();
            api.list_buffers().len() == before + 1
                && api.get_current_buffer().unwrap().id == info.id
                && info.path == Some(path)
        }
    }

    quickcheck! {
        fn prop_open_file_ids_remain_unique(paths: Vec<String>) -> bool {
            let mut api = YvimApi::new();
            for path in &paths {
                api.open_file(path).unwrap();
            }
            if let Some(first) = api.list_buffers().first().cloned() {
                api.close_buffer(first.id).unwrap();
            }
            api.open_file("/extra/extra.txt").unwrap();
            let ids: std::collections::HashSet<_> =
                api.list_buffers().iter().map(|b| b.id).collect();
            ids.len() == api.list_buffers().len()
        }
    }

    quickcheck! {
        fn prop_send_keys_nonempty(keys: String) -> TestResult {
            if keys.is_empty() {
                return TestResult::discard();
            }
            let mut api = YvimApi::new();
            let result = api.send_keys(&keys);
            TestResult::from_bool(
                result.is_ok()
                    && api.keys_sent().len() == 1
                    && api.keys_sent()[0] == keys,
            )
        }
    }

    quickcheck! {
        fn prop_execute_command_nonempty(cmd: String) -> TestResult {
            let trimmed = cmd.trim();
            if trimmed.is_empty() {
                return TestResult::discard();
            }
            let mut api = YvimApi::new();
            let result = api.execute_command(&cmd);
            TestResult::from_bool(
                result.is_ok()
                    && result.unwrap()["status"].is_string()
                    && api.commands_executed() == &[trimmed],
            )
        }
    }

    quickcheck! {
        fn prop_buffer_info_serde_roundtrip(
            id: u64,
            path: Option<String>,
            name: String,
            modified: bool,
            line: usize,
            col: usize
        ) -> bool {
            let info = BufferInfo {
                id,
                path: path.clone(),
                name: name.clone(),
                modified,
                line,
                col,
            };
            let json = serde_json::to_string(&info).unwrap();
            let back: BufferInfo = serde_json::from_str(&json).unwrap();
            back == info
        }
    }

    quickcheck! {
        fn prop_switch_buffer_roundtrip(paths: (String, String)) -> bool {
            let mut api = YvimApi::new();
            let first = api.open_file(&paths.0).unwrap();
            api.open_file(&paths.1).unwrap();
            api.switch_buffer(first.id).unwrap();
            api.get_current_buffer().unwrap().id == first.id
        }
    }
}
