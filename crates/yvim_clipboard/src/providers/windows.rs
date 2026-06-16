//! Windows clipboard provider using PowerShell `Set-Clipboard` / `Get-Clipboard`.

use crate::provider::{ClipboardProvider, command_exists, run_copy_command, run_paste_command};
use std::io;
use std::process::Command;

/// Windows clipboard provider.
#[derive(Clone, Copy, Debug, Default)]
pub struct WindowsProvider;

impl WindowsProvider {
    /// Create a new Windows clipboard provider.
    #[must_use]
    pub fn new() -> Self {
        Self
    }
}

impl ClipboardProvider for WindowsProvider {
    fn name(&self) -> &'static str {
        "windows"
    }

    fn available(&self) -> bool {
        command_exists("powershell.exe", &["-Command", "exit"])
    }

    fn get_text(&self) -> Option<String> {
        let mut cmd = Command::new("powershell.exe");
        cmd.args(["-Command", "Get-Clipboard"]);
        run_paste_command(cmd)
    }

    fn set_text(&self, text: &str) -> io::Result<()> {
        let mut cmd = Command::new("powershell.exe");
        // `[Console]::In | Set-Clipboard` reads the text supplied to the
        // process's stdin and places it on the clipboard. Using `Set-Clipboard`
        // alone does not consume stdin.
        cmd.args(["-Command", "[Console]::In | Set-Clipboard"]);
        run_copy_command(cmd, text)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn windows_provider_name() {
        assert_eq!(WindowsProvider.name(), "windows");
        assert_eq!(WindowsProvider::new().name(), "windows");
    }

    #[test]
    #[cfg(target_os = "windows")]
    fn windows_provider_available_on_windows() {
        let _guard = crate::CLIPBOARD_TEST_LOCK
            .lock()
            .unwrap_or_else(|e| e.into_inner());
        assert!(WindowsProvider::new().available());
    }

    #[test]
    #[cfg(not(target_os = "windows"))]
    fn windows_provider_not_available_elsewhere() {
        let _guard = crate::CLIPBOARD_TEST_LOCK
            .lock()
            .unwrap_or_else(|e| e.into_inner());
        assert!(!WindowsProvider::new().available());
    }
}
