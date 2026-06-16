//! yvim_clipboard — Clipboard access for YVIM.
//!
//! Provides a provider-based clipboard interface. The appropriate provider is
//! selected at runtime based on the target platform and availability of the
//! underlying system commands.

use std::sync::Arc;

mod provider;
mod providers;

pub use provider::ClipboardProvider;
pub use providers::{
    AnyProvider, MacOsProvider, NoopProvider, WaylandProvider, WindowsProvider, X11Provider,
};

#[cfg(test)]
pub(crate) static CLIPBOARD_TEST_LOCK: std::sync::Mutex<()> = std::sync::Mutex::new(());

/// Clipboard handle that delegates to a [`ClipboardProvider`].
#[derive(Clone, Debug)]
pub struct Clipboard {
    provider: Arc<dyn ClipboardProvider>,
}

impl Default for Clipboard {
    fn default() -> Self {
        Self::new()
    }
}

impl Clipboard {
    /// Create a new clipboard handle using the best available provider.
    #[must_use]
    pub fn new() -> Self {
        Self::with_provider(detect_provider())
    }

    /// Create a new clipboard handle using the given provider.
    #[must_use]
    pub fn with_provider<P>(provider: P) -> Self
    where
        P: ClipboardProvider + 'static,
    {
        Self {
            provider: Arc::new(provider),
        }
    }

    /// Return the name of the active provider.
    #[must_use]
    pub fn provider_name(&self) -> &'static str {
        self.provider.name()
    }

    /// Read text from the system clipboard.
    #[must_use]
    pub fn get_text(&self) -> Option<String> {
        self.provider.get_text()
    }

    /// Write text to the system clipboard.
    ///
    /// # Errors
    ///
    /// Returns an error if the provider's copy command cannot be spawned or
    /// exits with a non-zero status.
    pub fn set_text(&self, text: &str) -> std::io::Result<()> {
        self.provider.set_text(text)
    }
}

/// Detect the best available clipboard provider for the current platform.
#[must_use]
pub fn detect_provider() -> AnyProvider {
    #[cfg(target_os = "macos")]
    {
        let provider = MacOsProvider;
        if provider.available() {
            return AnyProvider::MacOs(provider);
        }
    }

    #[cfg(target_os = "linux")]
    {
        let wayland = WaylandProvider;
        if wayland.available() {
            return AnyProvider::Wayland(wayland);
        }

        let x11 = X11Provider;
        if x11.available() {
            return AnyProvider::X11(x11);
        }
    }

    #[cfg(target_os = "windows")]
    {
        let provider = WindowsProvider;
        if provider.available() {
            return AnyProvider::Windows(provider);
        }
    }

    AnyProvider::Noop(NoopProvider)
}

// ---------------------------------------------------------------------------
// Tests
// ---------------------------------------------------------------------------

#[cfg(test)]
mod tests {
    use super::*;

    fn _assert_clipboard_traits()
    where
        Clipboard: Send + Sync + Clone + std::fmt::Debug,
    {
    }

    fn lock() -> std::sync::MutexGuard<'static, ()> {
        CLIPBOARD_TEST_LOCK
            .lock()
            .unwrap_or_else(|e| e.into_inner())
    }

    /// Helper that creates mock `pbcopy`/`pbpaste` commands and returns a
    /// [`Clipboard`] that resolves to the macOS provider against them.
    fn mock_macos_clipboard() -> (Clipboard, mock::MockEnv, mock::PathGuard) {
        let env = mock::MockEnv::new();
        env.script("pbcopy", &format!("cat > {}", env.clipboard_file.display()));
        env.script("pbpaste", &format!("cat {}", env.clipboard_file.display()));
        let path_guard = env.add_to_path();
        let cb = Clipboard::new();
        assert_eq!(cb.provider_name(), "macos");
        (cb, env, path_guard)
    }

    #[test]
    fn test_clipboard_roundtrip() {
        let _guard = lock();
        let (cb, _env, _path_guard) = mock_macos_clipboard();

        let test_text = "yvim_clipboard_test_42";
        cb.set_text(test_text).unwrap();

        let result = cb.get_text();
        assert_eq!(result, Some(test_text.to_string()));
    }

    #[test]
    fn test_clipboard_set_and_get_empty() {
        let _guard = lock();
        let (cb, _env, _path_guard) = mock_macos_clipboard();

        cb.set_text("").unwrap();
        let result = cb.get_text();
        assert_eq!(result, Some("".to_string()));
    }

    #[test]
    fn test_clipboard_set_multiline() {
        let _guard = lock();
        let (cb, _env, _path_guard) = mock_macos_clipboard();

        let text = "line one\nline two\nline three";
        cb.set_text(text).unwrap();
        assert_eq!(cb.get_text(), Some(text.to_string()));
    }

    #[test]
    #[cfg(target_os = "macos")]
    fn test_detect_provider_selects_macos() {
        let _guard = lock();
        let provider = detect_provider();
        assert_eq!(provider.name(), "macos");
    }

    #[test]
    fn test_clipboard_with_noop_provider() {
        let cb = Clipboard::with_provider(NoopProvider);
        assert_eq!(cb.provider_name(), "noop");
        assert_eq!(cb.get_text(), None);
        cb.set_text("ignored").unwrap();
        assert_eq!(cb.get_text(), None);
    }

    #[test]
    fn test_clipboard_default_matches_new() {
        let _guard = lock();
        let from_default = Clipboard::default();
        let from_new = Clipboard::new();
        assert_eq!(from_default.provider_name(), from_new.provider_name());
    }

    #[test]
    fn test_clipboard_clone_shares_state() {
        let cb = Clipboard::with_provider(NoopProvider);
        let cloned = cb.clone();
        assert_eq!(cb.provider_name(), cloned.provider_name());
        assert_eq!(cb.get_text(), cloned.get_text());
    }

    #[test]
    fn test_clipboard_set_unicode_with_noop() {
        let cb = Clipboard::with_provider(NoopProvider);
        assert!(cb.set_text("Hello, 世界! 🎉\nмир").is_ok());
        assert_eq!(cb.get_text(), None);
    }

    #[test]
    fn test_clipboard_set_empty_with_noop() {
        let cb = Clipboard::with_provider(NoopProvider);
        assert!(cb.set_text("").is_ok());
        assert_eq!(cb.get_text(), None);
    }

    #[test]
    #[cfg(target_os = "macos")]
    fn test_clipboard_new_uses_macos_on_macos() {
        let _guard = lock();
        let cb = Clipboard::new();
        assert_eq!(cb.provider_name(), "macos");
    }

    #[test]
    #[cfg(target_os = "linux")]
    fn test_detect_provider_selects_known_provider_on_linux() {
        let provider = detect_provider();
        assert!(
            matches!(
                provider,
                AnyProvider::Wayland(_) | AnyProvider::X11(_) | AnyProvider::Noop(_)
            ),
            "expected wayland, x11, or noop on linux, got {}",
            provider.name()
        );
    }

    #[test]
    #[cfg(target_os = "windows")]
    fn test_detect_provider_selects_windows_on_windows() {
        let provider = detect_provider();
        assert_eq!(provider.name(), "windows");
    }

    #[test]
    #[cfg(not(any(target_os = "macos", target_os = "linux", target_os = "windows")))]
    fn test_detect_provider_falls_back_to_noop() {
        let provider = detect_provider();
        assert_eq!(provider.name(), "noop");
    }

    quickcheck::quickcheck! {
        fn clipboard_noop_set_any_text_get_none(text: String) -> bool {
            let cb = Clipboard::with_provider(NoopProvider);
            cb.set_text(&text).is_ok() && cb.get_text().is_none()
        }
    }

    #[test]
    fn test_macos_provider_with_mock_commands() {
        let _guard = lock();
        let env = mock::MockEnv::new();
        env.script("pbcopy", &format!("cat > {}", env.clipboard_file.display()));
        env.script("pbpaste", &format!("cat {}", env.clipboard_file.display()));
        let _path_guard = env.add_to_path();

        let provider = MacOsProvider;
        assert!(provider.available());
        provider.set_text("hello macos").unwrap();
        assert_eq!(provider.get_text(), Some("hello macos".to_string()));
    }

    #[test]
    fn test_wayland_provider_with_mock_commands() {
        let _guard = lock();
        let env = mock::MockEnv::new();
        env.script(
            "wl-copy",
            &format!("cat > {}", env.clipboard_file.display()),
        );
        env.script("wl-paste", &format!("cat {}", env.clipboard_file.display()));
        let _path_guard = env.add_to_path();

        let provider = WaylandProvider;
        assert!(provider.available());
        provider.set_text("hello wayland").unwrap();
        assert_eq!(provider.get_text(), Some("hello wayland".to_string()));
    }

    #[test]
    fn test_x11_provider_with_mock_commands() {
        let _guard = lock();
        let env = mock::MockEnv::new();
        let body = format!(
            "case \"$*\" in\n  \"-selection clipboard -in\") cat > {} ;;\n  \"-selection clipboard -out\") cat {} ;;\nesac",
            env.clipboard_file.display(),
            env.clipboard_file.display()
        );
        env.script("xclip", &body);
        let _path_guard = env.add_to_path();

        let provider = X11Provider;
        assert!(provider.available());
        provider.set_text("hello x11").unwrap();
        assert_eq!(provider.get_text(), Some("hello x11".to_string()));
    }

    #[test]
    fn test_windows_provider_with_mock_commands() {
        let _guard = lock();
        let env = mock::MockEnv::new();
        let body = format!(
            "case \"$*\" in\n  \"-Command [Console]::In | Set-Clipboard\") cat > {} ;;\n  \"-Command Get-Clipboard\") cat {} ;;\nesac",
            env.clipboard_file.display(),
            env.clipboard_file.display()
        );
        env.script("powershell.exe", &body);
        let _path_guard = env.add_to_path();

        let provider = WindowsProvider;
        assert!(provider.available());
        provider.set_text("hello windows").unwrap();
        assert_eq!(provider.get_text(), Some("hello windows".to_string()));
    }
}

#[cfg(test)]
mod mock {
    use std::env;
    use std::ffi::OsString;
    use std::fs;
    use std::path::PathBuf;

    pub struct MockEnv {
        pub dir: tempfile::TempDir,
        pub clipboard_file: PathBuf,
    }

    impl MockEnv {
        pub fn new() -> Self {
            let dir = tempfile::tempdir().unwrap();
            let clipboard_file = dir.path().join("clipboard.txt");
            Self {
                dir,
                clipboard_file,
            }
        }

        pub fn add_to_path(&self) -> PathGuard {
            let original = env::var_os("PATH");
            let path = original.clone().unwrap_or_default();
            let mut paths = env::split_paths(&path).collect::<Vec<_>>();
            paths.insert(0, self.dir.path().to_path_buf());
            // SAFETY: only used in tests and serialized by `CLIPBOARD_LOCK`.
            unsafe {
                env::set_var("PATH", env::join_paths(paths).unwrap());
            }
            PathGuard { original }
        }

        pub fn script(&self, name: &str, body: &str) {
            let path = self.dir.path().join(name);
            let content = format!("#!/bin/sh\n{}\n", body);
            fs::write(&path, content).unwrap();

            #[cfg(unix)]
            {
                use std::os::unix::fs::PermissionsExt;
                let mut perms = fs::metadata(&path).unwrap().permissions();
                perms.set_mode(0o755);
                fs::set_permissions(&path, perms).unwrap();
            }
        }
    }

    pub struct PathGuard {
        original: Option<OsString>,
    }

    impl Drop for PathGuard {
        fn drop(&mut self) {
            if let Some(original) = self.original.take() {
                // SAFETY: paired with `add_to_path` and serialized by `CLIPBOARD_LOCK`.
                unsafe {
                    env::set_var("PATH", original);
                }
            }
        }
    }
}
