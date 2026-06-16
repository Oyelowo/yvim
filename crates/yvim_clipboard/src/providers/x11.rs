//! X11 clipboard provider using `xclip`.

use crate::provider::{ClipboardProvider, command_exists, run_copy_command, run_paste_command};
use std::io;
use std::process::Command;

/// X11 clipboard provider.
#[derive(Clone, Copy, Debug, Default)]
pub struct X11Provider;

impl X11Provider {
    /// Create a new X11 clipboard provider.
    #[must_use]
    pub fn new() -> Self {
        Self
    }
}

impl ClipboardProvider for X11Provider {
    fn name(&self) -> &'static str {
        "x11"
    }

    fn available(&self) -> bool {
        command_exists("xclip", &[])
    }

    fn get_text(&self) -> Option<String> {
        let mut cmd = Command::new("xclip");
        cmd.args(["-selection", "clipboard", "-out"]);
        run_paste_command(cmd)
    }

    fn set_text(&self, text: &str) -> io::Result<()> {
        let mut cmd = Command::new("xclip");
        cmd.args(["-selection", "clipboard", "-in"]);
        run_copy_command(cmd, text)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn x11_provider_name() {
        assert_eq!(X11Provider.name(), "x11");
        assert_eq!(X11Provider::new().name(), "x11");
    }

    #[test]
    #[cfg(target_os = "linux")]
    fn x11_provider_availability_on_linux() {
        let _guard = crate::CLIPBOARD_TEST_LOCK
            .lock()
            .unwrap_or_else(|e| e.into_inner());
        // Availability depends on whether xclip is installed.
        let _ = X11Provider::new().available();
    }

    #[test]
    #[cfg(not(target_os = "linux"))]
    fn x11_provider_not_available_elsewhere() {
        let _guard = crate::CLIPBOARD_TEST_LOCK
            .lock()
            .unwrap_or_else(|e| e.into_inner());
        assert!(!X11Provider::new().available());
    }
}
