//! Session manager: coordinates snapshot/restore of editor state.

use yvim_buffer::Buffer;
use yvim_ui::UIManager;
use yvim_vim_jumplist::JumplistManager;
use yvim_vim_marks::MarkManager;
use yvim_vim_registers::RegisterManager;

use crate::error::Result;
use crate::jumplist::JumplistState;
use crate::mark::collect_marks;
use crate::register::collect_registers;
use crate::state::SessionState;
use crate::storage::SessionStorage;
use crate::window::TabpageState;

/// Coordinates saving and restoring editor sessions from the editor's actual
/// state objects.
#[derive(Debug, Clone)]
pub struct SessionManager {
    storage: SessionStorage,
}

impl SessionManager {
    /// Create a new manager with the given storage backend.
    #[must_use]
    pub fn new(storage: SessionStorage) -> Self {
        Self { storage }
    }

    /// Return a reference to the underlying storage.
    #[must_use]
    pub fn storage(&self) -> &SessionStorage {
        &self.storage
    }

    /// Take a snapshot of the editor's current state.
    #[allow(clippy::too_many_arguments)]
    pub fn snapshot(
        &self,
        buffers: &[Buffer],
        ui: &UIManager,
        registers: &RegisterManager,
        marks: &MarkManager,
        jumplists: &JumplistManager,
        current_directory: impl Into<String>,
    ) -> SessionState {
        let mut state = SessionState::new(current_directory);
        state.current_tab = ui.current_tab;
        state.buffers = buffers
            .iter()
            .map(crate::buffer::BufferState::from)
            .collect();
        state.tabpages = ui.tabpages.iter().map(TabpageState::from).collect();
        state.registers = collect_registers(registers);
        state.marks = collect_marks(marks, &buffer_ids(buffers));
        state.jumplists = collect_jumplists(jumplists, ui);
        state
    }

    /// Restore editor state from a saved session.
    pub fn restore(
        &self,
        state: &SessionState,
        buffers: &mut Vec<Buffer>,
        ui: &mut UIManager,
        registers: &mut RegisterManager,
        marks: &mut MarkManager,
        jumplists: &mut JumplistManager,
    ) -> Result<()> {
        state.validate()?;
        restore_buffers(state, buffers);
        restore_tabpages(state, ui);
        restore_registers(state, registers);
        restore_marks(state, marks);
        restore_jumplists(state, jumplists);
        Ok(())
    }

    /// Save the current editor state under `name`.
    #[allow(clippy::too_many_arguments)]
    pub fn save_session(
        &self,
        name: &str,
        buffers: &[Buffer],
        ui: &UIManager,
        registers: &RegisterManager,
        marks: &MarkManager,
        jumplists: &JumplistManager,
        current_directory: impl Into<String>,
    ) -> Result<()> {
        let state = self.snapshot(buffers, ui, registers, marks, jumplists, current_directory);
        self.storage.save(name, &state)
    }

    /// Load the session named `name` and restore it into the editor.
    pub fn load_session(
        &self,
        name: &str,
        buffers: &mut Vec<Buffer>,
        ui: &mut UIManager,
        registers: &mut RegisterManager,
        marks: &mut MarkManager,
        jumplists: &mut JumplistManager,
    ) -> Result<()> {
        let state = self.storage.load(name)?;
        self.restore(&state, buffers, ui, registers, marks, jumplists)
    }

    /// Save the current editor state to the automatic session slot.
    #[allow(clippy::too_many_arguments)]
    pub fn auto_save(
        &self,
        buffers: &[Buffer],
        ui: &UIManager,
        registers: &RegisterManager,
        marks: &MarkManager,
        jumplists: &JumplistManager,
        current_directory: impl Into<String>,
    ) -> Result<()> {
        let state = self.snapshot(buffers, ui, registers, marks, jumplists, current_directory);
        self.storage.auto_save(&state)
    }

    /// Restore the editor state from the automatic session slot.
    pub fn auto_restore(
        &self,
        buffers: &mut Vec<Buffer>,
        ui: &mut UIManager,
        registers: &mut RegisterManager,
        marks: &mut MarkManager,
        jumplists: &mut JumplistManager,
    ) -> Result<()> {
        let state = self.storage.auto_restore()?;
        self.restore(&state, buffers, ui, registers, marks, jumplists)
    }
}

fn buffer_ids(buffers: &[Buffer]) -> Vec<u64> {
    buffers.iter().map(|b| b.id).collect()
}

fn collect_jumplists(manager: &JumplistManager, ui: &UIManager) -> Vec<JumplistState> {
    let mut lists = Vec::new();
    for tab in &ui.tabpages {
        for window_id in tab.windows.keys() {
            if let Some(list) = manager.get(window_id.0) {
                lists.push(JumplistState::new(window_id.0, list));
            }
        }
    }
    lists
}

fn restore_buffers(state: &SessionState, buffers: &mut Vec<Buffer>) {
    buffers.clear();
    for buf_state in &state.buffers {
        let mut buf = Buffer::new(buf_state.id);
        buf_state.apply_to(&mut buf);
        buffers.push(buf);
    }
}

fn restore_tabpages(state: &SessionState, ui: &mut UIManager) {
    ui.tabpages.clear();
    for tab_state in &state.tabpages {
        ui.tabpages.push(tab_state.create_tabpage());
    }
    ui.current_tab = state.current_tab.min(ui.tabpages.len().saturating_sub(1));
    let next_id = ui.tabpages.iter().map(|t| t.id.0).max().unwrap_or(0) + 1;
    ui.set_next_tab_id(next_id);
}

fn restore_registers(state: &SessionState, registers: &mut RegisterManager) {
    registers.clear();
    for reg_state in &state.registers {
        reg_state.apply_to(registers);
    }
}

fn restore_marks(state: &SessionState, marks: &mut MarkManager) {
    let globals: Vec<char> = marks
        .list_global()
        .into_iter()
        .map(|(name, _)| name)
        .collect();
    for name in globals {
        marks.remove(name, 0);
    }
    for buf_state in &state.buffers {
        marks.remove_buffer(buf_state.id);
    }
    for mark_state in &state.marks {
        mark_state.apply_to(marks);
    }
}

fn restore_jumplists(state: &SessionState, jumplists: &mut JumplistManager) {
    jumplists.clear();
    for jump_state in &state.jumplists {
        jump_state.apply_to(jumplists);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::error::Error;

    fn setup_editor() -> (
        Vec<Buffer>,
        UIManager,
        RegisterManager,
        MarkManager,
        JumplistManager,
    ) {
        let mut buffers = Vec::new();
        let mut buf1 = Buffer::new(1);
        buf1.set_text("hello world\nsecond line");
        buf1.set_path("/tmp/test.txt");
        buffers.push(buf1);

        let mut ui = UIManager::new();
        ui.current_tab_mut()
            .split(yvim_ui::SplitDirection::Horizontal, 0.5);
        ui.new_tab(80, 24);

        let mut registers = RegisterManager::new();
        registers.set(
            'a',
            yvim_vim_registers::RegisterContent::from_str(
                "register content",
                yvim_vim_registers::RegisterType::Charwise,
            ),
        );

        let mut marks = MarkManager::new();
        marks.set('A', 1, 2, 3).unwrap();
        marks.set('b', 1, 4, 5).unwrap();

        let mut jumplists = JumplistManager::new();
        let list = jumplists.get_or_create(1);
        list.push(yvim_vim_jumplist::Jump {
            buffer_id: 1,
            line: 1,
            col: 0,
        });

        (buffers, ui, registers, marks, jumplists)
    }

    #[test]
    fn test_snapshot_roundtrip() {
        let (buffers, ui, registers, marks, jumplists) = setup_editor();
        let tmp = tempfile::TempDir::new().unwrap();
        let storage = SessionStorage::with_dir(tmp.path());
        let manager = SessionManager::new(storage);

        let state = manager.snapshot(&buffers, &ui, &registers, &marks, &jumplists, "/tmp");
        assert_eq!(state.buffers.len(), 1);
        assert_eq!(state.buffers[0].text, "hello world\nsecond line");
        assert_eq!(state.tabpages.len(), 2);
        assert!(!state.registers.is_empty());
        assert!(!state.marks.is_empty());
        assert!(!state.jumplists.is_empty());

        let (
            mut restored_buffers,
            mut restored_ui,
            mut restored_registers,
            mut restored_marks,
            mut restored_jumplists,
        ) = setup_empty();
        manager
            .restore(
                &state,
                &mut restored_buffers,
                &mut restored_ui,
                &mut restored_registers,
                &mut restored_marks,
                &mut restored_jumplists,
            )
            .unwrap();

        assert_eq!(restored_buffers.len(), 1);
        assert_eq!(restored_buffers[0].to_text(), "hello world\nsecond line");
        assert_eq!(restored_ui.tabpages.len(), 2);
        assert_eq!(restored_ui.current_tab, ui.current_tab);
        assert_eq!(
            restored_registers.get('a').unwrap().to_text(),
            "register content"
        );
        assert!(restored_marks.get('A', 1).is_some());
        assert!(restored_marks.get('b', 1).is_some());
        assert_eq!(restored_jumplists.get(1).unwrap().len(), 1);
    }

    #[test]
    fn test_save_and_load_session() {
        let (buffers, ui, registers, marks, jumplists) = setup_editor();
        let tmp = tempfile::TempDir::new().unwrap();
        let storage = SessionStorage::with_dir(tmp.path());
        let manager = SessionManager::new(storage);

        manager
            .save_session(
                "work",
                &buffers,
                &ui,
                &registers,
                &marks,
                &jumplists,
                "/work/dir",
            )
            .unwrap();

        let (
            mut restored_buffers,
            mut restored_ui,
            mut restored_registers,
            mut restored_marks,
            mut restored_jumplists,
        ) = setup_empty();
        manager
            .load_session(
                "work",
                &mut restored_buffers,
                &mut restored_ui,
                &mut restored_registers,
                &mut restored_marks,
                &mut restored_jumplists,
            )
            .unwrap();

        assert_eq!(restored_buffers[0].to_text(), "hello world\nsecond line");
        assert_eq!(restored_ui.tabpages.len(), 2);
    }

    #[test]
    fn test_partial_restore() {
        let mut state = SessionState::new("/partial");
        let mut buf = Buffer::new(5);
        buf.set_text("only buffer");
        state.buffers.push((&buf).into());
        state.tabpages.clear();
        state.registers.clear();
        state.marks.clear();
        state.jumplists.clear();

        let (
            mut restored_buffers,
            mut restored_ui,
            mut restored_registers,
            mut restored_marks,
            mut restored_jumplists,
        ) = setup_editor();

        let tmp = tempfile::TempDir::new().unwrap();
        let manager = SessionManager::new(SessionStorage::with_dir(tmp.path()));
        manager
            .restore(
                &state,
                &mut restored_buffers,
                &mut restored_ui,
                &mut restored_registers,
                &mut restored_marks,
                &mut restored_jumplists,
            )
            .unwrap();

        assert_eq!(restored_buffers.len(), 1);
        assert_eq!(restored_buffers[0].to_text(), "only buffer");
        assert_eq!(restored_buffers[0].id, 5);
        assert!(restored_ui.tabpages.is_empty());
        assert!(restored_registers.get_unnamed().is_empty());
        assert!(restored_marks.list_global().is_empty());
        assert!(restored_jumplists.get(1).is_none());
    }

    #[test]
    fn test_multiple_sessions() {
        let (buffers, ui, registers, marks, jumplists) = setup_editor();
        let tmp = tempfile::TempDir::new().unwrap();
        let storage = SessionStorage::with_dir(tmp.path());
        let manager = SessionManager::new(storage);

        manager
            .save_session("one", &buffers, &ui, &registers, &marks, &jumplists, "/one")
            .unwrap();

        let mut state_two = manager.snapshot(&buffers, &ui, &registers, &marks, &jumplists, "/two");
        state_two.buffers[0].text = "second session text".to_string();
        manager.storage().save("two", &state_two).unwrap();

        let list = manager.storage().list().unwrap();
        assert_eq!(list, vec!["one", "two"]);

        let loaded_one = manager.storage().load("one").unwrap();
        assert_eq!(loaded_one.current_directory, "/one");
        assert_eq!(loaded_one.buffers[0].text, "hello world\nsecond line");

        let loaded_two = manager.storage().load("two").unwrap();
        assert_eq!(loaded_two.current_directory, "/two");
        assert_eq!(loaded_two.buffers[0].text, "second session text");
    }

    #[test]
    fn test_restore_rejects_invalid_version() {
        let mut state = SessionState::new("/tmp");
        state.version = 999;
        let (mut buffers, mut ui, mut registers, mut marks, mut jumplists) = setup_empty();
        let tmp = tempfile::TempDir::new().unwrap();
        let manager = SessionManager::new(SessionStorage::with_dir(tmp.path()));
        assert!(
            manager
                .restore(
                    &state,
                    &mut buffers,
                    &mut ui,
                    &mut registers,
                    &mut marks,
                    &mut jumplists,
                )
                .is_err()
        );
    }

    #[test]
    fn test_snapshot_empty_editor() {
        let buffers: Vec<Buffer> = Vec::new();
        let ui = UIManager::new();
        let registers = RegisterManager::new();
        let marks = MarkManager::new();
        let jumplists = JumplistManager::new();

        let tmp = tempfile::TempDir::new().unwrap();
        let storage = SessionStorage::with_dir(tmp.path());
        let manager = SessionManager::new(storage);

        let state = manager.snapshot(&buffers, &ui, &registers, &marks, &jumplists, "/empty");
        assert_eq!(state.current_directory, "/empty");
        assert!(state.buffers.is_empty());
        assert!(!state.tabpages.is_empty()); // UIManager::new creates one tabpage
        // Empty registers are still collected (unnamed, small-delete, 0-9, and specials).
        assert_eq!(state.registers.len(), 20);
        assert!(state.registers.iter().all(|r| r.content.is_empty()));
        assert!(state.marks.is_empty());
        assert!(state.jumplists.is_empty());
    }

    #[test]
    fn test_restore_clamps_current_tab() {
        let mut state = SessionState::new("/tmp");
        state.current_tab = 100;

        let (mut buffers, mut ui, mut registers, mut marks, mut jumplists) = setup_empty();
        let tmp = tempfile::TempDir::new().unwrap();
        let manager = SessionManager::new(SessionStorage::with_dir(tmp.path()));
        manager
            .restore(
                &state,
                &mut buffers,
                &mut ui,
                &mut registers,
                &mut marks,
                &mut jumplists,
            )
            .unwrap();

        assert_eq!(ui.current_tab, 0);
    }

    #[test]
    fn test_restore_preserves_next_tab_id() {
        let mut state = SessionState::new("/tmp");
        let tab = yvim_ui::Tabpage::new(yvim_ui::TabpageId(42), 80, 24);
        state.tabpages.push((&tab).into());

        let (mut buffers, mut ui, mut registers, mut marks, mut jumplists) = setup_empty();
        let tmp = tempfile::TempDir::new().unwrap();
        let manager = SessionManager::new(SessionStorage::with_dir(tmp.path()));
        manager
            .restore(
                &state,
                &mut buffers,
                &mut ui,
                &mut registers,
                &mut marks,
                &mut jumplists,
            )
            .unwrap();

        // The restored tab keeps id 42; the next created tab must not collide.
        ui.new_tab(80, 24);
        let ids: Vec<u64> = ui.tabpages.iter().map(|t| t.id.0).collect();
        assert!(ids.contains(&42));
        assert!(ids.iter().any(|&id| id > 42));
    }

    #[test]
    fn test_auto_save_and_restore_roundtrip() {
        let (buffers, ui, registers, marks, jumplists) = setup_editor();
        let tmp = tempfile::TempDir::new().unwrap();
        let manager = SessionManager::new(SessionStorage::with_dir(tmp.path()));

        manager
            .auto_save(&buffers, &ui, &registers, &marks, &jumplists, "/auto")
            .unwrap();

        let (
            mut restored_buffers,
            mut restored_ui,
            mut restored_registers,
            mut restored_marks,
            mut restored_jumplists,
        ) = setup_empty();
        manager
            .auto_restore(
                &mut restored_buffers,
                &mut restored_ui,
                &mut restored_registers,
                &mut restored_marks,
                &mut restored_jumplists,
            )
            .unwrap();

        assert_eq!(restored_buffers.len(), 1);
        assert_eq!(restored_ui.tabpages.len(), 2);
    }

    #[test]
    fn test_load_session_not_found() {
        let (mut buffers, mut ui, mut registers, mut marks, mut jumplists) = setup_empty();
        let tmp = tempfile::TempDir::new().unwrap();
        let manager = SessionManager::new(SessionStorage::with_dir(tmp.path()));

        assert!(matches!(
            manager.load_session(
                "missing",
                &mut buffers,
                &mut ui,
                &mut registers,
                &mut marks,
                &mut jumplists
            ),
            Err(Error::SessionNotFound(_))
        ));
    }

    fn setup_empty() -> (
        Vec<Buffer>,
        UIManager,
        RegisterManager,
        MarkManager,
        JumplistManager,
    ) {
        (
            Vec::new(),
            UIManager::new(),
            RegisterManager::new(),
            MarkManager::new(),
            JumplistManager::new(),
        )
    }
}
