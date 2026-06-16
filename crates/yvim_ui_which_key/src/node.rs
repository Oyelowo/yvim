//! Individual nodes in a which-key tree.

use std::collections::HashMap;

/// A node in the which-key tree.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct WhichKeyNode {
    /// Key that reaches this node (display form, e.g. "g" or "C-x").
    pub key: String,
    /// Display form of the key. Usually the same as `key`.
    pub display_key: String,
    /// Human-readable description of this node.
    pub description: Option<String>,
    /// Child nodes keyed by the next key.
    pub children: HashMap<String, WhichKeyNode>,
    /// Action bound at this node, if any.
    pub action: Option<String>,
    /// Group label used when this node is a prefix with children.
    pub group_label: Option<String>,
}

impl WhichKeyNode {
    /// Create a node for the given key.
    pub fn new(key: impl Into<String>) -> Self {
        let key = key.into();
        Self {
            key: key.clone(),
            display_key: key,
            description: None,
            children: HashMap::new(),
            action: None,
            group_label: None,
        }
    }

    /// Set the description.
    #[must_use]
    pub fn with_description(mut self, desc: impl Into<String>) -> Self {
        self.description = Some(desc.into());
        self
    }

    /// Set the bound action.
    #[must_use]
    pub fn with_action(mut self, action: impl Into<String>) -> Self {
        self.action = Some(action.into());
        self
    }

    /// Set the group label shown for prefix nodes.
    #[must_use]
    pub fn with_group_label(mut self, label: impl Into<String>) -> Self {
        self.group_label = Some(label.into());
        self
    }

    /// Add a child node.
    pub fn add_child(&mut self, node: WhichKeyNode) {
        self.children.insert(node.key.clone(), node);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn new_sets_key_and_display_key() {
        let node = WhichKeyNode::new("g");
        assert_eq!(node.key, "g");
        assert_eq!(node.display_key, "g");
        assert!(node.description.is_none());
        assert!(node.children.is_empty());
        assert!(node.action.is_none());
        assert!(node.group_label.is_none());
    }

    #[test]
    fn new_accepts_empty_key() {
        let node = WhichKeyNode::new("");
        assert_eq!(node.key, "");
        assert_eq!(node.display_key, "");
    }

    #[test]
    fn with_description_sets_description() {
        let node = WhichKeyNode::new("d").with_description("Go to definition");
        assert_eq!(node.description, Some("Go to definition".to_string()));
    }

    #[test]
    fn with_action_sets_action() {
        let node = WhichKeyNode::new("d").with_action("goto_definition");
        assert_eq!(node.action, Some("goto_definition".to_string()));
    }

    #[test]
    fn with_group_label_sets_group_label() {
        let node = WhichKeyNode::new("g").with_group_label("goto");
        assert_eq!(node.group_label, Some("goto".to_string()));
    }

    #[test]
    fn builder_chain_preserves_all_fields() {
        let node = WhichKeyNode::new("d")
            .with_description("Desc")
            .with_action("act")
            .with_group_label("group");
        assert_eq!(node.description, Some("Desc".to_string()));
        assert_eq!(node.action, Some("act".to_string()));
        assert_eq!(node.group_label, Some("group".to_string()));
    }

    #[test]
    fn add_child_stores_child() {
        let mut root = WhichKeyNode::new("");
        let child = WhichKeyNode::new("g");
        root.add_child(child);
        assert!(root.children.contains_key("g"));
    }

    #[test]
    fn add_child_overwrites_existing() {
        let mut root = WhichKeyNode::new("");
        root.add_child(WhichKeyNode::new("g").with_description("first"));
        root.add_child(WhichKeyNode::new("g").with_description("second"));
        assert_eq!(
            root.children.get("g").unwrap().description,
            Some("second".to_string())
        );
    }

    #[test]
    fn clone_and_equality() {
        let a = WhichKeyNode::new("g").with_description("Go");
        let b = a.clone();
        assert_eq!(a, b);
    }
}
