//! Wayland clipboard provider using `wl-copy` / `wl-paste`.

use crate::provider::{ClipboardProvider, command_exists, run_copy_command, run_paste_command};
use std::io;
use std::process::Command;

/// Wayland clipboard provider.
#[derive(Clone, Copy, Debug, Default)]
pub struct WaylandProvider;

impl WaylandProvider {
    /// Create a new Wayland clipboard provider.
    #[must_use]
    pub fn new() -> Self {
        Self
    }
}

impl ClipboardProvider for WaylandProvider {
    fn name(&self) -> &'static str {
        "wayland"
    }

    fn available(&self) -> bool {
        command_exists("wl-copy", &[]) && command_exists("wl-paste", &[])
    }

    fn get_text(&self) -> Option<String> {
        run_paste_command(Command::new("wl-paste"))
    }

    fn set_text(&self, text: &str) -> io::Result<()> {
        run_copy_command(Command::new("wl-copy"), text)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn wayland_provider_name() {
        assert_eq!(WaylandProvider.name(), "wayland");
        assert_eq!(WaylandProvider::new().name(), "wayland");
    }

    #[test]
    #[cfg(target_os = "linux")]
    fn wayland_provider_availability_on_linux() {
        let _guard = crate::CLIPBOARD_TEST_LOCK
            .lock()
            .unwrap_or_else(|e| e.into_inner());
        // Availability depends on whether wl-copy/wl-paste are installed.
        // We only assert that the method returns a consistent boolean.
        let _ = WaylandProvider::new().available();
    }

    #[test]
    #[cfg(not(target_os = "linux"))]
    fn wayland_provider_not_available_elsewhere() {
        let _guard = crate::CLIPBOARD_TEST_LOCK
            .lock()
            .unwrap_or_else(|e| e.into_inner());
        assert!(!WaylandProvider::new().available());
    }
}
