//! yvim_ui_which_key — Key hint popup showing available keybindings.

pub mod node;
pub mod popup;
pub mod render;
pub mod tree;

pub use node::WhichKeyNode;
pub use popup::WhichKeyPopup;
pub use render::{HighlightStyle, RenderedLine, WhichKeyLayout};
pub use tree::{WhichKey, WhichKeyEntry};

#[cfg(test)]
mod tests {
    use std::collections::HashSet;
    use std::time::{Duration, Instant};

    use quickcheck::{TestResult, quickcheck};
    use unicode_width::UnicodeWidthStr;
    use yvim_core::KeyModifiers;
    use yvim_keymap::{Key, KeyAction, KeymapMode, KeymapTree};

    use super::*;

    #[test]
    fn test_which_key() {
        let mut wk = WhichKey::new();
        wk.register(&["g"], "Go to", None);
        wk.register(&["g", "d"], "Go to definition", Some("gd"));
        wk.register(&["g", "D"], "Go to declaration", Some("gD"));
        wk.register(&["g", "r"], "Go to references", Some("gr"));

        let entries = wk.push_key("g").unwrap();
        assert_eq!(entries.len(), 3);
        assert!(
            entries
                .iter()
                .any(|e| e.key == "d" && e.description == "Go to definition")
        );
    }

    #[test]
    fn test_which_key_back() {
        let mut wk = WhichKey::new();
        wk.register(&["g"], "Go to", None);
        wk.register(&["g", "d"], "Go to definition", Some("gd"));

        wk.push_key("g");
        let back = wk.back().unwrap();
        assert!(back.iter().any(|e| e.key == "g"));
    }

    #[test]
    fn test_which_key_hide() {
        let mut wk = WhichKey::new();
        wk.register(&["g"], "Go to", None);
        wk.register(&["g", "d"], "Go to definition", Some("gd"));
        wk.push_key("g");
        assert!(wk.is_visible());
        wk.hide();
        assert!(!wk.is_visible());
        assert!(wk.current_path.is_empty());
    }

    #[test]
    fn test_from_keymap_tree() {
        let mut tree = KeymapTree::new();
        let g = Key {
            code: "g".into(),
            modifiers: KeyModifiers::NONE,
        };
        let d = Key {
            code: "d".into(),
            modifiers: KeyModifiers::NONE,
        };
        let cx = Key {
            code: "x".into(),
            modifiers: KeyModifiers::CONTROL,
        };
        tree.map(
            KeymapMode::Normal,
            &[g.clone(), d.clone()],
            KeyAction::Command("goto_definition".into()),
            "Go to definition",
        );
        tree.map(
            KeymapMode::Normal,
            &[cx.clone()],
            KeyAction::Command("cut".into()),
            "Cut",
        );

        let wk = WhichKey::from_keymap_tree(&tree, KeymapMode::Normal);
        let entries = wk.current_entries().unwrap();
        assert_eq!(entries.len(), 2);
        assert!(entries.iter().any(|e| e.key == "g" && e.has_children));
        assert!(
            entries
                .iter()
                .any(|e| e.key == "C-x" && e.description == "Cut")
        );
    }

    #[test]
    fn test_mode_specific_trees() {
        let mut tree = KeymapTree::new();
        let g = Key {
            code: "g".into(),
            modifiers: KeyModifiers::NONE,
        };
        let i = Key {
            code: "i".into(),
            modifiers: KeyModifiers::NONE,
        };
        tree.map(
            KeymapMode::Normal,
            &[g.clone()],
            KeyAction::Command("gg".into()),
            "Go to top",
        );
        tree.map(
            KeymapMode::Insert,
            &[i.clone()],
            KeyAction::Command("insert_i".into()),
            "Insert mode i",
        );

        let normal = WhichKey::from_keymap_tree(&tree, KeymapMode::Normal);
        let insert = WhichKey::from_keymap_tree(&tree, KeymapMode::Insert);

        assert!(
            normal
                .current_entries()
                .unwrap()
                .iter()
                .any(|e| e.key == "g")
        );
        assert!(
            insert
                .current_entries()
                .unwrap()
                .iter()
                .any(|e| e.key == "i")
        );
    }

    #[test]
    fn test_group_label_from_keymap() {
        let mut tree = KeymapTree::new();
        let g = Key {
            code: "g".into(),
            modifiers: KeyModifiers::NONE,
        };
        let d = Key {
            code: "d".into(),
            modifiers: KeyModifiers::NONE,
        };
        // `g` is mapped as a prefix-only node with a description, so it becomes a group.
        tree.map(KeymapMode::Normal, &[g.clone()], KeyAction::None, "Go to");
        tree.map(
            KeymapMode::Normal,
            &[g.clone(), d.clone()],
            KeyAction::Command("goto_definition".into()),
            "Go to definition",
        );
        let wk = WhichKey::from_keymap_tree(&tree, KeymapMode::Normal);
        let g_entry = wk
            .current_entries()
            .unwrap()
            .into_iter()
            .find(|e| e.key == "g")
            .unwrap();
        assert!(g_entry.has_children);
        assert_eq!(g_entry.group_label, Some("Go to".to_string()));
    }

    #[test]
    fn test_render_which_key() {
        let mut wk = WhichKey::new();
        wk.register(&["g"], "Go to", None);
        wk.register(&["g", "d"], "Go to definition", Some("gd"));
        wk.push_key("g");

        let layout = WhichKeyLayout::default();
        let lines = layout.render_which_key(&wk, None);
        assert!(!lines.is_empty());
        let first_line_text: String = lines[0].iter().map(|(s, _)| s.as_str()).collect();
        assert!(first_line_text.contains("which-key"));

        // The second line should contain the key and description.
        let second_line_text: String = lines[1].iter().map(|(s, _)| s.as_str()).collect();
        assert!(second_line_text.contains("d"));
        assert!(second_line_text.contains("Go to definition"));
    }

    #[test]
    fn test_render_to_grid() {
        let mut wk = WhichKey::new();
        wk.register(&["g"], "Go to", None);
        wk.register(&["g", "d"], "Go to definition", Some("gd"));
        wk.push_key("g");

        let layout = WhichKeyLayout::default();
        let lines = layout.render_which_key(&wk, None);

        let mut grid = yvim_renderer::Grid::new(80, 24);
        grid.clear();
        WhichKeyLayout::draw_to_grid(&mut grid, &lines, 1, 1);

        assert_eq!(grid.get(1, 1).unwrap().ch, 'w');
        assert_eq!(grid.get(1, 2).unwrap().ch, 'h');
    }

    #[test]
    fn test_popup_timeout() {
        let mut wk = WhichKey::new();
        wk.register(&["g"], "Go to", None);
        wk.register(&["g", "d"], "Go to definition", Some("gd"));

        let mut popup = WhichKeyPopup::new(wk);
        popup.show_delay_ms = 100;

        let key = Key {
            code: "g".into(),
            modifiers: KeyModifiers::NONE,
        };
        assert!(popup.feed_key(key.clone()).is_none());
        assert!(!popup.is_visible());

        let now = Instant::now() + Duration::from_millis(100);
        assert!(popup.check_show(now));
        assert!(popup.is_visible());

        let entries = popup.current_entries().unwrap();
        assert_eq!(entries.len(), 1);
        assert_eq!(entries[0].key, "d");
    }

    #[test]
    fn test_popup_feed_updates_while_visible() {
        let mut wk = WhichKey::new();
        wk.register(&["g"], "Go to", None);
        wk.register(&["g", "d"], "Go to definition", Some("gd"));
        wk.register(&["g", "r"], "Go to references", Some("gr"));

        let mut popup = WhichKeyPopup::new(wk);
        popup.show_delay_ms = 0;

        let g = Key {
            code: "g".into(),
            modifiers: KeyModifiers::NONE,
        };
        let d = Key {
            code: "d".into(),
            modifiers: KeyModifiers::NONE,
        };

        popup.feed_key(g.clone());
        popup.check_show(Instant::now());
        assert!(popup.is_visible());

        // Feeding the leaf key resolves the mapping and hides the popup.
        assert!(popup.feed_key(d.clone()).is_none());
        assert!(!popup.is_visible());
    }

    #[test]
    fn test_prefix_navigation() {
        let mut wk = WhichKey::new();
        wk.register(&["g"], "Go to", None);
        wk.register(&["g", "d"], "Go to definition", Some("gd"));
        wk.register(&["g", "r"], "Go to references", Some("gr"));
        wk.register(&["z", "z"], "Center line", Some("zz"));

        let entries = wk.push_key("g").unwrap();
        assert_eq!(entries.len(), 2);

        assert!(wk.navigate_to(&["g", "d"]).is_none()); // leaf hides popup
        assert!(!wk.is_visible());

        let entries = wk.navigate_to(&["g"]).unwrap();
        assert_eq!(entries.len(), 2);
    }

    #[test]
    fn test_group_label_manual() {
        let mut root = WhichKeyNode::new("");
        let mut g = WhichKeyNode::new("g").with_group_label("goto");
        g.add_child(WhichKeyNode::new("d").with_description("Go to definition"));
        root.add_child(g);

        let mut wk = WhichKey::new();
        wk.root = root;

        let entries = wk.show_root();
        assert_eq!(entries.len(), 1);
        assert_eq!(entries[0].group_label, Some("goto".to_string()));
        assert!(entries[0].has_children);
        assert_eq!(entries[0].description, "goto");
    }

    #[test]
    fn prop_rendered_lines_within_max_height() {
        fn prop(entries: Vec<(String, String)>, max_height: u8) -> bool {
            let max_height = max_height.max(1) as usize;
            let entries: Vec<_> = entries
                .into_iter()
                .map(|(k, d)| WhichKeyEntry::new(k, d))
                .collect();
            let layout = WhichKeyLayout {
                max_height,
                show_title: false,
                ..WhichKeyLayout::default()
            };
            let lines = layout.render(&entries, &[], None);
            lines.len() <= max_height
        }
        quickcheck(prop as fn(Vec<(String, String)>, u8) -> bool);
    }

    #[test]
    fn prop_format_entry_width_matches_text_width() {
        fn prop(key: String, desc: String) -> TestResult {
            // Avoid keys/descriptions that contain control characters or newlines
            // which would distort the rendered layout assumptions.
            if key.contains('\n') || desc.contains('\n') {
                return TestResult::discard();
            }
            let entry = WhichKeyEntry::new(key, desc);
            let layout = WhichKeyLayout::default();
            let rendered = layout.format_entry(&entry);
            let expected = format!(
                "{}{}{}",
                entry.display_key, layout.separator, entry.description
            );
            TestResult::from_bool(rendered.width == expected.width())
        }
        quickcheck(prop as fn(String, String) -> TestResult);
    }

    #[test]
    fn prop_navigate_to_registered_prefix_returns_children() {
        fn prop(sequences: Vec<Vec<char>>) -> TestResult {
            // Build a tree from single-character key sequences.
            let mut wk = WhichKey::new();
            let mut seen: HashSet<Vec<String>> = HashSet::new();
            for seq in &sequences {
                if seq.is_empty() {
                    continue;
                }
                let keys: Vec<String> = seq.iter().map(|c| c.to_string()).collect();
                seen.insert(keys.clone());
                wk.register(
                    &keys.iter().map(|s| s.as_str()).collect::<Vec<_>>(),
                    "desc",
                    None,
                );
            }

            // Pick every prefix that has at least one registered extension.
            let mut prefixes: Vec<Vec<String>> = Vec::new();
            for seq in &seen {
                for len in 1..seq.len() {
                    let prefix = seq[..len].to_vec();
                    if seen
                        .iter()
                        .any(|s| s.starts_with(&prefix) && s.len() > prefix.len())
                    {
                        prefixes.push(prefix);
                    }
                }
            }
            if prefixes.is_empty() {
                return TestResult::discard();
            }

            for prefix in prefixes {
                let path: Vec<&str> = prefix.iter().map(|s| s.as_str()).collect();
                let entries = wk.navigate_to(&path);
                if entries.is_none() {
                    return TestResult::failed();
                }
                let entries = entries.unwrap();
                if entries.is_empty() {
                    return TestResult::failed();
                }
                // Entries must be sorted by key.
                let keys: Vec<_> = entries.iter().map(|e| e.key.clone()).collect();
                let mut sorted = keys.clone();
                sorted.sort();
                if keys != sorted {
                    return TestResult::failed();
                }
            }
            TestResult::passed()
        }
        quickcheck(prop as fn(Vec<Vec<char>>) -> TestResult);
    }

    #[test]
    fn prop_popup_hide_clears_pending() {
        fn prop(sequences: Vec<Vec<char>>) -> TestResult {
            let mut wk = WhichKey::new();
            for seq in &sequences {
                if seq.is_empty() {
                    continue;
                }
                let keys: Vec<String> = seq.iter().map(|c| c.to_string()).collect();
                wk.register(
                    &keys.iter().map(|s| s.as_str()).collect::<Vec<_>>(),
                    "desc",
                    None,
                );
            }
            let mut popup = WhichKeyPopup::new(wk);
            popup.show_delay_ms = 0;

            for seq in sequences.iter().take(3) {
                if seq.is_empty() {
                    continue;
                }
                let code = seq[0].to_string();
                popup.feed_key(Key {
                    code,
                    modifiers: KeyModifiers::NONE,
                });
                popup.check_show(Instant::now());
            }
            popup.hide();
            TestResult::from_bool(popup.pending_keys.is_empty() && !popup.is_visible())
        }
        quickcheck(prop as fn(Vec<Vec<char>>) -> TestResult);
    }
}
