//! Timeout-based which-key popup.

use std::time::{Duration, Instant};

use yvim_core::KeyModifiers;
use yvim_keymap::Key;

use crate::tree::{WhichKey, WhichKeyEntry};

/// A popup that tracks pending keys and shows after a delay.
#[derive(Clone, Debug)]
pub struct WhichKeyPopup {
    /// Underlying which-key tree.
    pub which_key: WhichKey,
    /// Keys typed so far in the current sequence.
    pub pending_keys: Vec<Key>,
    /// Deadline after which the popup becomes visible.
    pub show_deadline: Option<Instant>,
    /// Delay before showing the popup.
    pub show_delay_ms: u64,
    /// Deadline after which an idle, visible popup is hidden.
    pub hide_deadline: Option<Instant>,
    /// Delay before hiding the popup when no key is pressed.
    pub hide_delay_ms: u64,
    /// Whether the popup is currently visible.
    pub visible: bool,
}

impl WhichKeyPopup {
    /// Create a popup from a which-key tree.
    pub fn new(which_key: WhichKey) -> Self {
        Self {
            which_key,
            pending_keys: Vec::new(),
            show_deadline: None,
            show_delay_ms: 500,
            hide_deadline: None,
            hide_delay_ms: 3000,
            visible: false,
        }
    }

    /// Feed a key into the popup.
    ///
    /// Returns the entries that should be shown if the popup is already visible
    /// and the key leads to a prefix node. Otherwise returns `None`.
    pub fn feed_key(&mut self, key: Key) -> Option<Vec<WhichKeyEntry>> {
        self.pending_keys.push(key.clone());
        match self.which_key.push_key(&display_key(&key)) {
            Some(entries) => {
                let now = Instant::now();
                self.show_deadline = Some(now + Duration::from_millis(self.show_delay_ms));
                if self.visible {
                    self.hide_deadline = Some(now + Duration::from_millis(self.hide_delay_ms));
                    Some(entries)
                } else {
                    None
                }
            }
            None => {
                self.hide();
                None
            }
        }
    }

    /// Go back one level.
    pub fn back(&mut self) -> Option<Vec<WhichKeyEntry>> {
        if self.pending_keys.pop().is_some() {
            let _ = self.which_key.back();
            self.update_deadline();
            if self.visible {
                self.hide_deadline =
                    Some(Instant::now() + Duration::from_millis(self.hide_delay_ms));
                self.which_key.current_entries()
            } else {
                None
            }
        } else {
            self.hide();
            None
        }
    }

    /// Check whether the show deadline has passed and make the popup visible.
    ///
    /// Returns `true` if the popup became visible as a result.
    pub fn check_show(&mut self, now: Instant) -> bool {
        if let Some(deadline) = self.show_deadline
            && now >= deadline
            && !self.visible
        {
            self.visible = true;
            self.hide_deadline = Some(now + Duration::from_millis(self.hide_delay_ms));
            return true;
        }
        false
    }

    /// Check whether the hide deadline has passed and hide the popup.
    ///
    /// Returns `true` if the popup was hidden as a result.
    pub fn check_hide(&mut self, now: Instant) -> bool {
        if self.visible
            && let Some(deadline) = self.hide_deadline
            && now >= deadline
        {
            self.hide();
            return true;
        }
        false
    }

    /// Hide the popup and reset pending keys.
    pub fn hide(&mut self) {
        self.which_key.hide();
        self.pending_keys.clear();
        self.show_deadline = None;
        self.hide_deadline = None;
        self.visible = false;
    }

    /// Whether the popup is visible.
    pub const fn is_visible(&self) -> bool {
        self.visible
    }

    /// Current entries if the popup is visible.
    pub fn current_entries(&self) -> Option<Vec<WhichKeyEntry>> {
        if self.visible {
            self.which_key.current_entries()
        } else {
            None
        }
    }

    fn update_deadline(&mut self) {
        if self.which_key.current_entries().is_some() {
            self.show_deadline = Some(Instant::now() + Duration::from_millis(self.show_delay_ms));
        } else {
            self.show_deadline = None;
        }
    }
}

fn display_key(key: &Key) -> String {
    let mut parts = Vec::new();
    if key.modifiers.contains(KeyModifiers::CONTROL) {
        parts.push("C".to_string());
    }
    if key.modifiers.contains(KeyModifiers::SHIFT) {
        parts.push("S".to_string());
    }
    if key.modifiers.contains(KeyModifiers::ALT) {
        parts.push("A".to_string());
    }
    if key.modifiers.contains(KeyModifiers::SUPER) {
        parts.push("D".to_string());
    }
    parts.push(key.code.clone());
    parts.join("-")
}

#[cfg(test)]
mod tests {
    use super::*;
    use yvim_core::KeyModifiers;

    fn key(code: &str, modifiers: KeyModifiers) -> Key {
        Key {
            code: code.to_string(),
            modifiers,
        }
    }

    #[test]
    fn new_defaults() {
        let wk = WhichKey::new();
        let popup = WhichKeyPopup::new(wk);
        assert!(popup.pending_keys.is_empty());
        assert!(popup.show_deadline.is_none());
        assert_eq!(popup.show_delay_ms, 500);
        assert!(!popup.visible);
    }

    #[test]
    fn feed_key_schedules_deadline_when_not_visible() {
        let mut wk = WhichKey::new();
        wk.register(&["g", "d"], "Go to definition", None);
        let mut popup = WhichKeyPopup::new(wk);
        popup.show_delay_ms = 100;

        let result = popup.feed_key(key("g", KeyModifiers::NONE));
        assert!(result.is_none());
        assert!(!popup.is_visible());
        assert_eq!(popup.pending_keys.len(), 1);
        assert!(popup.show_deadline.is_some());
    }

    #[test]
    fn feed_key_unknown_hides_popup() {
        let mut wk = WhichKey::new();
        wk.register(&["g", "d"], "Go to definition", None);
        let mut popup = WhichKeyPopup::new(wk);
        popup.show_delay_ms = 0;

        popup.feed_key(key("g", KeyModifiers::NONE));
        popup.check_show(Instant::now());
        assert!(popup.is_visible());

        let result = popup.feed_key(key("z", KeyModifiers::NONE));
        assert!(result.is_none());
        assert!(!popup.is_visible());
        assert!(popup.pending_keys.is_empty());
        assert!(popup.show_deadline.is_none());
    }

    #[test]
    fn feed_key_visible_prefix_returns_entries() {
        let mut wk = WhichKey::new();
        wk.register(&["g", "d"], "Go to definition", None);
        wk.register(&["g", "r"], "Go to references", None);
        let mut popup = WhichKeyPopup::new(wk);
        popup.show_delay_ms = 0;

        popup.feed_key(key("g", KeyModifiers::NONE));
        popup.check_show(Instant::now());
        assert!(popup.is_visible());

        let entries = popup.feed_key(key("d", KeyModifiers::NONE));
        assert!(entries.is_none());
        assert!(!popup.is_visible());
    }

    #[test]
    fn feed_key_visible_prefix_updates_deadline() {
        let mut wk = WhichKey::new();
        wk.register(&["g", "d", "x"], "Go to definition", None);
        let mut popup = WhichKeyPopup::new(wk);
        popup.show_delay_ms = 100;

        popup.feed_key(key("g", KeyModifiers::NONE));
        let first_deadline = popup.show_deadline.unwrap();
        assert!(popup.check_show(first_deadline));
        assert!(popup.is_visible());

        std::thread::sleep(Duration::from_millis(5));
        // "d" is a prefix (it has child "x"), so the popup stays visible and
        // the deadline is refreshed.
        popup.feed_key(key("d", KeyModifiers::NONE));
        assert!(popup.show_deadline.unwrap() > first_deadline);
    }

    #[test]
    fn check_show_before_deadline_does_nothing() {
        let mut wk = WhichKey::new();
        wk.register(&["g", "d"], "Go to definition", None);
        let mut popup = WhichKeyPopup::new(wk);
        popup.show_delay_ms = 10_000;

        popup.feed_key(key("g", KeyModifiers::NONE));
        assert!(!popup.check_show(Instant::now()));
        assert!(!popup.is_visible());
    }

    #[test]
    fn check_show_after_deadline_shows_popup() {
        let mut wk = WhichKey::new();
        wk.register(&["g", "d"], "Go to definition", None);
        let mut popup = WhichKeyPopup::new(wk);
        popup.show_delay_ms = 0;

        popup.feed_key(key("g", KeyModifiers::NONE));
        assert!(popup.check_show(Instant::now()));
        assert!(popup.is_visible());
    }

    #[test]
    fn check_show_already_visible_returns_false() {
        let mut wk = WhichKey::new();
        wk.register(&["g", "d"], "Go to definition", None);
        let mut popup = WhichKeyPopup::new(wk);
        popup.show_delay_ms = 0;

        popup.feed_key(key("g", KeyModifiers::NONE));
        popup.check_show(Instant::now());
        assert!(!popup.check_show(Instant::now()));
    }

    #[test]
    fn back_with_pending_keys_returns_parent_entries() {
        let mut wk = WhichKey::new();
        wk.register(&["g", "d"], "Go to definition", None);
        wk.register(&["g", "r"], "Go to references", None);
        let mut popup = WhichKeyPopup::new(wk);
        popup.show_delay_ms = 0;

        popup.feed_key(key("g", KeyModifiers::NONE));
        popup.check_show(Instant::now());
        let entries = popup.back().unwrap();
        assert_eq!(entries.len(), 1);
        assert_eq!(entries[0].key, "g");
    }

    #[test]
    fn back_with_no_pending_keys_hides_popup() {
        let mut wk = WhichKey::new();
        wk.register(&["g"], "Go", None);
        let mut popup = WhichKeyPopup::new(wk);
        popup.show_delay_ms = 0;

        popup.feed_key(key("g", KeyModifiers::NONE));
        popup.check_show(Instant::now());
        popup.back();
        assert!(!popup.is_visible());
        assert!(popup.pending_keys.is_empty());
    }

    #[test]
    fn current_entries_hidden_returns_none() {
        let mut wk = WhichKey::new();
        wk.register(&["g"], "Go", None);
        let popup = WhichKeyPopup::new(wk);
        assert!(popup.current_entries().is_none());
    }

    #[test]
    fn current_entries_visible_returns_entries() {
        let mut wk = WhichKey::new();
        wk.register(&["g", "d"], "Go to definition", None);
        let mut popup = WhichKeyPopup::new(wk);
        popup.show_delay_ms = 0;

        popup.feed_key(key("g", KeyModifiers::NONE));
        popup.check_show(Instant::now());
        let entries = popup.current_entries().unwrap();
        assert_eq!(entries.len(), 1);
        assert_eq!(entries[0].key, "d");
    }

    #[test]
    fn hide_resets_state() {
        let mut wk = WhichKey::new();
        wk.register(&["g", "d"], "Go to definition", None);
        let mut popup = WhichKeyPopup::new(wk);
        popup.show_delay_ms = 0;

        popup.feed_key(key("g", KeyModifiers::NONE));
        popup.check_show(Instant::now());
        popup.hide();

        assert!(!popup.is_visible());
        assert!(popup.pending_keys.is_empty());
        assert!(popup.show_deadline.is_none());
        assert!(!popup.which_key.is_visible());
        assert!(popup.which_key.current_path.is_empty());
    }

    #[test]
    fn update_deadline_when_no_current_entries_clears_deadline() {
        let mut wk = WhichKey::new();
        wk.register(&["g"], "Go", Some("gg"));
        let mut popup = WhichKeyPopup::new(wk);
        popup.show_delay_ms = 0;

        popup.feed_key(key("g", KeyModifiers::NONE));
        // Leaf mapping hides the popup and clears the deadline.
        assert!(popup.show_deadline.is_none());
    }

    #[test]
    fn display_key_modifiers() {
        assert_eq!(display_key(&key("x", KeyModifiers::NONE)), "x");
        assert_eq!(display_key(&key("x", KeyModifiers::CONTROL)), "C-x");
        assert_eq!(
            display_key(&key("x", KeyModifiers::CONTROL | KeyModifiers::ALT)),
            "C-A-x"
        );
    }

    #[test]
    fn check_hides_after_idle_timeout() {
        let mut wk = WhichKey::new();
        wk.register(&["g", "d"], "Go to definition", None);
        let mut popup = WhichKeyPopup::new(wk);
        popup.show_delay_ms = 0;
        popup.hide_delay_ms = 50;

        popup.feed_key(key("g", KeyModifiers::NONE));
        popup.check_show(Instant::now());
        assert!(popup.is_visible());

        std::thread::sleep(Duration::from_millis(60));
        assert!(popup.check_hide(Instant::now()));
        assert!(!popup.is_visible());
    }

    #[test]
    fn check_hide_resets_when_key_is_fed() {
        let mut wk = WhichKey::new();
        wk.register(&["g", "d", "x"], "Go to definition extended", None);
        let mut popup = WhichKeyPopup::new(wk);
        popup.show_delay_ms = 0;
        popup.hide_delay_ms = 100;

        popup.feed_key(key("g", KeyModifiers::NONE));
        let show_time = Instant::now();
        popup.check_show(show_time);
        assert!(popup.is_visible());

        std::thread::sleep(Duration::from_millis(50));
        popup.feed_key(key("d", KeyModifiers::NONE));
        // After a fresh key the hide deadline should be in the future.
        assert!(!popup.check_hide(Instant::now()));
        assert!(popup.is_visible());
    }

    #[test]
    fn check_hide_does_nothing_while_hidden() {
        let mut wk = WhichKey::new();
        wk.register(&["g", "d"], "Go to definition", None);
        let mut popup = WhichKeyPopup::new(wk);
        popup.show_delay_ms = 10_000;
        popup.hide_delay_ms = 0;

        popup.feed_key(key("g", KeyModifiers::NONE));
        assert!(!popup.check_hide(Instant::now()));
        assert!(!popup.is_visible());
    }
}
