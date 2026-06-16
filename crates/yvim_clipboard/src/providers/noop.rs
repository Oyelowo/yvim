//! No-op clipboard provider used as a fallback.

use crate::provider::ClipboardProvider;
use std::io;

/// No-op clipboard provider.
#[derive(Clone, Copy, Debug, Default)]
pub struct NoopProvider;

impl NoopProvider {
    /// Create a new no-op clipboard provider.
    #[must_use]
    pub fn new() -> Self {
        Self
    }
}

impl ClipboardProvider for NoopProvider {
    fn name(&self) -> &'static str {
        "noop"
    }

    fn available(&self) -> bool {
        true
    }

    fn get_text(&self) -> Option<String> {
        None
    }

    fn set_text(&self, _text: &str) -> io::Result<()> {
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn noop_name_is_noop() {
        assert_eq!(NoopProvider.name(), "noop");
    }

    #[test]
    fn noop_is_always_available() {
        assert!(NoopProvider.available());
        assert!(NoopProvider::new().available());
    }

    #[test]
    fn noop_get_text_returns_none() {
        assert_eq!(NoopProvider.get_text(), None);
    }

    #[test]
    fn noop_set_text_succeeds() {
        assert!(NoopProvider.set_text("").is_ok());
        assert!(NoopProvider.set_text("hello").is_ok());
        assert!(NoopProvider.set_text("unicode 🎉").is_ok());
    }

    #[test]
    fn noop_roundtrip_discards_text() {
        let provider = NoopProvider;
        provider.set_text("anything").unwrap();
        assert_eq!(provider.get_text(), None);
    }

    quickcheck::quickcheck! {
        fn noop_set_any_text(text: String) -> bool {
            NoopProvider.set_text(&text).is_ok()
        }

        fn noop_get_text_always_none(text: String) -> bool {
            NoopProvider.set_text(&text).unwrap();
            NoopProvider.get_text().is_none()
        }
    }
}
