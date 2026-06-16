//! Clipboard provider implementations.

mod macos;
mod noop;
mod wayland;
mod windows;
mod x11;

use crate::provider::ClipboardProvider;
use std::io;

pub use macos::MacOsProvider;
pub use noop::NoopProvider;
pub use wayland::WaylandProvider;
pub use windows::WindowsProvider;
pub use x11::X11Provider;

/// A platform-agnostic clipboard provider enum.
#[derive(Clone, Debug)]
pub enum AnyProvider {
    /// macOS provider.
    MacOs(MacOsProvider),
    /// Wayland provider.
    Wayland(WaylandProvider),
    /// X11 provider.
    X11(X11Provider),
    /// Windows provider.
    Windows(WindowsProvider),
    /// No-op provider.
    Noop(NoopProvider),
}

impl ClipboardProvider for AnyProvider {
    fn name(&self) -> &'static str {
        match self {
            Self::MacOs(p) => p.name(),
            Self::Wayland(p) => p.name(),
            Self::X11(p) => p.name(),
            Self::Windows(p) => p.name(),
            Self::Noop(p) => p.name(),
        }
    }

    fn available(&self) -> bool {
        match self {
            Self::MacOs(p) => p.available(),
            Self::Wayland(p) => p.available(),
            Self::X11(p) => p.available(),
            Self::Windows(p) => p.available(),
            Self::Noop(p) => p.available(),
        }
    }

    fn get_text(&self) -> Option<String> {
        match self {
            Self::MacOs(p) => p.get_text(),
            Self::Wayland(p) => p.get_text(),
            Self::X11(p) => p.get_text(),
            Self::Windows(p) => p.get_text(),
            Self::Noop(p) => p.get_text(),
        }
    }

    fn set_text(&self, text: &str) -> io::Result<()> {
        match self {
            Self::MacOs(p) => p.set_text(text),
            Self::Wayland(p) => p.set_text(text),
            Self::X11(p) => p.set_text(text),
            Self::Windows(p) => p.set_text(text),
            Self::Noop(p) => p.set_text(text),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn _assert_traits()
    where
        AnyProvider: Send + Sync + Clone + std::fmt::Debug,
    {
    }

    #[test]
    fn any_provider_name_dispatch() {
        assert_eq!(AnyProvider::MacOs(MacOsProvider).name(), "macos");
        assert_eq!(AnyProvider::Wayland(WaylandProvider).name(), "wayland");
        assert_eq!(AnyProvider::X11(X11Provider).name(), "x11");
        assert_eq!(AnyProvider::Windows(WindowsProvider).name(), "windows");
        assert_eq!(AnyProvider::Noop(NoopProvider).name(), "noop");
    }

    #[test]
    fn any_provider_noop_behavior() {
        let provider = AnyProvider::Noop(NoopProvider);
        assert!(provider.available());
        assert_eq!(provider.get_text(), None);
        assert!(provider.set_text("anything").is_ok());
        assert_eq!(provider.get_text(), None);
    }

    quickcheck::quickcheck! {
        fn any_provider_noop_set_then_get_is_none(text: String) -> bool {
            let provider = AnyProvider::Noop(NoopProvider);
            provider.set_text(&text).unwrap();
            provider.get_text().is_none()
        }
    }
}
