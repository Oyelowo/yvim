use super::*;
use crate::types::RegisterType;
use std::sync::{Arc, Mutex};
use yvim_clipboard::{Clipboard, ClipboardProvider};

#[test]
fn test_unnamed_register() {
    let mut rm = RegisterManager::new();
    let content = RegisterContent::from_str("hello", RegisterType::Charwise);
    rm.set('"', content.clone());
    assert_eq!(rm.get('"'), Some(content));
}

#[test]
fn test_named_registers() {
    let mut rm = RegisterManager::new();
    rm.set(
        'a',
        RegisterContent::from_str("alpha", RegisterType::Charwise),
    );
    rm.set(
        'A',
        RegisterContent::from_str("beta", RegisterType::Charwise),
    );
    assert_eq!(rm.get('a').unwrap().to_text(), "alphabeta");
}

#[test]
fn test_uppercase_named_reads_lowercase() {
    let mut rm = RegisterManager::new();
    rm.set(
        'a',
        RegisterContent::from_str("alpha", RegisterType::Charwise),
    );
    assert_eq!(rm.get('A').unwrap().to_text(), "alpha");
}

#[test]
fn test_numbered_registers() {
    let mut rm = RegisterManager::new();
    rm.push_numbered(
        RegisterContent::from_str("first", RegisterType::Charwise),
        false,
    );
    rm.push_numbered(
        RegisterContent::from_str("second", RegisterType::Charwise),
        false,
    );
    assert_eq!(rm.get_numbered(1).unwrap().to_text(), "second");
    assert_eq!(rm.get_numbered(2).unwrap().to_text(), "first");
}

#[test]
fn test_yank_numbered_register() {
    let mut rm = RegisterManager::new();
    rm.push_numbered(
        RegisterContent::from_str("yank", RegisterType::Charwise),
        true,
    );
    assert_eq!(rm.get_numbered(0).unwrap().to_text(), "yank");
    // Yanks do not populate the delete history.
    assert!(rm.get_numbered(1).unwrap().is_empty());
}

#[test]
fn test_yank_preserves_delete_history() {
    let mut rm = RegisterManager::new();
    rm.push_numbered(
        RegisterContent::from_str("delete", RegisterType::Charwise),
        false,
    );
    rm.push_numbered(
        RegisterContent::from_str("yank", RegisterType::Charwise),
        true,
    );
    assert_eq!(rm.get_numbered(0).unwrap().to_text(), "yank");
    assert_eq!(rm.get_numbered(1).unwrap().to_text(), "delete");
}

#[test]
fn test_black_hole() {
    let mut rm = RegisterManager::new();
    rm.set(
        '_',
        RegisterContent::from_str("gone", RegisterType::Charwise),
    );
    assert!(rm.get('_').unwrap().is_empty());
}

#[test]
fn test_expression_register() {
    let mut rm = RegisterManager::new();
    rm.set_expression("5 + 3 * 2".to_string());
    assert_eq!(rm.evaluate_expression(), "11");
}

#[test]
fn test_expression_register_simple_number() {
    let mut rm = RegisterManager::new();
    rm.set_expression("42".to_string());
    assert_eq!(rm.evaluate_expression(), "42");
}

#[test]
fn test_expression_register_empty() {
    let rm = RegisterManager::new();
    assert_eq!(rm.evaluate_expression(), "");
}

#[test]
fn test_divide_by_zero() {
    let mut rm = RegisterManager::new();
    rm.set_expression("10 / 0".to_string());
    assert_eq!(rm.evaluate_expression(), "10 / 0");
    rm.set_expression("10 % 0".to_string());
    assert_eq!(rm.evaluate_expression(), "10 % 0");
}

#[test]
fn test_special_registers() {
    let mut rm = RegisterManager::new();
    rm.set_last_command("echo hello".to_string());
    assert_eq!(rm.get(':').unwrap().to_text(), "echo hello");

    rm.set_current_file("/tmp/test.txt".to_string());
    assert_eq!(rm.get('%').unwrap().to_text(), "/tmp/test.txt");

    rm.set_alternate_file("/tmp/other.txt".to_string());
    assert_eq!(rm.get('#').unwrap().to_text(), "/tmp/other.txt");
}

#[test]
fn test_set_unnamed_with_history() {
    let mut rm = RegisterManager::new();
    let content = RegisterContent::from_str("hello", RegisterType::Charwise);
    rm.set_unnamed(content, true, false);
    assert_eq!(rm.get_unnamed().to_text(), "hello");
    assert_eq!(rm.get_numbered(1).unwrap().to_text(), "hello");
}

#[test]
fn test_set_unnamed_yank_pushes_zero() {
    let mut rm = RegisterManager::new();
    rm.set_unnamed(
        RegisterContent::from_str("yanked", RegisterType::Charwise),
        true,
        true,
    );
    assert_eq!(rm.get_unnamed().to_text(), "yanked");
    assert_eq!(rm.get_numbered(0).unwrap().to_text(), "yanked");
    // Yanks should not rotate into the delete registers.
    assert!(rm.get_numbered(1).unwrap().is_empty());
}

#[test]
fn test_clear() {
    let mut rm = RegisterManager::new();
    rm.set(
        'a',
        RegisterContent::from_str("data", RegisterType::Charwise),
    );
    rm.clear();
    assert!(rm.get('a').is_none());
    assert!(rm.get_unnamed().is_empty());
}

#[test]
fn test_list_named() {
    let mut rm = RegisterManager::new();
    rm.set(
        'z',
        RegisterContent::from_str("zulu", RegisterType::Charwise),
    );
    rm.set(
        'a',
        RegisterContent::from_str("alpha", RegisterType::Charwise),
    );
    let list = rm.list_named();
    assert_eq!(list.len(), 2);
    assert_eq!(list[0].0, 'a');
    assert_eq!(list[1].0, 'z');
}

#[test]
fn test_digit_register_is_always_some() {
    let rm = RegisterManager::new();
    assert!(rm.get('5').unwrap().is_empty());
}

#[test]
fn test_invalid_register_returns_none() {
    let mut rm = RegisterManager::new();
    assert!(rm.get('!').is_none());
    assert!(!rm.set('!', RegisterContent::from_str("x", RegisterType::Charwise)));
}

#[test]
fn test_named_uppercase_append_mixed_type() {
    let mut rm = RegisterManager::new();
    rm.set(
        'a',
        RegisterContent::from_str("line1\nline2", RegisterType::Linewise),
    );
    rm.set(
        'A',
        RegisterContent::from_str("append", RegisterType::Charwise),
    );
    // Mixed append falls back to charwise and joins to the last stored line.
    assert_eq!(rm.get('a').unwrap().to_text(), "line1\nline2append");
    assert_eq!(rm.get('a').unwrap().reg_type, RegisterType::Charwise);
}

#[test]
fn test_small_delete_register() {
    let mut rm = RegisterManager::new();
    rm.set(
        '-',
        RegisterContent::from_str("small", RegisterType::Charwise),
    );
    assert_eq!(rm.get('-').unwrap().to_text(), "small");
}

#[test]
fn test_search_pattern_register_roundtrip() {
    let mut rm = RegisterManager::new();
    rm.set_search_pattern("foo.*bar".to_string());
    assert_eq!(rm.get_search_pattern(), "foo.*bar");
    assert_eq!(rm.get('/').unwrap().to_text(), "foo.*bar");
}

#[test]
fn test_set_special_registers_preserves_type() {
    let mut rm = RegisterManager::new();
    rm.set_current_file("/tmp/a.txt".to_string());
    rm.set_alternate_file("/tmp/b.txt".to_string());
    assert_eq!(rm.get('%').unwrap().to_text(), "/tmp/a.txt");
    assert_eq!(rm.get('#').unwrap().to_text(), "/tmp/b.txt");
    assert_eq!(rm.get('%').unwrap().reg_type, RegisterType::Charwise);
}

#[test]
fn test_unnamed_charwise_trailing_newline() {
    let mut rm = RegisterManager::new();
    rm.set(
        '"',
        RegisterContent::from_str("hello\n", RegisterType::Charwise),
    );
    assert_eq!(rm.get('"').unwrap().to_text(), "hello\n");
}

#[derive(Debug)]
struct MockClipboardProvider {
    inner: Arc<Mutex<String>>,
}

impl ClipboardProvider for MockClipboardProvider {
    fn name(&self) -> &'static str {
        "mock"
    }

    fn available(&self) -> bool {
        true
    }

    fn get_text(&self) -> Option<String> {
        Some(self.inner.lock().unwrap().clone())
    }

    fn set_text(&self, text: &str) -> std::io::Result<()> {
        *self.inner.lock().unwrap() = text.to_string();
        Ok(())
    }
}

#[test]
fn test_clipboard_register_roundtrip() {
    let provider = MockClipboardProvider {
        inner: Arc::new(Mutex::new(String::new())),
    };
    let mut rm = RegisterManager::new().with_clipboard(Clipboard::with_provider(provider));
    rm.set(
        '+',
        RegisterContent::from_str("clipboard text", RegisterType::Charwise),
    );
    assert_eq!(rm.get('+').unwrap().to_text(), "clipboard text");
    rm.set(
        '*',
        RegisterContent::from_str("selection text", RegisterType::Linewise),
    );
    assert_eq!(rm.get('*').unwrap().to_text(), "selection text\n");
}

#[test]
fn test_clipboard_register_without_clipboard_uses_cache() {
    let mut rm = RegisterManager::new();
    rm.set(
        '+',
        RegisterContent::from_str("cached", RegisterType::Charwise),
    );
    assert_eq!(rm.get('+').unwrap().to_text(), "cached");
}

#[test]
fn test_clipboard_register_shared_provider() {
    let provider = MockClipboardProvider {
        inner: Arc::new(Mutex::new(String::new())),
    };
    let inner = provider.inner.clone();
    let mut rm = RegisterManager::new().with_clipboard(Clipboard::with_provider(provider));
    rm.set(
        '+',
        RegisterContent::from_str("plus", RegisterType::Charwise),
    );
    assert_eq!(inner.lock().unwrap().as_str(), "plus");
    // With a single system clipboard provider, `*` and `+` both reflect the
    // latest clipboard contents.
    rm.set(
        '*',
        RegisterContent::from_str("star", RegisterType::Charwise),
    );
    assert_eq!(inner.lock().unwrap().as_str(), "star");
    assert_eq!(rm.get('+').unwrap().to_text(), "star");
    assert_eq!(rm.get('*').unwrap().to_text(), "star");
}

#[derive(Debug)]
struct FailingClipboardProvider;

impl ClipboardProvider for FailingClipboardProvider {
    fn name(&self) -> &'static str {
        "failing"
    }

    fn available(&self) -> bool {
        true
    }

    fn get_text(&self) -> Option<String> {
        None
    }

    fn set_text(&self, _text: &str) -> std::io::Result<()> {
        Err(std::io::Error::new(
            std::io::ErrorKind::Other,
            "clipboard unavailable",
        ))
    }
}

#[derive(Debug)]
struct ToggleableClipboardProvider {
    inner: Arc<Mutex<String>>,
    get_fails: Arc<Mutex<bool>>,
}

impl ClipboardProvider for ToggleableClipboardProvider {
    fn name(&self) -> &'static str {
        "toggleable"
    }

    fn available(&self) -> bool {
        true
    }

    fn get_text(&self) -> Option<String> {
        if *self.get_fails.lock().unwrap() {
            return None;
        }
        Some(self.inner.lock().unwrap().clone())
    }

    fn set_text(&self, text: &str) -> std::io::Result<()> {
        *self.inner.lock().unwrap() = text.to_string();
        Ok(())
    }
}

#[test]
fn test_clipboard_fallback_when_provider_fails() {
    let mut rm =
        RegisterManager::new().with_clipboard(Clipboard::with_provider(FailingClipboardProvider));
    rm.set(
        '+',
        RegisterContent::from_str("cached", RegisterType::Charwise),
    );
    assert_eq!(rm.get('+').unwrap().to_text(), "cached");
}

#[test]
fn test_clipboard_read_does_not_update_cache() {
    // Reading from the OS clipboard returns the live value but does not update
    // the in-memory special-register cache. This documents the current
    // behaviour; if the clipboard becomes unavailable later, the fallback is
    // the last value written via `set`, not the last value read.
    let inner = Arc::new(Mutex::new(String::from("external")));
    let get_fails = Arc::new(Mutex::new(false));
    let provider = ToggleableClipboardProvider {
        inner: inner.clone(),
        get_fails: get_fails.clone(),
    };
    let mut rm = RegisterManager::new().with_clipboard(Clipboard::with_provider(provider));
    rm.set(
        '+',
        RegisterContent::from_str("cached", RegisterType::Charwise),
    );
    // The provider was updated by `set`; restore a different external value.
    *inner.lock().unwrap() = "external".to_string();
    // Live read from the clipboard returns the external value.
    assert_eq!(rm.get('+').unwrap().to_text(), "external");
    // Simulate the clipboard becoming unavailable. The fallback is the last
    // cached value from `set`, not the last value read from the provider.
    *get_fails.lock().unwrap() = true;
    assert_eq!(rm.get('+').unwrap().to_text(), "cached");
}

#[test]
fn test_clear_preserves_clipboard_provider() {
    let mut rm =
        RegisterManager::new().with_clipboard(Clipboard::with_provider(FailingClipboardProvider));
    rm.set(
        'a',
        RegisterContent::from_str("data", RegisterType::Charwise),
    );
    rm.set(
        '"',
        RegisterContent::from_str("unnamed", RegisterType::Charwise),
    );
    rm.clear();
    assert!(rm.get('a').is_none());
    assert!(rm.get_unnamed().is_empty());
    // Clipboard provider should survive the clear.
    rm.set(
        '+',
        RegisterContent::from_str("still cached", RegisterType::Charwise),
    );
    assert_eq!(rm.get('+').unwrap().to_text(), "still cached");
}

#[test]
fn test_set_unnamed_without_history() {
    let mut rm = RegisterManager::new();
    rm.set_unnamed(
        RegisterContent::from_str("hello", RegisterType::Charwise),
        false,
        false,
    );
    assert_eq!(rm.get_unnamed().to_text(), "hello");
    assert!(rm.get_numbered(1).unwrap().is_empty());
}

#[test]
fn test_set_expression_via_set() {
    let mut rm = RegisterManager::new();
    rm.set(
        '=',
        RegisterContent::from_str("7 * 8", RegisterType::Charwise),
    );
    assert_eq!(rm.get_expression(), "7 * 8");
    assert_eq!(rm.evaluate_expression(), "56");
}

#[test]
fn test_black_hole_set_returns_true_but_discards() {
    let mut rm = RegisterManager::new();
    assert!(rm.set(
        '_',
        RegisterContent::from_str("gone", RegisterType::Charwise),
    ));
    assert!(rm.get('_').unwrap().is_empty());
}

#[test]
fn test_invalid_register_set_returns_false() {
    let mut rm = RegisterManager::new();
    assert!(!rm.set('!', RegisterContent::from_str("x", RegisterType::Charwise),));
    assert!(rm.get('!').is_none());
}

#[test]
fn test_get_digit_register_initially_empty() {
    let rm = RegisterManager::new();
    assert!(rm.get('0').unwrap().is_empty());
    assert!(rm.get('9').unwrap().is_empty());
}

#[test]
fn test_small_delete_and_unnamed_are_independent() {
    let mut rm = RegisterManager::new();
    rm.set(
        '"',
        RegisterContent::from_str("unnamed", RegisterType::Charwise),
    );
    rm.set(
        '-',
        RegisterContent::from_str("small", RegisterType::Charwise),
    );
    assert_eq!(rm.get_unnamed().to_text(), "unnamed");
    assert_eq!(rm.get_small_delete().to_text(), "small");
    assert_eq!(rm.get('-').unwrap().to_text(), "small");
}

#[test]
fn test_named_register_roundtrip_through_manager() {
    let mut rm = RegisterManager::new();
    rm.set(
        'z',
        RegisterContent::from_str("last", RegisterType::Charwise),
    );
    rm.set(
        'a',
        RegisterContent::from_str("first", RegisterType::Charwise),
    );
    let list = rm.list_named();
    assert_eq!(list.len(), 2);
    assert_eq!(list[0].0, 'a');
    assert_eq!(list[1].0, 'z');
}

#[test]
fn test_set_numbered_register_directly() {
    let mut rm = RegisterManager::new();
    rm.set(
        '5',
        RegisterContent::from_str("direct", RegisterType::Charwise),
    );
    assert_eq!(rm.get('5').unwrap().to_text(), "direct");
    assert_eq!(rm.get_numbered(5).unwrap().to_text(), "direct");
}

#[test]
fn test_manager_get_named_lower_cases_uppercase() {
    let mut rm = RegisterManager::new();
    rm.set(
        'a',
        RegisterContent::from_str("alpha", RegisterType::Charwise),
    );
    assert_eq!(rm.get_named('A').unwrap().to_text(), "alpha");
}
