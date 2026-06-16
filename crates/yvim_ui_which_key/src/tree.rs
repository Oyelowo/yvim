//! Which-key tree built from a keymap or registered manually.

use yvim_core::KeyModifiers;
use yvim_keymap::{Key, KeyAction, KeymapMode, KeymapTree};

use crate::node::WhichKeyNode;

/// A single visible entry in a which-key popup.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct WhichKeyEntry {
    /// Key to press (canonical string used for navigation).
    pub key: String,
    /// Display form of the key (includes modifiers).
    pub display_key: String,
    /// Description or group label text shown to the user.
    pub description: String,
    /// Whether this key leads to a nested menu.
    pub has_children: bool,
    /// Group label, if this entry represents a group.
    pub group_label: Option<String>,
    /// Action bound at this node, if any.
    pub action: Option<String>,
}

impl WhichKeyEntry {
    /// Create a simple entry.
    pub fn new(key: impl Into<String>, description: impl Into<String>) -> Self {
        let key = key.into();
        Self {
            display_key: key.clone(),
            key,
            description: description.into(),
            has_children: false,
            group_label: None,
            action: None,
        }
    }
}

/// Which-key popup state.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct WhichKey {
    /// Root node of the tree.
    pub root: WhichKeyNode,
    /// Currently selected prefix path.
    pub current_path: Vec<String>,
    /// Whether the popup should be visible.
    pub visible: bool,
    /// Timeout before showing the popup (ms).
    pub timeout_ms: u64,
    /// Maximum popup width in cells.
    pub max_width: usize,
    /// Maximum popup height in cells.
    pub max_height: usize,
}

impl Default for WhichKey {
    fn default() -> Self {
        Self::new()
    }
}

impl WhichKey {
    /// Create an empty which-key tree.
    pub fn new() -> Self {
        Self {
            root: WhichKeyNode::new(""),
            current_path: Vec::new(),
            visible: false,
            timeout_ms: 500,
            max_width: 60,
            max_height: 20,
        }
    }

    /// Build a which-key tree from a keymap tree for a specific mode.
    pub fn from_keymap_tree(tree: &KeymapTree, mode: KeymapMode) -> Self {
        let mut wk = Self::new();
        if let Some(root) = tree.mode_root(mode) {
            fill_keymap_node(root, &mut wk.root);
        }
        wk
    }

    /// Register a manual key sequence.
    pub fn register(&mut self, keys: &[&str], description: &str, action: Option<&str>) {
        let mut current = &mut self.root;
        for key in keys {
            let key = key.to_string();
            if !current.children.contains_key(&key) {
                current.add_child(WhichKeyNode::new(&key));
            }
            current = current.children.get_mut(&key).unwrap();
        }
        current.description = Some(description.to_string());
        if let Some(a) = action {
            current.action = Some(a.to_string());
        }
    }

    /// Push a key into the current prefix path and return visible entries.
    pub fn push_key(&mut self, key: &str) -> Option<Vec<WhichKeyEntry>> {
        self.current_path.push(key.to_string());
        let Some(current) = self.current_node() else {
            self.hide();
            return None;
        };
        if current.children.is_empty() {
            self.hide();
            None
        } else {
            let entries = Self::entries_from(current);
            self.visible = true;
            Some(entries)
        }
    }

    /// Navigate to a specific prefix path.
    pub fn navigate_to(&mut self, path: &[&str]) -> Option<Vec<WhichKeyEntry>> {
        self.current_path.clear();
        for key in path {
            self.current_path.push(key.to_string());
        }
        let Some(current) = self.current_node() else {
            self.hide();
            return None;
        };
        if current.children.is_empty() {
            self.hide();
            None
        } else {
            let entries = Self::entries_from(current);
            self.visible = true;
            Some(entries)
        }
    }

    /// Show the root entries.
    pub fn show_root(&mut self) -> Vec<WhichKeyEntry> {
        self.current_path.clear();
        self.visible = true;
        Self::entries_from(&self.root)
    }

    /// Hide the popup and clear the prefix path.
    pub fn hide(&mut self) {
        self.visible = false;
        self.current_path.clear();
    }

    /// Go back one level in the prefix tree.
    pub fn back(&mut self) -> Option<Vec<WhichKeyEntry>> {
        if self.current_path.pop().is_some() && !self.current_path.is_empty() {
            let Some(current) = self.current_node() else {
                self.hide();
                return None;
            };
            let entries = Self::entries_from(current);
            Some(entries)
        } else {
            Some(self.show_root())
        }
    }

    /// Return entries at the current prefix path, if any.
    pub fn current_entries(&self) -> Option<Vec<WhichKeyEntry>> {
        let current = self.current_node()?;
        if current.children.is_empty() {
            None
        } else {
            Some(Self::entries_from(current))
        }
    }

    /// Whether the popup is visible.
    pub const fn is_visible(&self) -> bool {
        self.visible
    }

    fn current_node(&self) -> Option<&WhichKeyNode> {
        let mut current = &self.root;
        for k in &self.current_path {
            current = current.children.get(k)?;
        }
        Some(current)
    }

    fn entries_from(node: &WhichKeyNode) -> Vec<WhichKeyEntry> {
        let mut entries: Vec<_> = node
            .children
            .values()
            .map(|n| WhichKeyEntry {
                key: n.key.clone(),
                display_key: n.display_key.clone(),
                description: n
                    .group_label
                    .clone()
                    .or_else(|| n.description.clone())
                    .unwrap_or_default(),
                has_children: !n.children.is_empty(),
                group_label: n.group_label.clone(),
                action: n.action.clone(),
            })
            .collect();
        entries.sort_by(|a, b| a.key.cmp(&b.key));
        entries
    }
}

fn fill_keymap_node(src: &yvim_keymap::KeymapNode, dst: &mut WhichKeyNode) {
    dst.description = src.description.clone();
    dst.action = src.action.as_ref().map(action_display);
    let has_real_action = src
        .action
        .as_ref()
        .is_some_and(|a| !matches!(a, KeyAction::None));
    if !has_real_action && !src.children.is_empty() && src.description.is_some() {
        dst.group_label = src.description.clone();
    }
    for (key, child) in &src.children {
        let display = display_key(key);
        let mut child_node = WhichKeyNode::new(display.clone());
        fill_keymap_node(child, &mut child_node);
        dst.children.insert(display, child_node);
    }
}

fn action_display(action: &KeyAction) -> String {
    match action {
        KeyAction::Command(s) => s.clone(),
        KeyAction::Keys(keys) => keys.iter().map(display_key).collect::<Vec<_>>().join(" "),
        KeyAction::Lua(s) => format!("<lua: {s}>"),
        KeyAction::RustFn(s) => format!("<fn: {s}>"),
        KeyAction::None => "<none>".to_string(),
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
        assert_eq!(wk.root.key, "");
        assert!(wk.current_path.is_empty());
        assert!(!wk.visible);
        assert_eq!(wk.timeout_ms, 500);
        assert_eq!(wk.max_width, 60);
        assert_eq!(wk.max_height, 20);
    }

    #[test]
    fn default_uses_new() {
        let a = WhichKey::new();
        let b = WhichKey::default();
        assert_eq!(a.root, b.root);
        assert_eq!(a.visible, b.visible);
        assert_eq!(a.timeout_ms, b.timeout_ms);
    }

    #[test]
    fn which_key_entry_new() {
        let e = WhichKeyEntry::new("g", "Go to top");
        assert_eq!(e.key, "g");
        assert_eq!(e.display_key, "g");
        assert_eq!(e.description, "Go to top");
        assert!(!e.has_children);
        assert!(e.group_label.is_none());
        assert!(e.action.is_none());
    }

    #[test]
    fn register_single_key() {
        let mut wk = WhichKey::new();
        wk.register(&["g"], "Go to top", Some("gg"));
        let entries = wk.show_root();
        assert_eq!(entries.len(), 1);
        assert_eq!(entries[0].key, "g");
        assert_eq!(entries[0].description, "Go to top");
        assert_eq!(entries[0].action, Some("gg".to_string()));
    }

    #[test]
    fn register_nested_creates_intermediate_nodes() {
        let mut wk = WhichKey::new();
        wk.register(&["g", "d"], "Go to definition", Some("gd"));
        let root_entries = wk.show_root();
        assert_eq!(root_entries.len(), 1);
        assert!(root_entries[0].has_children);

        let nested = wk.push_key("g").unwrap();
        assert_eq!(nested.len(), 1);
        assert_eq!(nested[0].key, "d");
    }

    #[test]
    fn register_empty_keys_sets_root_description_and_action() {
        let mut wk = WhichKey::new();
        wk.register(&[], "root action", Some("root"));
        assert_eq!(wk.root.description, Some("root action".to_string()));
        assert_eq!(wk.root.action, Some("root".to_string()));
        // Root still has no children, so current_entries returns None.
        assert!(wk.current_entries().is_none());
    }

    #[test]
    fn register_overwrites_description_and_action() {
        let mut wk = WhichKey::new();
        wk.register(&["g"], "first", Some("first_action"));
        wk.register(&["g"], "second", Some("second_action"));
        let entries = wk.show_root();
        assert_eq!(entries[0].description, "second");
        assert_eq!(entries[0].action, Some("second_action".to_string()));
    }

    #[test]
    fn push_key_known_prefix() {
        let mut wk = WhichKey::new();
        wk.register(&["g", "d"], "Go to definition", None);
        let entries = wk.push_key("g").unwrap();
        assert_eq!(entries.len(), 1);
        assert!(wk.is_visible());
        assert_eq!(wk.current_path, vec!["g"]);
    }

    #[test]
    fn push_key_leaf_hides_popup() {
        let mut wk = WhichKey::new();
        wk.register(&["g"], "Go to top", Some("gg"));
        assert!(wk.push_key("g").is_none());
        assert!(!wk.is_visible());
        assert!(wk.current_path.is_empty());
    }

    #[test]
    fn push_key_unknown_hides_popup_and_clears_path() {
        let mut wk = WhichKey::new();
        wk.register(&["g", "d"], "Go to definition", None);
        wk.push_key("g");
        assert!(wk.is_visible());
        assert!(wk.push_key("x").is_none());
        assert!(!wk.is_visible());
        assert!(wk.current_path.is_empty());
    }

    #[test]
    fn push_key_unknown_from_root_hides_popup() {
        let mut wk = WhichKey::new();
        wk.register(&["g"], "Go", None);
        assert!(wk.push_key("z").is_none());
        assert!(!wk.is_visible());
    }

    #[test]
    fn navigate_to_root() {
        let mut wk = WhichKey::new();
        wk.register(&["g", "d"], "Go to definition", None);
        wk.push_key("g");
        let entries = wk.navigate_to(&[]).unwrap();
        assert_eq!(entries.len(), 1);
        assert_eq!(entries[0].key, "g");
    }

    #[test]
    fn navigate_to_nested() {
        let mut wk = WhichKey::new();
        wk.register(&["g", "d"], "Go to definition", None);
        let entries = wk.navigate_to(&["g"]).unwrap();
        assert_eq!(entries.len(), 1);
        assert_eq!(entries[0].key, "d");
    }

    #[test]
    fn navigate_to_leaf_hides_popup() {
        let mut wk = WhichKey::new();
        wk.register(&["g"], "Go to top", Some("gg"));
        assert!(wk.navigate_to(&["g"]).is_none());
        assert!(!wk.is_visible());
    }

    #[test]
    fn navigate_to_unknown_hides_popup_and_clears_path() {
        let mut wk = WhichKey::new();
        wk.register(&["g", "d"], "Go to definition", None);
        assert!(wk.navigate_to(&["x"]).is_none());
        assert!(!wk.is_visible());
        assert!(wk.current_path.is_empty());
    }

    #[test]
    fn show_root_sets_visible() {
        let mut wk = WhichKey::new();
        wk.register(&["g"], "Go", None);
        wk.hide();
        let entries = wk.show_root();
        assert_eq!(entries.len(), 1);
        assert!(wk.is_visible());
        assert!(wk.current_path.is_empty());
    }

    #[test]
    fn hide_clears_state() {
        let mut wk = WhichKey::new();
        wk.register(&["g", "d"], "Go to definition", None);
        wk.push_key("g");
        wk.hide();
        assert!(!wk.is_visible());
        assert!(wk.current_path.is_empty());
    }

    #[test]
    fn back_from_root_returns_root() {
        let mut wk = WhichKey::new();
        wk.register(&["g"], "Go", None);
        wk.push_key("g");
        wk.back();
        assert!(wk.is_visible());
        let entries = wk.current_entries().unwrap();
        assert_eq!(entries.len(), 1);
        assert_eq!(entries[0].key, "g");
    }

    #[test]
    fn back_from_empty_path_returns_root() {
        let mut wk = WhichKey::new();
        wk.register(&["g"], "Go", None);
        let entries = wk.back().unwrap();
        assert_eq!(entries.len(), 1);
        assert!(wk.is_visible());
    }

    #[test]
    fn back_from_nested_returns_parent() {
        let mut wk = WhichKey::new();
        wk.register(&["g", "d"], "Go to definition", None);
        wk.navigate_to(&["g"]);
        let entries = wk.back().unwrap();
        assert_eq!(entries.len(), 1);
        assert_eq!(entries[0].key, "g");
    }

    #[test]
    fn current_entries_at_root() {
        let mut wk = WhichKey::new();
        wk.register(&["g"], "Go", None);
        wk.show_root();
        let entries = wk.current_entries().unwrap();
        assert_eq!(entries.len(), 1);
    }

    #[test]
    fn current_entries_at_leaf_is_none() {
        let mut wk = WhichKey::new();
        wk.register(&["g"], "Go", None);
        // Manually position at the leaf to test current_entries in isolation.
        wk.current_path = vec!["g".to_string()];
        wk.visible = true;
        assert!(wk.current_entries().is_none());
    }

    #[test]
    fn entries_are_sorted_by_key() {
        let mut wk = WhichKey::new();
        wk.register(&["c"], "C", None);
        wk.register(&["a"], "A", None);
        wk.register(&["b"], "B", None);
        let entries = wk.show_root();
        let keys: Vec<_> = entries.iter().map(|e| e.key.as_str()).collect();
        assert_eq!(keys, vec!["a", "b", "c"]);
    }

    #[test]
    fn from_keymap_tree_empty_mode() {
        let tree = KeymapTree::new();
        let wk = WhichKey::from_keymap_tree(&tree, KeymapMode::Normal);
        assert!(wk.current_entries().is_none());
    }

    #[test]
    fn from_keymap_tree_all_default_modes() {
        let mut tree = KeymapTree::new();
        for mode in [
            KeymapMode::Normal,
            KeymapMode::Insert,
            KeymapMode::Visual,
            KeymapMode::Select,
            KeymapMode::OperatorPending,
            KeymapMode::CommandLine,
            KeymapMode::Terminal,
        ] {
            tree.map(
                mode,
                &[key("x", KeyModifiers::NONE)],
                KeyAction::Command(format!("{mode:?}")),
                "desc",
            );
        }
        for mode in [
            KeymapMode::Normal,
            KeymapMode::Insert,
            KeymapMode::Visual,
            KeymapMode::Select,
            KeymapMode::OperatorPending,
            KeymapMode::CommandLine,
            KeymapMode::Terminal,
        ] {
            let wk = WhichKey::from_keymap_tree(&tree, mode);
            let entries = wk.current_entries().unwrap();
            assert_eq!(entries.len(), 1);
            assert_eq!(entries[0].key, "x");
        }
    }

    #[test]
    fn from_keymap_tree_action_variants() {
        let mut tree = KeymapTree::new();
        tree.map(
            KeymapMode::Normal,
            &[key("a", KeyModifiers::NONE)],
            KeyAction::Command("cmd".into()),
            "command",
        );
        tree.map(
            KeymapMode::Normal,
            &[key("b", KeyModifiers::NONE)],
            KeyAction::Keys(vec![key("c", KeyModifiers::NONE)]),
            "keys",
        );
        tree.map(
            KeymapMode::Normal,
            &[key("l", KeyModifiers::NONE)],
            KeyAction::Lua("print(1)".into()),
            "lua",
        );
        tree.map(
            KeymapMode::Normal,
            &[key("r", KeyModifiers::NONE)],
            KeyAction::RustFn("my_fn".into()),
            "rustfn",
        );
        tree.map(
            KeymapMode::Normal,
            &[key("n", KeyModifiers::NONE)],
            KeyAction::None,
            "none",
        );

        let wk = WhichKey::from_keymap_tree(&tree, KeymapMode::Normal);
        let entries = wk.current_entries().unwrap();
        assert_eq!(entries.len(), 5);

        let by_key: std::collections::HashMap<_, _> =
            entries.into_iter().map(|e| (e.key.clone(), e)).collect();
        assert_eq!(by_key["a"].action, Some("cmd".to_string()));
        assert_eq!(by_key["b"].action, Some("c".to_string()));
        assert_eq!(by_key["l"].action, Some("<lua: print(1)>".to_string()));
        assert_eq!(by_key["r"].action, Some("<fn: my_fn>".to_string()));
        assert_eq!(by_key["n"].action, Some("<none>".to_string()));
    }

    #[test]
    fn from_keymap_tree_group_label_only_on_prefix_without_real_action() {
        let mut tree = KeymapTree::new();
        // Prefix-only node with description becomes a group.
        tree.map(
            KeymapMode::Normal,
            &[key("g", KeyModifiers::NONE)],
            KeyAction::None,
            "Go to",
        );
        tree.map(
            KeymapMode::Normal,
            &[key("g", KeyModifiers::NONE), key("d", KeyModifiers::NONE)],
            KeyAction::Command("gd".into()),
            "Go to definition",
        );
        // Leaf with real action and description is not a group.
        tree.map(
            KeymapMode::Normal,
            &[key("x", KeyModifiers::NONE)],
            KeyAction::Command("x".into()),
            "Cut",
        );

        let wk = WhichKey::from_keymap_tree(&tree, KeymapMode::Normal);
        let entries = wk.current_entries().unwrap();
        let by_key: std::collections::HashMap<_, _> =
            entries.into_iter().map(|e| (e.key.clone(), e)).collect();
        assert_eq!(by_key["g"].group_label, Some("Go to".to_string()));
        assert!(by_key["g"].has_children);
        assert!(by_key["x"].group_label.is_none());
        assert!(!by_key["x"].has_children);
    }

    #[test]
    fn display_key_modifiers() {
        assert_eq!(display_key(&key("x", KeyModifiers::NONE)), "x");
        assert_eq!(display_key(&key("x", KeyModifiers::CONTROL)), "C-x");
        assert_eq!(display_key(&key("x", KeyModifiers::SHIFT)), "S-x");
        assert_eq!(display_key(&key("x", KeyModifiers::ALT)), "A-x");
        assert_eq!(display_key(&key("x", KeyModifiers::SUPER)), "D-x");
        assert_eq!(
            display_key(&key("x", KeyModifiers::CONTROL | KeyModifiers::SHIFT)),
            "C-S-x"
        );
    }

    #[test]
    fn entries_from_includes_group_label_and_children_flag() {
        let mut root = WhichKeyNode::new("");
        let mut g = WhichKeyNode::new("g").with_group_label("goto");
        g.add_child(WhichKeyNode::new("d").with_description("definition"));
        root.add_child(g);
        let entries = WhichKey::entries_from(&root);
        assert_eq!(entries.len(), 1);
        assert_eq!(entries[0].key, "g");
        assert_eq!(entries[0].description, "goto");
        assert_eq!(entries[0].group_label, Some("goto".to_string()));
        assert!(entries[0].has_children);
    }

    #[test]
    fn entries_from_description_fallback_to_action() {
        let mut root = WhichKeyNode::new("");
        root.add_child(WhichKeyNode::new("x").with_action("cut"));
        let entries = WhichKey::entries_from(&root);
        assert_eq!(entries[0].description, "");
        assert_eq!(entries[0].action, Some("cut".to_string()));
    }

    #[test]
    fn manual_node_tree_navigation() {
        let mut root = WhichKeyNode::new("");
        let mut g = WhichKeyNode::new("g").with_group_label("goto");
        g.add_child(WhichKeyNode::new("d").with_description("definition"));
        root.add_child(g);

        let mut wk = WhichKey::new();
        wk.root = root;
        let entries = wk.push_key("g").unwrap();
        assert_eq!(entries.len(), 1);
        assert_eq!(entries[0].key, "d");
    }

    #[test]
    fn from_keymap_tree_keys_action_displays_sequence() {
        let mut tree = KeymapTree::new();
        tree.map(
            KeymapMode::Normal,
            &[key("x", KeyModifiers::NONE)],
            KeyAction::Keys(vec![
                key("g", KeyModifiers::NONE),
                key("g", KeyModifiers::CONTROL),
            ]),
            "sequence",
        );
        let wk = WhichKey::from_keymap_tree(&tree, KeymapMode::Normal);
        let entries = wk.current_entries().unwrap();
        assert_eq!(entries[0].action, Some("g C-g".to_string()));
    }
}
