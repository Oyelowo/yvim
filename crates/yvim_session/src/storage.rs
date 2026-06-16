//! Session file storage: read/write JSON to `~/.local/share/yvim/sessions/`.

use std::path::{Path, PathBuf};

use crate::error::{Error, Result};
use crate::state::SessionState;

/// Manages session persistence on disk.
#[derive(Debug, Clone)]
pub struct SessionStorage {
    sessions_dir: PathBuf,
}

impl Default for SessionStorage {
    fn default() -> Self {
        Self::new().unwrap_or_else(|_| Self {
            sessions_dir: PathBuf::from("."),
        })
    }
}

impl SessionStorage {
    /// Create a new storage using the default sessions directory.
    ///
    /// The default directory is `$HOME/.local/share/yvim/sessions` on Unix
    /// and falls back to the user's data directory on other platforms.
    ///
    /// # Errors
    ///
    /// Returns [`Error::NoDataDir`] if the data directory cannot be determined.
    pub fn new() -> Result<Self> {
        let data_dir = data_dir().ok_or(Error::NoDataDir)?;
        let sessions_dir = data_dir.join("yvim").join("sessions");
        Ok(Self { sessions_dir })
    }

    /// Create storage with an explicit sessions directory.
    #[must_use]
    pub fn with_dir(path: impl AsRef<Path>) -> Self {
        Self {
            sessions_dir: path.as_ref().to_path_buf(),
        }
    }

    /// Ensure the sessions directory exists.
    ///
    /// # Errors
    ///
    /// Returns [`Error::Io`] if the directory cannot be created.
    pub fn ensure_dir(&self) -> Result<()> {
        std::fs::create_dir_all(&self.sessions_dir).map_err(|e| Error::Io {
            path: self.sessions_dir.clone(),
            source: e,
        })
    }

    /// Return the path for a named session file.
    #[must_use]
    pub fn session_path(&self, name: &str) -> PathBuf {
        self.sessions_dir.join(format!("{name}.json"))
    }

    /// Save a session state to disk atomically.
    ///
    /// # Errors
    ///
    /// Returns [`Error::InvalidName`] if the name is empty or contains path separators.
    /// Returns [`Error::Io`] or [`Error::Json`] on write failure.
    pub fn save(&self, name: &str, state: &SessionState) -> Result<()> {
        validate_name(name)?;
        self.ensure_dir()?;
        let path = self.session_path(name);
        let tmp = path.with_extension("json.tmp");
        let json = serde_json::to_string_pretty(state)?;
        std::fs::write(&tmp, json).map_err(|e| Error::Io {
            path: tmp.clone(),
            source: e,
        })?;
        std::fs::rename(&tmp, &path).map_err(|e| Error::Io { path, source: e })?;
        Ok(())
    }

    /// Load a session state from disk.
    ///
    /// # Errors
    ///
    /// Returns [`Error::SessionNotFound`] if the file does not exist.
    /// Returns [`Error::Json`] on deserialization failure.
    pub fn load(&self, name: &str) -> Result<SessionState> {
        validate_name(name)?;
        let path = self.session_path(name);
        if !path.is_file() {
            return Err(Error::SessionNotFound(name.into()));
        }
        let json = std::fs::read_to_string(&path).map_err(|e| Error::Io {
            path: path.clone(),
            source: e,
        })?;
        let state: SessionState = serde_json::from_str(&json)?;
        state.validate()?;
        Ok(state)
    }

    /// List all available session names (without `.json` extension).
    ///
    /// # Errors
    ///
    /// Returns [`Error::Io`] if the sessions directory cannot be read.
    pub fn list(&self) -> Result<Vec<String>> {
        if !self.sessions_dir.is_dir() {
            return Ok(Vec::new());
        }
        let mut names = Vec::new();
        for entry in std::fs::read_dir(&self.sessions_dir).map_err(|e| Error::Io {
            path: self.sessions_dir.clone(),
            source: e,
        })? {
            let entry = entry.map_err(|e| Error::Io {
                path: self.sessions_dir.clone(),
                source: e,
            })?;
            let path = entry.path();
            if !path.is_file() {
                continue;
            }
            if path.extension().and_then(|s| s.to_str()) == Some("json")
                && let Some(stem) = path.file_stem().and_then(|s| s.to_str())
                && !stem.starts_with('.')
            {
                names.push(stem.to_string());
            }
        }
        names.sort();
        Ok(names)
    }

    /// Delete a session file.
    ///
    /// # Errors
    ///
    /// Returns [`Error::SessionNotFound`] if the file does not exist.
    /// Returns [`Error::Io`] on deletion failure.
    pub fn delete(&self, name: &str) -> Result<()> {
        validate_name(name)?;
        let path = self.session_path(name);
        if !path.is_file() {
            return Err(Error::SessionNotFound(name.into()));
        }
        std::fs::remove_file(&path).map_err(|e| Error::Io { path, source: e })?;
        Ok(())
    }

    /// Check whether a named session exists on disk.
    #[must_use]
    pub fn exists(&self, name: &str) -> bool {
        self.session_path(name).is_file()
    }

    /// Name used for automatic session save/restore.
    pub const AUTO_SESSION_NAME: &'static str = "auto";

    /// Save a session state to the automatic session slot.
    ///
    /// # Errors
    ///
    /// Returns the same errors as [`Self::save`].
    pub fn auto_save(&self, state: &SessionState) -> Result<()> {
        self.save(Self::AUTO_SESSION_NAME, state)
    }

    /// Load the automatic session state.
    ///
    /// # Errors
    ///
    /// Returns the same errors as [`Self::load`].
    pub fn auto_restore(&self) -> Result<SessionState> {
        self.load(Self::AUTO_SESSION_NAME)
    }

    /// Validate that the automatic session can be restored (exists and has a
    /// supported version).
    ///
    /// # Errors
    ///
    /// Returns [`Error::SessionNotFound`] if no auto session exists.
    /// Returns [`Error::InvalidData`] if the version is unsupported.
    pub fn validate_auto_restore(&self) -> Result<()> {
        self.auto_restore().map(|_| ())
    }
}

fn validate_name(name: &str) -> Result<()> {
    if name.is_empty() {
        return Err(Error::InvalidName("session name is empty".into()));
    }
    if name.contains('/') || name.contains('\\') || name.contains('\0') {
        return Err(Error::InvalidName(format!(
            "session name contains invalid characters: {name}"
        )));
    }
    if name == "." || name == ".." {
        return Err(Error::InvalidName(format!(
            "session name cannot be '{name}'"
        )));
    }
    // Reject hidden-control names such as "..foo" that could be used to escape
    // the sessions directory.
    if name.starts_with('.') {
        return Err(Error::InvalidName(format!(
            "session name cannot start with '.': {name}"
        )));
    }
    Ok(())
}

/// Return the user's data directory.
///
/// On Unix: `$HOME/.local/share`
/// On macOS: `$HOME/Library/Application Support`
/// On Windows: `%LOCALAPPDATA%`
fn data_dir() -> Option<PathBuf> {
    #[cfg(target_os = "macos")]
    {
        dirs_next::data_dir()
    }
    #[cfg(target_os = "windows")]
    {
        std::env::var_os("LOCALAPPDATA").map(PathBuf::from)
    }
    #[cfg(not(any(target_os = "macos", target_os = "windows")))]
    {
        std::env::var_os("HOME").map(|home| {
            let mut path = PathBuf::from(home);
            path.push(".local/share");
            path
        })
    }
}

// Fallback for when dirs_next is not available
#[cfg(target_os = "macos")]
mod dirs_next {
    use std::path::PathBuf;
    pub fn data_dir() -> Option<PathBuf> {
        std::env::var_os("HOME").map(|home| {
            let mut path = PathBuf::from(home);
            path.push("Library/Application Support");
            path
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::state::SessionState;
    use std::fs;
    use tempfile::TempDir;

    #[test]
    fn test_save_and_load() -> Result<()> {
        let tmp = TempDir::new().unwrap();
        let storage = SessionStorage::with_dir(tmp.path());

        let state = SessionState::new("/home/user/project");
        storage.save("test", &state)?;

        assert!(storage.exists("test"));
        let loaded = storage.load("test")?;
        assert_eq!(loaded.current_directory, state.current_directory);
        assert_eq!(loaded.version, state.version);
        Ok(())
    }

    #[test]
    fn test_load_missing() {
        let tmp = TempDir::new().unwrap();
        let storage = SessionStorage::with_dir(tmp.path());
        assert!(matches!(
            storage.load("nonexistent"),
            Err(Error::SessionNotFound(_))
        ));
    }

    #[test]
    fn test_list() -> Result<()> {
        let tmp = TempDir::new().unwrap();
        let storage = SessionStorage::with_dir(tmp.path());

        let state = SessionState::new("/tmp");
        storage.save("alpha", &state)?;
        storage.save("beta", &state)?;

        let list = storage.list()?;
        assert_eq!(list, vec!["alpha", "beta"]);
        Ok(())
    }

    #[test]
    fn test_delete() -> Result<()> {
        let tmp = TempDir::new().unwrap();
        let storage = SessionStorage::with_dir(tmp.path());

        let state = SessionState::new("/tmp");
        storage.save("delete_me", &state)?;
        assert!(storage.exists("delete_me"));

        storage.delete("delete_me")?;
        assert!(!storage.exists("delete_me"));
        Ok(())
    }

    #[test]
    fn test_invalid_name() {
        let tmp = TempDir::new().unwrap();
        let storage = SessionStorage::with_dir(tmp.path());
        let state = SessionState::new("/tmp");

        assert!(storage.save("a/b", &state).is_err());
        assert!(storage.save("", &state).is_err());
        assert!(storage.save(".", &state).is_err());
        assert!(storage.save(".hidden", &state).is_err());
    }

    #[test]
    fn test_save_is_atomic() -> Result<()> {
        let tmp = TempDir::new().unwrap();
        let storage = SessionStorage::with_dir(tmp.path());

        let state = SessionState::new("/tmp");
        storage.save("atomic", &state)?;

        let tmp_file = tmp.path().join("atomic.json.tmp");
        assert!(!tmp_file.exists());
        assert!(storage.exists("atomic"));
        Ok(())
    }

    #[test]
    fn test_session_file_format() -> Result<()> {
        let tmp = TempDir::new().unwrap();
        let storage = SessionStorage::with_dir(tmp.path());

        let state = SessionState::new("/home/user");
        storage.save("my_session", &state)?;

        let path = tmp.path().join("my_session.json");
        assert!(path.is_file());

        let contents = fs::read_to_string(&path).unwrap();
        assert!(contents.contains("\"version\":"));
        assert!(contents.contains("\"current_directory\":"));
        Ok(())
    }

    #[test]
    fn test_list_ignores_non_json() -> Result<()> {
        let tmp = TempDir::new().unwrap();
        let storage = SessionStorage::with_dir(tmp.path());

        fs::write(tmp.path().join("readme.txt"), "hello").unwrap();
        let list = storage.list()?;
        assert!(list.is_empty());
        Ok(())
    }

    #[test]
    fn test_auto_save_and_restore() -> Result<()> {
        let tmp = TempDir::new().unwrap();
        let storage = SessionStorage::with_dir(tmp.path());

        let state = SessionState::new("/auto/project");
        storage.auto_save(&state)?;
        assert!(storage.exists(SessionStorage::AUTO_SESSION_NAME));

        let loaded = storage.auto_restore()?;
        assert_eq!(loaded.current_directory, state.current_directory);
        Ok(())
    }

    #[test]
    fn test_validate_auto_restore() -> Result<()> {
        let tmp = TempDir::new().unwrap();
        let storage = SessionStorage::with_dir(tmp.path());

        assert!(storage.validate_auto_restore().is_err());

        let state = SessionState::new("/auto/project");
        storage.auto_save(&state)?;
        assert!(storage.validate_auto_restore().is_ok());
        Ok(())
    }

    #[test]
    fn test_load_invalid_version() {
        let tmp = TempDir::new().unwrap();
        let storage = SessionStorage::with_dir(tmp.path());

        let path = tmp.path().join("bad_version.json");
        fs::write(
            &path,
            r#"{"version":999,"created_at":"2024-01-01T00:00:00Z","current_directory":"/tmp","current_tab":0,"buffers":[],"tabpages":[],"registers":[],"marks":[],"jumplists":[]}"#,
        )
        .unwrap();

        assert!(matches!(
            storage.load("bad_version"),
            Err(Error::InvalidData(_))
        ));
    }

    #[test]
    fn test_session_path() {
        let tmp = TempDir::new().unwrap();
        let storage = SessionStorage::with_dir(tmp.path());
        assert_eq!(storage.session_path("foo"), tmp.path().join("foo.json"));
    }

    #[test]
    fn test_save_overwrites_existing() -> Result<()> {
        let tmp = TempDir::new().unwrap();
        let storage = SessionStorage::with_dir(tmp.path());

        let mut first = SessionState::new("/first");
        storage.save("session", &first)?;
        first.current_directory = "/second".into();
        storage.save("session", &first)?;

        let loaded = storage.load("session")?;
        assert_eq!(loaded.current_directory, "/second");
        Ok(())
    }

    #[test]
    fn test_delete_missing() {
        let tmp = TempDir::new().unwrap();
        let storage = SessionStorage::with_dir(tmp.path());
        assert!(matches!(
            storage.delete("nonexistent"),
            Err(Error::SessionNotFound(_))
        ));
    }

    #[test]
    fn test_delete_rejects_invalid_name() {
        let tmp = TempDir::new().unwrap();
        let storage = SessionStorage::with_dir(tmp.path());
        assert!(storage.delete("a/b").is_err());
        assert!(storage.delete("").is_err());
    }

    #[test]
    fn test_load_invalid_json() {
        let tmp = TempDir::new().unwrap();
        let storage = SessionStorage::with_dir(tmp.path());
        let path = tmp.path().join("bad.json");
        fs::write(&path, "not json").unwrap();

        assert!(matches!(storage.load("bad"), Err(Error::Json(_))));
    }

    #[test]
    fn test_list_sorts_and_filters() -> Result<()> {
        let tmp = TempDir::new().unwrap();
        let storage = SessionStorage::with_dir(tmp.path());
        let state = SessionState::new("/tmp");

        storage.save("gamma", &state)?;
        storage.save("alpha", &state)?;
        storage.save("beta", &state)?;
        // These should be ignored by list().
        fs::write(tmp.path().join(".hidden.json"), "{}").unwrap();
        fs::write(tmp.path().join("readme.txt"), "hello").unwrap();
        fs::write(tmp.path().join("delta.json.tmp"), "{}").unwrap();
        fs::create_dir(tmp.path().join("epsilon.json")).unwrap();

        let list = storage.list()?;
        assert_eq!(list, vec!["alpha", "beta", "gamma"]);
        Ok(())
    }

    #[test]
    fn test_list_returns_empty_when_dir_missing() {
        let tmp = TempDir::new().unwrap();
        let storage = SessionStorage::with_dir(tmp.path().join("does_not_exist"));
        assert!(storage.list().unwrap().is_empty());
    }

    #[test]
    fn test_exists_false_for_directory_or_missing() -> Result<()> {
        let tmp = TempDir::new().unwrap();
        let storage = SessionStorage::with_dir(tmp.path());

        fs::create_dir(tmp.path().join("dir.json")).unwrap();
        assert!(!storage.exists("dir"));
        assert!(!storage.exists("missing"));

        storage.save("real", &SessionState::new("/tmp"))?;
        assert!(storage.exists("real"));
        Ok(())
    }

    #[test]
    fn test_validate_auto_restore_bad_version() {
        let tmp = TempDir::new().unwrap();
        let storage = SessionStorage::with_dir(tmp.path());

        let path = tmp.path().join("auto.json");
        fs::write(
            &path,
            r#"{"version":999,"created_at":"2024-01-01T00:00:00Z","current_directory":"/tmp","current_tab":0,"buffers":[],"tabpages":[],"registers":[],"marks":[],"jumplists":[]}"#,
        )
        .unwrap();

        assert!(matches!(
            storage.validate_auto_restore(),
            Err(Error::InvalidData(_))
        ));
    }

    #[test]
    fn test_invalid_name_edge_cases() {
        let tmp = TempDir::new().unwrap();
        let storage = SessionStorage::with_dir(tmp.path());
        let state = SessionState::new("/tmp");

        assert!(storage.save("", &state).is_err());
        assert!(storage.save("a/b", &state).is_err());
        assert!(storage.save("a\\b", &state).is_err());
        assert!(storage.save("a\0b", &state).is_err());
        assert!(storage.save(".", &state).is_err());
        assert!(storage.save("..", &state).is_err());
        assert!(storage.save("..foo", &state).is_err());
        assert!(storage.save(".hidden", &state).is_err());
    }

    #[test]
    fn test_validate_name_invariant() {
        fn prop(name: String) -> bool {
            let expected_ok = !name.is_empty()
                && !name.contains('/')
                && !name.contains('\\')
                && !name.contains('\0')
                && name != "."
                && name != ".."
                && !name.starts_with('.');
            matches!(validate_name(&name), Ok(())) == expected_ok
        }
        quickcheck::quickcheck(prop as fn(String) -> bool);
    }
}
