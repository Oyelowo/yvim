//! Interactive keymap resolver with timeout and `nowait` support.

use std::time::{Duration, Instant};

use crate::types::{Key, KeyAction, KeymapMode, KeymapNode, KeymapTree};

/// Result of feeding a key into [`KeymapResolver`].
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ResolveResult {
    /// A mapping resolved to an action.
    Resolved(KeyAction),
    /// The resolver is waiting for more keys.
    Pending,
    /// Keys should be handled as normal input.
    Keys(Vec<Key>),
}

/// Resolves incoming keys against a [`KeymapTree`].
pub struct KeymapResolver<'a> {
    tree: &'a KeymapTree,
    mode: KeymapMode,
    /// Keys typed so far that still match a prefix of at least one mapping.
    pending: Vec<Key>,
    /// Node reached by `pending` in the current mode's tree.
    current: &'a KeymapNode,
    /// Optional instant at which the pending sequence should time out.
    deadline: Option<Instant>,
}

impl<'a> KeymapResolver<'a> {
    /// Create a resolver for the given mode.
    pub fn new(tree: &'a KeymapTree, mode: KeymapMode) -> Self {
        let current = tree.mode_root(mode).expect("mode exists");
        Self {
            tree,
            mode,
            pending: Vec::new(),
            current,
            deadline: None,
        }
    }

    /// Return the mode this resolver is bound to.
    #[must_use]
    pub const fn mode(&self) -> KeymapMode {
        self.mode
    }

    /// Return the currently pending keys.
    #[must_use]
    pub fn pending_keys(&self) -> &[Key] {
        &self.pending
    }

    /// Return the current timeout deadline, if any.
    #[must_use]
    pub const fn deadline(&self) -> Option<Instant> {
        self.deadline
    }

    /// Explicitly set or clear the timeout deadline.
    pub fn set_timeout_deadline(&mut self, deadline: Option<Instant>) {
        self.deadline = deadline;
    }

    /// Reset the resolver to the idle state.
    fn reset(&mut self) {
        self.pending.clear();
        self.current = self.tree.mode_root(self.mode).expect("mode exists");
        self.deadline = None;
    }

    /// Feed a single key and return any results produced.
    ///
    /// The method returns a vector because a single physical key can both
    /// complete one mapping and then start/complete another when the mapping
    /// is a prefix of a longer one that does not match.
    pub fn feed(&mut self, key: Key) -> Vec<ResolveResult> {
        let mut results = Vec::new();

        match self.current.children.get(&key) {
            Some(node) => {
                self.pending.push(key);
                self.current = node;

                // `nowait` immediately resolves even if the node is a prefix.
                if node.nowait && node.action.is_some() {
                    let action = node.action.clone().unwrap();
                    results.push(ResolveResult::Resolved(action));
                    self.reset();
                    return results;
                }

                // Leaf mapping: action and no children.
                if node.action.is_some() && node.children.is_empty() {
                    let action = node.action.clone().unwrap();
                    results.push(ResolveResult::Resolved(action));
                    self.reset();
                    return results;
                }

                // Ambiguous: the current node is itself a mapping and also a prefix.
                // Set a deadline based on the configured timeout.
                self.deadline = Some(Instant::now() + Duration::from_millis(self.tree.timeout_ms));
                results.push(ResolveResult::Pending);
            }
            None => {
                // No child matches the next key.
                if self.current.action.is_some() {
                    // Resolve the mapping at the current node first, then feed
                    // the unmatched key again from the root.
                    let action = self.current.action.clone().unwrap();
                    results.push(ResolveResult::Resolved(action));
                    self.reset();
                    results.extend(self.feed(key));
                } else {
                    let mut keys = std::mem::take(&mut self.pending);
                    keys.push(key);
                    self.reset();
                    results.push(ResolveResult::Keys(keys));
                }
            }
        }

        results
    }

    /// Check whether the pending sequence has timed out.
    ///
    /// If the deadline has been reached, the pending keys are returned as a
    /// normal key sequence and the resolver is reset.
    pub fn check_timeout(&mut self, now: Instant) -> Option<Vec<Key>> {
        if let Some(deadline) = self.deadline
            && now >= deadline
        {
            let keys = std::mem::take(&mut self.pending);
            self.reset();
            return Some(keys);
        }
        None
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::types::{KeymapOptions, KeymapTree};
    use yvim_core::KeyModifiers;

    fn key(code: &str, modifiers: KeyModifiers) -> Key {
        Key {
            code: code.to_string(),
            modifiers,
        }
    }

    #[test]
    fn resolver_resolves_simple_mapping() {
        let mut tree = KeymapTree::new();
        tree.map(
            KeymapMode::Normal,
            &[key("g", KeyModifiers::NONE)],
            KeyAction::Command("top".into()),
            "go to top",
        );
        let mut resolver = KeymapResolver::new(&tree, KeymapMode::Normal);
        assert_eq!(
            resolver.feed(key("g", KeyModifiers::NONE)),
            vec![ResolveResult::Resolved(KeyAction::Command("top".into()))]
        );
    }

    #[test]
    fn resolver_waits_for_prefix() {
        let mut tree = KeymapTree::new();
        tree.map(
            KeymapMode::Normal,
            &[key("g", KeyModifiers::NONE), key("g", KeyModifiers::NONE)],
            KeyAction::Command("top".into()),
            "go to top",
        );
        let mut resolver = KeymapResolver::new(&tree, KeymapMode::Normal);
        assert_eq!(
            resolver.feed(key("g", KeyModifiers::NONE)),
            vec![ResolveResult::Pending]
        );
        assert_eq!(
            resolver.feed(key("g", KeyModifiers::NONE)),
            vec![ResolveResult::Resolved(KeyAction::Command("top".into()))]
        );
    }

    #[test]
    fn resolver_returns_keys_on_no_match() {
        let mut tree = KeymapTree::new();
        tree.map(
            KeymapMode::Normal,
            &[key("g", KeyModifiers::NONE), key("g", KeyModifiers::NONE)],
            KeyAction::Command("top".into()),
            "go to top",
        );
        let mut resolver = KeymapResolver::new(&tree, KeymapMode::Normal);
        assert_eq!(
            resolver.feed(key("g", KeyModifiers::NONE)),
            vec![ResolveResult::Pending]
        );
        assert_eq!(
            resolver.feed(key("z", KeyModifiers::NONE)),
            vec![ResolveResult::Keys(vec![
                key("g", KeyModifiers::NONE),
                key("z", KeyModifiers::NONE)
            ])]
        );
    }

    #[test]
    fn resolver_resolves_prefix_mapping_when_unmatched() {
        let mut tree = KeymapTree::new();
        tree.map(
            KeymapMode::Normal,
            &[key("g", KeyModifiers::NONE)],
            KeyAction::Command("prefix-g".into()),
            "prefix g",
        );
        tree.map(
            KeymapMode::Normal,
            &[key("g", KeyModifiers::NONE), key("g", KeyModifiers::NONE)],
            KeyAction::Command("top".into()),
            "go to top",
        );
        let mut resolver = KeymapResolver::new(&tree, KeymapMode::Normal);
        assert_eq!(
            resolver.feed(key("g", KeyModifiers::NONE)),
            vec![ResolveResult::Pending]
        );
        // "gz" does not match "gg", so "g" resolves and "z" is returned as keys.
        assert_eq!(
            resolver.feed(key("z", KeyModifiers::NONE)),
            vec![
                ResolveResult::Resolved(KeyAction::Command("prefix-g".into())),
                ResolveResult::Keys(vec![key("z", KeyModifiers::NONE)])
            ]
        );
    }

    #[test]
    fn resolver_nowait_immediate() {
        let mut tree = KeymapTree::new();
        tree.map_with_opts(
            KeymapMode::Normal,
            &[key("g", KeyModifiers::NONE)],
            KeyAction::Command("nowait-g".into()),
            "nowait g",
            KeymapOptions::default().nowait(true),
        );
        tree.map(
            KeymapMode::Normal,
            &[key("g", KeyModifiers::NONE), key("g", KeyModifiers::NONE)],
            KeyAction::Command("top".into()),
            "go to top",
        );
        let mut resolver = KeymapResolver::new(&tree, KeymapMode::Normal);
        // The single "g" mapping is nowait, so it resolves immediately even
        // though "gg" also exists.
        assert_eq!(
            resolver.feed(key("g", KeyModifiers::NONE)),
            vec![ResolveResult::Resolved(KeyAction::Command(
                "nowait-g".into()
            ))]
        );
    }

    #[test]
    fn resolver_timeout_returns_pending_keys() {
        let mut tree = KeymapTree::new();
        tree.map(
            KeymapMode::Normal,
            &[key("g", KeyModifiers::NONE), key("g", KeyModifiers::NONE)],
            KeyAction::Command("top".into()),
            "go to top",
        );
        let mut resolver = KeymapResolver::new(&tree, KeymapMode::Normal);
        assert_eq!(
            resolver.feed(key("g", KeyModifiers::NONE)),
            vec![ResolveResult::Pending]
        );
        let deadline = Instant::now();
        resolver.set_timeout_deadline(Some(deadline));
        assert_eq!(
            resolver.check_timeout(deadline),
            Some(vec![key("g", KeyModifiers::NONE)])
        );
        assert!(resolver.pending_keys().is_empty());
        assert!(resolver.deadline().is_none());
    }

    #[test]
    fn resolver_timeout_not_yet_expired() {
        let mut tree = KeymapTree::new();
        tree.map(
            KeymapMode::Normal,
            &[key("g", KeyModifiers::NONE), key("g", KeyModifiers::NONE)],
            KeyAction::Command("top".into()),
            "go to top",
        );
        let mut resolver = KeymapResolver::new(&tree, KeymapMode::Normal);
        resolver.feed(key("g", KeyModifiers::NONE));
        let now = Instant::now();
        resolver.set_timeout_deadline(Some(now + Duration::from_millis(100)));
        assert_eq!(resolver.check_timeout(now), None);
        assert_eq!(resolver.pending_keys(), &[key("g", KeyModifiers::NONE)]);
    }

    #[test]
    fn resolver_reset_after_resolve_clears_pending() {
        let mut tree = KeymapTree::new();
        tree.map(
            KeymapMode::Normal,
            &[key("g", KeyModifiers::NONE), key("d", KeyModifiers::NONE)],
            KeyAction::Command("goto-definition".into()),
            "go to definition",
        );
        let mut resolver = KeymapResolver::new(&tree, KeymapMode::Normal);
        assert_eq!(
            resolver.feed(key("g", KeyModifiers::NONE)),
            vec![ResolveResult::Pending]
        );
        assert_eq!(
            resolver.feed(key("d", KeyModifiers::NONE)),
            vec![ResolveResult::Resolved(KeyAction::Command(
                "goto-definition".into()
            ))]
        );
        assert!(resolver.pending_keys().is_empty());
    }

    #[test]
    fn resolver_feed_no_match_no_pending() {
        let tree = KeymapTree::new();
        let mut resolver = KeymapResolver::new(&tree, KeymapMode::Normal);
        assert_eq!(
            resolver.feed(key("z", KeyModifiers::NONE)),
            vec![ResolveResult::Keys(vec![key("z", KeyModifiers::NONE)])]
        );
        assert!(resolver.pending_keys().is_empty());
    }

    #[test]
    fn resolver_resolves_then_continues() {
        let mut tree = KeymapTree::new();
        tree.map(
            KeymapMode::Normal,
            &[key("g", KeyModifiers::NONE)],
            KeyAction::Command("g".into()),
            "g",
        );
        tree.map(
            KeymapMode::Normal,
            &[key("d", KeyModifiers::NONE)],
            KeyAction::Command("d".into()),
            "d",
        );
        let mut resolver = KeymapResolver::new(&tree, KeymapMode::Normal);
        assert_eq!(
            resolver.feed(key("g", KeyModifiers::NONE)),
            vec![ResolveResult::Resolved(KeyAction::Command("g".into()))]
        );
        assert_eq!(
            resolver.feed(key("d", KeyModifiers::NONE)),
            vec![ResolveResult::Resolved(KeyAction::Command("d".into()))]
        );
    }

    #[test]
    fn resolver_nowait_with_none_action_resolves() {
        // KeyAction::None is a valid action value; nowait still resolves it.
        let mut tree = KeymapTree::new();
        tree.map_with_opts(
            KeymapMode::Normal,
            &[key("g", KeyModifiers::NONE)],
            KeyAction::None,
            "no-action",
            KeymapOptions::default().nowait(true),
        );
        tree.map(
            KeymapMode::Normal,
            &[key("g", KeyModifiers::NONE), key("g", KeyModifiers::NONE)],
            KeyAction::Command("gg".into()),
            "gg",
        );
        let mut resolver = KeymapResolver::new(&tree, KeymapMode::Normal);
        assert_eq!(
            resolver.feed(key("g", KeyModifiers::NONE)),
            vec![ResolveResult::Resolved(KeyAction::None)]
        );
    }

    #[test]
    fn resolver_ambiguous_prefix_sets_deadline() {
        let mut tree = KeymapTree::new();
        tree.map(
            KeymapMode::Normal,
            &[key("g", KeyModifiers::NONE)],
            KeyAction::Command("g".into()),
            "g",
        );
        tree.map(
            KeymapMode::Normal,
            &[key("g", KeyModifiers::NONE), key("g", KeyModifiers::NONE)],
            KeyAction::Command("gg".into()),
            "gg",
        );
        let mut resolver = KeymapResolver::new(&tree, KeymapMode::Normal);
        assert!(resolver.deadline().is_none());
        let result = resolver.feed(key("g", KeyModifiers::NONE));
        assert_eq!(result, vec![ResolveResult::Pending]);
        assert!(resolver.deadline().is_some());
        assert_eq!(resolver.pending_keys().len(), 1);
    }

    #[test]
    fn resolver_check_timeout_no_deadline() {
        let tree = KeymapTree::new();
        let mut resolver = KeymapResolver::new(&tree, KeymapMode::Normal);
        assert_eq!(resolver.check_timeout(Instant::now()), None);
    }

    #[test]
    fn resolver_timeout_then_feed_is_from_root() {
        let mut tree = KeymapTree::new();
        tree.map(
            KeymapMode::Normal,
            &[key("g", KeyModifiers::NONE), key("g", KeyModifiers::NONE)],
            KeyAction::Command("gg".into()),
            "gg",
        );
        tree.map(
            KeymapMode::Normal,
            &[key("d", KeyModifiers::NONE)],
            KeyAction::Command("d".into()),
            "d",
        );
        let mut resolver = KeymapResolver::new(&tree, KeymapMode::Normal);
        resolver.feed(key("g", KeyModifiers::NONE));
        let now = Instant::now();
        resolver.set_timeout_deadline(Some(now));
        assert_eq!(
            resolver.check_timeout(now),
            Some(vec![key("g", KeyModifiers::NONE)])
        );
        // After timeout, the resolver is back at the root.
        assert_eq!(
            resolver.feed(key("d", KeyModifiers::NONE)),
            vec![ResolveResult::Resolved(KeyAction::Command("d".into()))]
        );
    }

    #[test]
    fn resolver_mode_accessor() {
        let tree = KeymapTree::new();
        let resolver = KeymapResolver::new(&tree, KeymapMode::Visual);
        assert_eq!(resolver.mode(), KeymapMode::Visual);
    }

    #[test]
    fn resolver_pending_keys_accessor() {
        let mut tree = KeymapTree::new();
        tree.map(
            KeymapMode::Normal,
            &[key("g", KeyModifiers::NONE), key("d", KeyModifiers::NONE)],
            KeyAction::Command("gd".into()),
            "gd",
        );
        let mut resolver = KeymapResolver::new(&tree, KeymapMode::Normal);
        resolver.feed(key("g", KeyModifiers::NONE));
        assert_eq!(resolver.pending_keys(), &[key("g", KeyModifiers::NONE)]);
    }

    #[test]
    fn resolver_action_variants_resolve() {
        for (action, label) in [
            (KeyAction::Keys(vec![key("a", KeyModifiers::NONE)]), "Keys"),
            (KeyAction::Lua("print(1)".into()), "Lua"),
            (KeyAction::RustFn("my_fn".into()), "RustFn"),
        ] {
            let mut tree = KeymapTree::new();
            tree.map(
                KeymapMode::Normal,
                &[key("x", KeyModifiers::NONE)],
                action.clone(),
                label,
            );
            let mut resolver = KeymapResolver::new(&tree, KeymapMode::Normal);
            assert_eq!(
                resolver.feed(key("x", KeyModifiers::NONE)),
                vec![ResolveResult::Resolved(action)]
            );
        }
    }

    #[test]
    fn resolver_none_action_variant_resolves() {
        // KeyAction::None is still a Some(action), so it resolves rather than
        // being returned as raw keys.
        let mut tree = KeymapTree::new();
        tree.map(
            KeymapMode::Normal,
            &[key("x", KeyModifiers::NONE)],
            KeyAction::None,
            "none",
        );
        let mut resolver = KeymapResolver::new(&tree, KeymapMode::Normal);
        assert_eq!(
            resolver.feed(key("x", KeyModifiers::NONE)),
            vec![ResolveResult::Resolved(KeyAction::None)]
        );
    }

    #[test]
    fn resolver_multiple_prefixes() {
        let mut tree = KeymapTree::new();
        tree.map(
            KeymapMode::Normal,
            &[key("g", KeyModifiers::NONE), key("d", KeyModifiers::NONE)],
            KeyAction::Command("gd".into()),
            "gd",
        );
        tree.map(
            KeymapMode::Normal,
            &[key("g", KeyModifiers::NONE), key("c", KeyModifiers::NONE)],
            KeyAction::Command("gc".into()),
            "gc",
        );
        let mut resolver = KeymapResolver::new(&tree, KeymapMode::Normal);
        assert_eq!(
            resolver.feed(key("g", KeyModifiers::NONE)),
            vec![ResolveResult::Pending]
        );
        assert_eq!(
            resolver.feed(key("d", KeyModifiers::NONE)),
            vec![ResolveResult::Resolved(KeyAction::Command("gd".into()))]
        );
    }

    #[test]
    fn resolver_options_do_not_affect_resolution() {
        let mut tree = KeymapTree::new();
        tree.map_with_opts(
            KeymapMode::Normal,
            &[key("x", KeyModifiers::NONE)],
            KeyAction::Command("cmd".into()),
            "desc",
            KeymapOptions::default().silent(true).noremap(false),
        );
        let mut resolver = KeymapResolver::new(&tree, KeymapMode::Normal);
        assert_eq!(
            resolver.feed(key("x", KeyModifiers::NONE)),
            vec![ResolveResult::Resolved(KeyAction::Command("cmd".into()))]
        );
    }

    #[test]
    fn resolver_resolves_complete_mappings_independently() {
        let mut tree = KeymapTree::new();
        tree.map(
            KeymapMode::Normal,
            &[key("g", KeyModifiers::NONE)],
            KeyAction::Command("g".into()),
            "g",
        );
        tree.map(
            KeymapMode::Normal,
            &[key("d", KeyModifiers::NONE)],
            KeyAction::Command("d".into()),
            "d",
        );
        let mut resolver = KeymapResolver::new(&tree, KeymapMode::Normal);
        assert_eq!(
            resolver.feed(key("g", KeyModifiers::NONE)),
            vec![ResolveResult::Resolved(KeyAction::Command("g".into()))]
        );
        assert_eq!(
            resolver.feed(key("d", KeyModifiers::NONE)),
            vec![ResolveResult::Resolved(KeyAction::Command("d".into()))]
        );
    }
}
