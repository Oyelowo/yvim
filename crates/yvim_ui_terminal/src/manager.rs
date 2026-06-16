//! Terminal manager that owns [`TerminalEmulator`] instances.

use std::collections::HashMap;

use crate::emulator::{TerminalEmulator, TerminalError};
use crate::process::ProcessHandle;

/// Manager for terminal emulator instances.
pub struct TerminalManager {
    terminals: HashMap<u64, TerminalEmulator>,
    next_id: u64,
    default_shell: String,
}

impl Default for TerminalManager {
    fn default() -> Self {
        Self::new()
    }
}

impl TerminalManager {
    /// Create a new terminal manager using `$SHELL` or `/bin/sh` as default.
    #[must_use]
    pub fn new() -> Self {
        let shell = std::env::var("SHELL").unwrap_or_else(|_| "/bin/sh".to_string());
        Self {
            terminals: HashMap::new(),
            next_id: 1,
            default_shell: shell,
        }
    }

    /// Create a new terminal emulator without spawning a process.
    #[must_use]
    pub fn create(
        &mut self,
        cwd: impl Into<std::path::PathBuf>,
        width: usize,
        height: usize,
    ) -> u64 {
        let id = self.next_id;
        self.next_id += 1;
        let term = TerminalEmulator::new(id, self.default_shell.clone(), cwd, width, height);
        self.terminals.insert(id, term);
        id
    }

    /// Create a terminal and spawn its shell process.
    ///
    /// # Errors
    ///
    /// Returns an error if the process fails to spawn.
    pub async fn create_and_spawn(
        &mut self,
        cwd: impl Into<std::path::PathBuf>,
        width: usize,
        height: usize,
    ) -> Result<u64, TerminalError> {
        let id = self.next_id;
        self.next_id += 1;
        let mut term = TerminalEmulator::new(id, self.default_shell.clone(), cwd, width, height);
        term.spawn().await?;
        self.terminals.insert(id, term);
        Ok(id)
    }

    /// Attach an existing process handle to a terminal by ID.
    ///
    /// Returns `true` if the terminal existed and the process was attached.
    pub fn attach_process(&mut self, id: u64, process: Box<dyn ProcessHandle>) -> bool {
        if let Some(term) = self.terminals.get_mut(&id) {
            term.attach_process(process);
            true
        } else {
            false
        }
    }

    /// Attach a real [`yvim_process::Process`] to a terminal by ID.
    ///
    /// Returns `true` if the terminal existed and the process was attached.
    pub fn attach_yvim_process(&mut self, id: u64, process: yvim_process::Process) -> bool {
        if let Some(term) = self.terminals.get_mut(&id) {
            term.attach_yvim_process(process);
            true
        } else {
            false
        }
    }

    /// Get a reference to a terminal by ID.
    #[must_use]
    pub fn get(&self, id: u64) -> Option<&TerminalEmulator> {
        self.terminals.get(&id)
    }

    /// Get a mutable reference to a terminal by ID.
    #[must_use]
    pub fn get_mut(&mut self, id: u64) -> Option<&mut TerminalEmulator> {
        self.terminals.get_mut(&id)
    }

    /// Close a terminal by ID, returning it if it existed.
    pub fn close(&mut self, id: u64) -> Option<TerminalEmulator> {
        self.terminals.remove(&id)
    }

    /// List all terminal IDs.
    #[must_use]
    pub fn list(&self) -> Vec<u64> {
        let mut ids: Vec<_> = self.terminals.keys().copied().collect();
        ids.sort();
        ids
    }

    /// Send raw input bytes to the process attached to the given terminal.
    ///
    /// # Errors
    ///
    /// Returns an error if the terminal does not exist or has no process/stdin.
    pub fn send_input(&self, id: u64, data: &[u8]) -> Result<(), TerminalError> {
        let term = self.terminals.get(&id).ok_or(TerminalError::NoProcess)?;
        term.send_input(data)
    }

    /// Resize a terminal and its attached PTY.
    pub fn resize(&mut self, id: u64, width: usize, height: usize) -> bool {
        if let Some(term) = self.terminals.get_mut(&id) {
            term.resize(width, height);
            true
        } else {
            false
        }
    }

    /// Read all currently available stdout from the process attached to a terminal.
    #[must_use]
    pub fn read_stdout(&mut self, id: u64) -> Vec<String> {
        self.terminals
            .get_mut(&id)
            .map(|t| t.read_stdout())
            .unwrap_or_default()
    }

    /// Read all currently available stderr from the process attached to a terminal.
    #[must_use]
    pub fn read_stderr(&mut self, id: u64) -> Vec<String> {
        self.terminals
            .get_mut(&id)
            .map(|t| t.read_stderr())
            .unwrap_or_default()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_manager_create_and_list() {
        let mut mgr = TerminalManager::new();
        let id = mgr.create("/tmp", 80, 24);
        assert_eq!(mgr.list(), vec![id]);
        assert!(mgr.get(id).is_some());
    }

    #[test]
    fn test_manager_send_input_no_process() {
        let mut mgr = TerminalManager::new();
        let id = mgr.create("/tmp", 80, 24);
        assert!(matches!(
            mgr.send_input(id, b"hello"),
            Err(TerminalError::NoProcess)
        ));
    }

    #[test]
    fn test_manager_close() {
        let mut mgr = TerminalManager::new();
        let id = mgr.create("/tmp", 80, 24);
        assert!(mgr.close(id).is_some());
        assert!(mgr.close(id).is_none());
    }

    #[test]
    fn test_manager_create_unique_ids() {
        let mut mgr = TerminalManager::new();
        let id1 = mgr.create("/tmp", 80, 24);
        let id2 = mgr.create("/tmp", 80, 24);
        assert_ne!(id1, id2);
        assert_eq!(mgr.list(), vec![id1, id2]);
    }

    #[test]
    fn test_manager_get_missing() {
        let mut mgr = TerminalManager::new();
        assert!(mgr.get(999).is_none());
        assert!(mgr.get_mut(999).is_none());
    }

    #[test]
    fn test_manager_read_stdout_stderr_missing() {
        let mut mgr = TerminalManager::new();
        assert!(mgr.read_stdout(999).is_empty());
        assert!(mgr.read_stderr(999).is_empty());
    }

    #[test]
    fn test_manager_attach_process_missing_returns_false() {
        let mut mgr = TerminalManager::new();
        let mock = crate::process::MockProcess::new();
        assert!(!mgr.attach_process(999, Box::new(mock)));
    }

    #[test]
    fn test_manager_send_input_missing_terminal() {
        let mgr = TerminalManager::new();
        assert!(matches!(
            mgr.send_input(999, b"x"),
            Err(TerminalError::NoProcess)
        ));
    }

    #[test]
    fn test_manager_attach_process_and_send_input() {
        let mut mgr = TerminalManager::new();
        let id = mgr.create("/tmp", 80, 24);
        let mock = crate::process::MockProcess::new();
        mgr.attach_process(id, Box::new(mock.clone()));
        mgr.send_input(id, b"hi").unwrap();
        assert_eq!(mock.written_input(), b"hi");
    }

    #[test]
    fn test_manager_close_removes_terminal() {
        let mut mgr = TerminalManager::new();
        let id = mgr.create("/tmp", 80, 24);
        assert!(mgr.close(id).is_some());
        assert!(mgr.get(id).is_none());
        assert!(mgr.list().is_empty());
    }
}
