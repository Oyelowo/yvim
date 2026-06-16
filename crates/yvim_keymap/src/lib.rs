//! yvim_keymap — Keymap resolution and DSL.

pub mod error;
pub mod parser;
pub mod resolver;
pub mod types;

pub use error::KeymapError;
pub use parser::parse_key_sequence;
pub use resolver::{KeymapResolver, ResolveResult};
pub use types::{Key, KeyAction, KeymapMode, KeymapNode, KeymapOptions, KeymapTree};

#[cfg(test)]
mod tests {
    use super::*;
    use yvim_core::KeyModifiers;

    #[test]
    fn test_keymap_tree() {
        let mut tree = KeymapTree::new();
        let key = Key {
            code: "g".to_string(),
            modifiers: KeyModifiers::NONE,
        };
        let key2 = Key {
            code: "d".to_string(),
            modifiers: KeyModifiers::NONE,
        };
        tree.map(
            KeymapMode::Normal,
            &[key.clone(), key2.clone()],
            KeyAction::Command("goto_definition".to_string()),
            "Go to definition",
        );

        let node = tree.get(KeymapMode::Normal, &[key, key2]).unwrap();
        assert_eq!(node.description, Some("Go to definition".to_string()));
        assert!(matches!(node.action, Some(KeyAction::Command(_))));
    }

    #[test]
    fn test_keymap_unmap() {
        let mut tree = KeymapTree::new();
        let g = Key {
            code: "g".into(),
            modifiers: KeyModifiers::NONE,
        };
        let d = Key {
            code: "d".into(),
            modifiers: KeyModifiers::NONE,
        };
        tree.map(
            KeymapMode::Normal,
            &[g.clone(), d.clone()],
            KeyAction::Command("goto_definition".into()),
            "Go to definition",
        );
        assert!(
            tree.get(KeymapMode::Normal, &[g.clone(), d.clone()])
                .is_some()
        );
        tree.unmap(KeymapMode::Normal, &[g.clone(), d.clone()]);
        assert!(tree.get(KeymapMode::Normal, &[g, d]).is_none());
    }

    #[test]
    fn test_keymap_is_prefix() {
        let mut tree = KeymapTree::new();
        let g = Key {
            code: "g".into(),
            modifiers: KeyModifiers::NONE,
        };
        let d = Key {
            code: "d".into(),
            modifiers: KeyModifiers::NONE,
        };
        tree.map(
            KeymapMode::Normal,
            &[g.clone(), d.clone()],
            KeyAction::Command("goto_definition".into()),
            "Go to definition",
        );
        assert!(tree.is_prefix(KeymapMode::Normal, &[g.clone()]));
        assert!(!tree.is_prefix(KeymapMode::Normal, &[g.clone(), d.clone()]));
        assert!(!tree.is_prefix(
            KeymapMode::Normal,
            &[Key {
                code: "z".into(),
                modifiers: KeyModifiers::NONE,
            }]
        ));
    }

    #[test]
    fn test_keymap_list() {
        let mut tree = KeymapTree::new();
        let g = Key {
            code: "g".into(),
            modifiers: KeyModifiers::NONE,
        };
        tree.map(
            KeymapMode::Normal,
            &[g.clone()],
            KeyAction::Command("gg".into()),
            "Go to top",
        );
        let list = tree.list(KeymapMode::Normal);
        assert_eq!(list.len(), 1);
        assert_eq!(list[0].2, Some("Go to top"));
    }

    #[test]
    fn test_keymap_get_action() {
        let mut tree = KeymapTree::new();
        let g = Key {
            code: "g".into(),
            modifiers: KeyModifiers::NONE,
        };
        tree.map(
            KeymapMode::Normal,
            &[g.clone()],
            KeyAction::Command("gg".into()),
            "Go to top",
        );
        assert!(
            matches!(tree.get_action(KeymapMode::Normal, &[g.clone()]), Some(KeyAction::Command(s)) if s == "gg")
        );
        assert!(
            tree.get_action(
                KeymapMode::Normal,
                &[Key {
                    code: "z".into(),
                    modifiers: KeyModifiers::NONE,
                }]
            )
            .is_none()
        );
    }

    #[test]
    fn test_keymap_modes() {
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
            let list = tree.list(mode);
            assert!(list.is_empty());
        }
    }

    #[test]
    fn test_keymap_node_leaf() {
        let node = KeymapNode::leaf(KeyAction::Command("test".into()), "Test command");
        assert!(node.action.is_some());
        assert!(node.children.is_empty());
    }

    #[test]
    fn test_keymap_node_default() {
        let node = KeymapNode::default();
        assert!(node.action.is_none());
        assert!(node.children.is_empty());
        assert!(node.noremap);
    }

    #[test]
    fn test_key_clone() {
        let k1 = Key {
            code: "x".into(),
            modifiers: KeyModifiers::CONTROL,
        };
        let k2 = k1.clone();
        assert_eq!(k1, k2);
    }

    #[test]
    fn test_key_hash() {
        use std::collections::HashSet;
        let mut set = HashSet::new();
        set.insert(Key {
            code: "a".into(),
            modifiers: KeyModifiers::NONE,
        });
        set.insert(Key {
            code: "a".into(),
            modifiers: KeyModifiers::NONE,
        });
        assert_eq!(set.len(), 1);
    }

    #[test]
    fn test_map_with_opts_storage() {
        use crate::KeymapOptions;
        let mut tree = KeymapTree::new();
        let key = Key {
            code: "x".into(),
            modifiers: KeyModifiers::NONE,
        };
        tree.map_with_opts(
            KeymapMode::Normal,
            &[key.clone()],
            KeyAction::Command("cmd".into()),
            "desc",
            KeymapOptions::default()
                .silent(true)
                .noremap(false)
                .nowait(true),
        );
        let node = tree.get(KeymapMode::Normal, &[key]).unwrap();
        assert!(node.silent);
        assert!(!node.noremap);
        assert!(node.nowait);
    }

    #[test]
    fn test_default_map_flags() {
        let mut tree = KeymapTree::new();
        let key = Key {
            code: "x".into(),
            modifiers: KeyModifiers::NONE,
        };
        tree.map(
            KeymapMode::Normal,
            &[key.clone()],
            KeyAction::Command("cmd".into()),
            "desc",
        );
        let node = tree.get(KeymapMode::Normal, &[key]).unwrap();
        assert!(!node.silent);
        assert!(node.noremap);
        assert!(!node.nowait);
    }

    #[test]
    fn test_unmap_prefix_keeps_children() {
        let mut tree = KeymapTree::new();
        let g = Key {
            code: "g".into(),
            modifiers: KeyModifiers::NONE,
        };
        let d = Key {
            code: "d".into(),
            modifiers: KeyModifiers::NONE,
        };
        let c = Key {
            code: "c".into(),
            modifiers: KeyModifiers::NONE,
        };
        tree.map(
            KeymapMode::Normal,
            &[g.clone()],
            KeyAction::Command("g".into()),
            "g",
        );
        tree.map(
            KeymapMode::Normal,
            &[g.clone(), d.clone()],
            KeyAction::Command("gd".into()),
            "gd",
        );
        tree.map(
            KeymapMode::Normal,
            &[g.clone(), c.clone()],
            KeyAction::Command("gc".into()),
            "gc",
        );

        tree.unmap(KeymapMode::Normal, &[g.clone()]);
        assert!(tree.get(KeymapMode::Normal, &[g.clone()]).is_some());
        assert!(tree.get_action(KeymapMode::Normal, &[g.clone()]).is_none());
        assert!(
            tree.get_action(KeymapMode::Normal, &[g.clone(), d.clone()])
                .is_some()
        );
        assert!(
            tree.get_action(KeymapMode::Normal, &[g.clone(), c.clone()])
                .is_some()
        );
    }

    #[test]
    fn test_prefix_resolution_in_resolver() {
        use crate::{KeymapResolver, ResolveResult};
        let mut tree = KeymapTree::new();
        let g = Key {
            code: "g".into(),
            modifiers: KeyModifiers::NONE,
        };
        let d = Key {
            code: "d".into(),
            modifiers: KeyModifiers::NONE,
        };
        tree.map(
            KeymapMode::Normal,
            &[g.clone(), d.clone()],
            KeyAction::Command("goto_definition".into()),
            "Go to definition",
        );

        let mut resolver = KeymapResolver::new(&tree, KeymapMode::Normal);
        assert_eq!(resolver.feed(g.clone()), vec![ResolveResult::Pending]);
        assert_eq!(
            resolver.feed(d.clone()),
            vec![ResolveResult::Resolved(KeyAction::Command(
                "goto_definition".into()
            ))]
        );
    }

    #[test]
    fn tree_round_trip_mapping() {
        let mut tree = KeymapTree::new();
        let seq = vec![
            Key {
                code: "g".into(),
                modifiers: KeyModifiers::NONE,
            },
            Key {
                code: "d".into(),
                modifiers: KeyModifiers::CONTROL,
            },
        ];
        tree.map(
            KeymapMode::Normal,
            &seq,
            KeyAction::Command("cmd".into()),
            "desc",
        );
        let node = tree.get(KeymapMode::Normal, &seq).unwrap();
        assert_eq!(node.description, Some("desc".to_string()));
        assert!(matches!(node.action, Some(KeyAction::Command(_))));
    }

    #[test]
    fn list_contains_only_matching_mode() {
        let mut tree = KeymapTree::new();
        let key = Key {
            code: "x".into(),
            modifiers: KeyModifiers::NONE,
        };
        tree.map(
            KeymapMode::Normal,
            &[key.clone()],
            KeyAction::Command("n".into()),
            "n",
        );
        tree.map(
            KeymapMode::Insert,
            &[key.clone()],
            KeyAction::Command("i".into()),
            "i",
        );
        assert_eq!(tree.list(KeymapMode::Normal).len(), 1);
        assert_eq!(tree.list(KeymapMode::Insert).len(), 1);
        assert!(tree.list(KeymapMode::Visual).is_empty());
    }

    #[test]
    fn resolver_idle_feeds_no_match_as_keys() {
        use crate::{KeymapResolver, ResolveResult};
        let tree = KeymapTree::new();
        let mut resolver = KeymapResolver::new(&tree, KeymapMode::Normal);
        let key = Key {
            code: "z".into(),
            modifiers: KeyModifiers::SHIFT,
        };
        assert_eq!(
            resolver.feed(key.clone()),
            vec![ResolveResult::Keys(vec![key])]
        );
    }

    use quickcheck::{TestResult, quickcheck};

    #[test]
    fn prop_parse_key_sequence_does_not_panic() {
        fn prop(s: String, leader: String) -> TestResult {
            // Avoid deeply nested leader parsing that could blow the stack.
            if leader.len() > 20 {
                return TestResult::discard();
            }
            let _ = parse_key_sequence(&s, &leader);
            TestResult::passed()
        }
        quickcheck(prop as fn(String, String) -> TestResult);
    }

    #[test]
    fn prop_tree_list_len_is_consistent() {
        fn prop(actions: Vec<(u8, u8, u8)>) -> TestResult {
            let mut tree = KeymapTree::new();
            let mut unique = std::collections::HashSet::new();
            for (i, (a, b, c)) in actions.iter().enumerate() {
                // Include the index so every generated sequence is unique.
                let code = format!("{i:04x}{}{}{}", a % 26, b % 26, c % 26);
                let seq: Vec<Key> = code
                    .chars()
                    .map(|ch| Key {
                        code: ch.to_string(),
                        modifiers: KeyModifiers::NONE,
                    })
                    .collect();
                unique.insert(code);
                tree.map(
                    KeymapMode::Normal,
                    &seq,
                    KeyAction::Command(format!("cmd{i}")),
                    "desc",
                );
            }
            let list = tree.list(KeymapMode::Normal);
            // Every unique mapping appears exactly once.
            TestResult::from_bool(list.len() == unique.len())
        }
        quickcheck(prop as fn(Vec<(u8, u8, u8)>) -> TestResult);
    }
}
