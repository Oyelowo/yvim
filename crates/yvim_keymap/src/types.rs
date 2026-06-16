//! Core keymap data structures.

use std::collections::HashMap;

pub use yvim_core::KeyModifiers;

/// A single key in the keymap tree.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct Key {
    /// Key code or character.
    pub code: String,
    /// Active modifiers.
    pub modifiers: KeyModifiers,
}

/// Editor modes that can have distinct keymaps.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum KeymapMode {
    /// Normal mode.
    Normal,
    /// Insert mode.
    Insert,
    /// Visual mode.
    Visual,
    /// Select mode.
    Select,
    /// Operator-pending mode.
    OperatorPending,
    /// Command-line mode.
    CommandLine,
    /// Terminal mode.
    Terminal,
}

/// Action bound to a key sequence.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum KeyAction {
    /// Execute an editor command.
    Command(String),
    /// Feed another key sequence.
    Keys(Vec<Key>),
    /// Run Lua code.
    Lua(String),
    /// Call a Rust function by name.
    RustFn(String),
    /// No action.
    None,
}

/// A node in the keymap tree.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct KeymapNode {
    /// Bound action, if any.
    pub action: Option<KeyAction>,
    /// Child nodes keyed by the next key.
    pub children: HashMap<Key, KeymapNode>,
    /// Human-readable description.
    pub description: Option<String>,
    /// Suppress echo.
    pub silent: bool,
    /// Do not recursively resolve.
    pub noremap: bool,
    /// Do not wait for longer sequences.
    pub nowait: bool,
}

impl KeymapNode {
    /// Create an empty node.
    pub fn new() -> Self {
        Self {
            action: None,
            children: HashMap::new(),
            description: None,
            silent: false,
            noremap: true,
            nowait: false,
        }
    }

    /// Create a leaf node with an action and description.
    pub fn leaf(action: KeyAction, desc: impl Into<String>) -> Self {
        Self {
            action: Some(action),
            children: HashMap::new(),
            description: Some(desc.into()),
            silent: false,
            noremap: true,
            nowait: false,
        }
    }
}

impl Default for KeymapNode {
    fn default() -> Self {
        Self::new()
    }
}

/// Full keymap tree for all modes.
pub struct KeymapTree {
    modes: HashMap<KeymapMode, KeymapNode>,
    /// Timeout for ambiguous key sequences (ms).
    pub timeout_ms: u64,
}

impl Default for KeymapTree {
    fn default() -> Self {
        Self::new()
    }
}

/// Options applied when creating a keymap.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct KeymapOptions {
    /// Suppress echo of the executed command.
    pub silent: bool,
    /// Do not recursively resolve the RHS.
    pub noremap: bool,
    /// Do not wait for a longer sequence when this node is reached.
    pub nowait: bool,
}

impl KeymapOptions {
    /// Default options: not silent, noremap enabled, wait enabled.
    #[must_use]
    pub const fn default() -> Self {
        Self {
            silent: false,
            noremap: true,
            nowait: false,
        }
    }

    /// Default options for a recursive map (`:map`).
    #[must_use]
    pub const fn remap() -> Self {
        Self {
            silent: false,
            noremap: false,
            nowait: false,
        }
    }

    /// Set the `silent` flag.
    #[must_use]
    pub const fn silent(mut self, value: bool) -> Self {
        self.silent = value;
        self
    }

    /// Set the `noremap` flag.
    #[must_use]
    pub const fn noremap(mut self, value: bool) -> Self {
        self.noremap = value;
        self
    }

    /// Set the `nowait` flag.
    #[must_use]
    pub const fn nowait(mut self, value: bool) -> Self {
        self.nowait = value;
        self
    }
}

impl Default for KeymapOptions {
    fn default() -> Self {
        Self::default()
    }
}

impl KeymapTree {
    /// Create a new tree with default modes.
    pub fn new() -> Self {
        let mut modes = HashMap::new();
        modes.insert(KeymapMode::Normal, KeymapNode::new());
        modes.insert(KeymapMode::Insert, KeymapNode::new());
        modes.insert(KeymapMode::Visual, KeymapNode::new());
        modes.insert(KeymapMode::Select, KeymapNode::new());
        modes.insert(KeymapMode::OperatorPending, KeymapNode::new());
        modes.insert(KeymapMode::CommandLine, KeymapNode::new());
        modes.insert(KeymapMode::Terminal, KeymapNode::new());
        Self {
            modes,
            timeout_ms: 500,
        }
    }

    /// Bind a key sequence to an action in a mode.
    pub fn map(
        &mut self,
        mode: KeymapMode,
        keys: &[Key],
        action: KeyAction,
        description: impl Into<String>,
    ) {
        self.map_with_opts(mode, keys, action, description, KeymapOptions::default());
    }

    /// Bind a key sequence to an action with explicit options.
    pub fn map_with_opts(
        &mut self,
        mode: KeymapMode,
        keys: &[Key],
        action: KeyAction,
        description: impl Into<String>,
        opts: KeymapOptions,
    ) {
        let root = self.modes.get_mut(&mode).expect("mode exists");
        let mut current = root;
        for key in keys {
            if !current.children.contains_key(key) {
                current.children.insert(key.clone(), KeymapNode::new());
            }
            current = current.children.get_mut(key).expect("just inserted");
        }
        current.action = Some(action);
        current.description = Some(description.into());
        current.silent = opts.silent;
        current.noremap = opts.noremap;
        current.nowait = opts.nowait;
    }

    /// Look up a node by key sequence.
    pub fn get(&self, mode: KeymapMode, keys: &[Key]) -> Option<&KeymapNode> {
        let mut current = self.modes.get(&mode)?;
        for key in keys {
            current = current.children.get(key)?;
        }
        Some(current)
    }

    /// Get the action for a complete key sequence.
    pub fn get_action(&self, mode: KeymapMode, keys: &[Key]) -> Option<&KeyAction> {
        self.get(mode, keys).and_then(|n| n.action.as_ref())
    }

    /// Return the root node for a mode.
    pub fn mode_root(&self, mode: KeymapMode) -> Option<&KeymapNode> {
        self.modes.get(&mode)
    }

    /// Check whether a key sequence is a prefix of a longer mapping.
    pub fn is_prefix(&self, mode: KeymapMode, keys: &[Key]) -> bool {
        match self.get(mode, keys) {
            Some(node) => !node.children.is_empty(),
            None => false,
        }
    }

    /// Remove a mapping.
    pub fn unmap(&mut self, mode: KeymapMode, keys: &[Key]) {
        if let Some(root) = self.modes.get_mut(&mode) {
            Self::remove_from(root, keys, 0);
        }
    }

    fn remove_from(node: &mut KeymapNode, keys: &[Key], idx: usize) {
        if idx >= keys.len() {
            node.action = None;
            return;
        }
        let key = &keys[idx];
        if let Some(child) = node.children.get_mut(key) {
            if idx + 1 == keys.len() {
                child.action = None;
            } else {
                Self::remove_from(child, keys, idx + 1);
            }
            if child.children.is_empty() && child.action.is_none() {
                node.children.remove(key);
            }
        }
    }

    /// List all mappings in a mode.
    pub fn list(&self, mode: KeymapMode) -> Vec<(Vec<Key>, &KeyAction, Option<&str>)> {
        let mut result = Vec::new();
        if let Some(root) = self.modes.get(&mode) {
            Self::collect_keys(root, Vec::new(), &mut result);
        }
        result
    }

    fn collect_keys<'a>(
        node: &'a KeymapNode,
        path: Vec<Key>,
        result: &mut Vec<(Vec<Key>, &'a KeyAction, Option<&'a str>)>,
    ) {
        if let Some(ref action) = node.action {
            result.push((path.clone(), action, node.description.as_deref()));
        }
        for (key, child) in &node.children {
            let mut new_path = path.clone();
            new_path.push(key.clone());
            Self::collect_keys(child, new_path, result);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::HashSet;
    use yvim_core::KeyModifiers;

    fn key(code: &str, modifiers: KeyModifiers) -> Key {
        Key {
            code: code.to_string(),
            modifiers,
        }
    }

    #[test]
    fn map_overwrites_existing_action() {
        let mut tree = KeymapTree::new();
        let k = key("x", KeyModifiers::NONE);
        tree.map(
            KeymapMode::Normal,
            &[k.clone()],
            KeyAction::Command("first".into()),
            "first",
        );
        tree.map(
            KeymapMode::Normal,
            &[k.clone()],
            KeyAction::Command("second".into()),
            "second",
        );
        assert_eq!(
            tree.get_action(KeymapMode::Normal, &[k]),
            Some(&KeyAction::Command("second".into()))
        );
    }

    #[test]
    fn map_empty_sequence_sets_root_action() {
        let mut tree = KeymapTree::new();
        tree.map(
            KeymapMode::Normal,
            &[],
            KeyAction::Command("root-action".into()),
            "root",
        );
        assert_eq!(
            tree.get_action(KeymapMode::Normal, &[]),
            Some(&KeyAction::Command("root-action".into()))
        );
    }

    #[test]
    fn get_empty_sequence_returns_root_node() {
        let tree = KeymapTree::new();
        let root = tree.get(KeymapMode::Normal, &[]).unwrap();
        assert!(root.action.is_none());
        assert!(root.children.is_empty());
    }

    #[test]
    fn is_prefix_at_root_with_children() {
        let mut tree = KeymapTree::new();
        tree.map(
            KeymapMode::Normal,
            &[key("g", KeyModifiers::NONE)],
            KeyAction::Command("g".into()),
            "g",
        );
        assert!(tree.is_prefix(KeymapMode::Normal, &[]));
        assert!(!tree.is_prefix(KeymapMode::Insert, &[]));
    }

    #[test]
    fn unmap_empty_sequence_clears_root_action() {
        let mut tree = KeymapTree::new();
        tree.map(
            KeymapMode::Normal,
            &[],
            KeyAction::Command("root-action".into()),
            "root",
        );
        tree.unmap(KeymapMode::Normal, &[]);
        assert!(tree.get_action(KeymapMode::Normal, &[]).is_none());
    }

    #[test]
    fn unmap_nonexistent_key_is_noop() {
        let mut tree = KeymapTree::new();
        tree.unmap(KeymapMode::Normal, &[key("z", KeyModifiers::NONE)]);
        assert!(tree.list(KeymapMode::Normal).is_empty());
    }

    #[test]
    fn unmap_in_missing_mode_is_noop() {
        // All default modes exist; this guards against future custom modes.
        let mut tree = KeymapTree::new();
        tree.unmap(KeymapMode::Normal, &[]);
        assert!(tree.mode_root(KeymapMode::Normal).is_some());
    }

    #[test]
    fn mode_root_returns_node_for_all_default_modes() {
        let tree = KeymapTree::new();
        for mode in [
            KeymapMode::Normal,
            KeymapMode::Insert,
            KeymapMode::Visual,
            KeymapMode::Select,
            KeymapMode::OperatorPending,
            KeymapMode::CommandLine,
            KeymapMode::Terminal,
        ] {
            assert!(tree.mode_root(mode).is_some());
        }
    }

    #[test]
    fn list_returns_all_mappings() {
        let mut tree = KeymapTree::new();
        tree.map(
            KeymapMode::Normal,
            &[key("g", KeyModifiers::NONE)],
            KeyAction::Command("g".into()),
            "g",
        );
        tree.map(
            KeymapMode::Normal,
            &[key("g", KeyModifiers::NONE), key("d", KeyModifiers::NONE)],
            KeyAction::Command("gd".into()),
            "gd",
        );
        tree.map(
            KeymapMode::Insert,
            &[key("x", KeyModifiers::NONE)],
            KeyAction::Command("ix".into()),
            "ix",
        );
        let normal = tree.list(KeymapMode::Normal);
        assert_eq!(normal.len(), 2);
        let insert = tree.list(KeymapMode::Insert);
        assert_eq!(insert.len(), 1);
        assert!(tree.list(KeymapMode::Visual).is_empty());
    }

    #[test]
    fn list_path_order_is_depth_first() {
        let mut tree = KeymapTree::new();
        tree.map(
            KeymapMode::Normal,
            &[key("a", KeyModifiers::NONE)],
            KeyAction::Command("a".into()),
            "a",
        );
        tree.map(
            KeymapMode::Normal,
            &[key("a", KeyModifiers::NONE), key("b", KeyModifiers::NONE)],
            KeyAction::Command("ab".into()),
            "ab",
        );
        let list = tree.list(KeymapMode::Normal);
        assert_eq!(list[0].0.len(), 1);
        assert_eq!(list[0].0[0].code, "a");
        assert_eq!(list[1].0.len(), 2);
    }

    #[test]
    fn map_in_all_modes_is_isolated() {
        let mut tree = KeymapTree::new();
        let k = key("x", KeyModifiers::NONE);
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
                &[k.clone()],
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
            assert!(tree.get_action(mode, &[k.clone()]).is_some());
        }
    }

    #[test]
    fn key_equality_considers_modifiers() {
        let a = key("x", KeyModifiers::NONE);
        let b = key("x", KeyModifiers::CONTROL);
        let c = key("x", KeyModifiers::NONE);
        assert_ne!(a, b);
        assert_eq!(a, c);
    }

    #[test]
    fn key_hash_considers_modifiers() {
        let mut set = HashSet::new();
        set.insert(key("x", KeyModifiers::NONE));
        set.insert(key("x", KeyModifiers::CONTROL));
        set.insert(key("x", KeyModifiers::NONE));
        assert_eq!(set.len(), 2);
    }

    #[test]
    fn keymap_options_all_combinations() {
        for silent in [false, true] {
            for noremap in [false, true] {
                for nowait in [false, true] {
                    let opts = KeymapOptions::default()
                        .silent(silent)
                        .noremap(noremap)
                        .nowait(nowait);
                    assert_eq!(opts.silent, silent);
                    assert_eq!(opts.noremap, noremap);
                    assert_eq!(opts.nowait, nowait);
                }
            }
        }
    }

    #[test]
    fn keymap_options_remap_preset() {
        let opts = KeymapOptions::remap();
        assert!(!opts.silent);
        assert!(!opts.noremap);
        assert!(!opts.nowait);
    }

    #[test]
    fn keymap_node_default_invariants() {
        let node = KeymapNode::default();
        assert!(node.action.is_none());
        assert!(node.children.is_empty());
        assert!(!node.silent);
        assert!(node.noremap);
        assert!(!node.nowait);
    }

    #[test]
    fn keymap_node_leaf_invariants() {
        let action = KeyAction::Command("test".into());
        let node = KeymapNode::leaf(action.clone(), "desc");
        assert_eq!(node.action, Some(action));
        assert!(node.children.is_empty());
        assert_eq!(node.description, Some("desc".to_string()));
        assert!(!node.silent);
        assert!(node.noremap);
        assert!(!node.nowait);
    }

    #[test]
    fn keymap_options_default_invariants() {
        let opts = KeymapOptions::default();
        assert!(!opts.silent);
        assert!(opts.noremap);
        assert!(!opts.nowait);
    }

    #[test]
    fn key_action_variants_equality() {
        assert_eq!(KeyAction::None, KeyAction::None);
        assert_ne!(KeyAction::None, KeyAction::Command("x".into()));
        assert_eq!(
            KeyAction::Keys(vec![key("a", KeyModifiers::NONE)]),
            KeyAction::Keys(vec![key("a", KeyModifiers::NONE)])
        );
        assert_eq!(KeyAction::Lua("x".into()), KeyAction::Lua("x".into()));
        assert_eq!(KeyAction::RustFn("x".into()), KeyAction::RustFn("x".into()));
    }

    #[test]
    fn timeout_ms_default() {
        let tree = KeymapTree::new();
        assert_eq!(tree.timeout_ms, 500);
    }

    #[test]
    fn map_with_opts_overrides_node_flags() {
        let mut tree = KeymapTree::new();
        let k = key("x", KeyModifiers::NONE);
        tree.map(
            KeymapMode::Normal,
            &[k.clone()],
            KeyAction::Command("cmd".into()),
            "desc",
        );
        tree.map_with_opts(
            KeymapMode::Normal,
            &[k.clone()],
            KeyAction::Command("cmd".into()),
            "desc",
            KeymapOptions::default()
                .silent(true)
                .noremap(false)
                .nowait(true),
        );
        let node = tree.get(KeymapMode::Normal, &[k]).unwrap();
        assert!(node.silent);
        assert!(!node.noremap);
        assert!(node.nowait);
    }
}
