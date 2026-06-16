//! macOS clipboard provider using `pbcopy` / `pbpaste`.

use crate::provider::{ClipboardProvider, command_exists, run_copy_command, run_paste_command};
use std::io;
use std::process::Command;

/// macOS clipboard provider.
#[derive(Clone, Copy, Debug, Default)]
pub struct MacOsProvider;

impl MacOsProvider {
    /// Create a new macOS clipboard provider.
    #[must_use]
    pub fn new() -> Self {
        Self
    }
}

impl ClipboardProvider for MacOsProvider {
    fn name(&self) -> &'static str {
        "macos"
    }

    fn available(&self) -> bool {
        command_exists("pbpaste", &[]) && command_exists("pbcopy", &[])
    }

    fn get_text(&self) -> Option<String> {
        run_paste_command(Command::new("pbpaste"))
    }

    fn set_text(&self, text: &str) -> io::Result<()> {
        run_copy_command(Command::new("pbcopy"), text)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn macos_provider_name() {
        assert_eq!(MacOsProvider.name(), "macos");
        assert_eq!(MacOsProvider::new().name(), "macos");
    }

    #[test]
    #[cfg(target_os = "macos")]
    fn macos_provider_available_on_macos() {
        let _guard = crate::CLIPBOARD_TEST_LOCK
            .lock()
            .unwrap_or_else(|e| e.into_inner());
        assert!(MacOsProvider::new().available());
    }

    #[test]
    #[cfg(not(target_os = "macos"))]
    fn macos_provider_not_available_elsewhere() {
        assert!(!MacOsProvider::new().available());
    }
}
