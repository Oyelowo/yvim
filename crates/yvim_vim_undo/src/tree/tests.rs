use super::*;
use quickcheck::{Arbitrary, Gen, quickcheck};

#[test]
fn test_push_undo_redo() {
    let mut tree = UndoTree::new();
    tree.push(Change::Insert {
        pos: 0,
        text: "hello".to_string(),
    });
    tree.push(Change::Insert {
        pos: 5,
        text: " world".to_string(),
    });
    assert_eq!(tree.current_seq(), 2);
    tree.undo();
    assert_eq!(tree.current_seq(), 1);
    tree.redo();
    assert_eq!(tree.current_seq(), 2);
}

#[test]
fn test_branching() {
    let mut tree = UndoTree::new();
    tree.push(Change::Insert {
        pos: 0,
        text: "A".to_string(),
    });
    tree.push(Change::Insert {
        pos: 1,
        text: "B".to_string(),
    });
    tree.undo();
    tree.push(Change::Insert {
        pos: 1,
        text: "C".to_string(),
    });
    let a_node = tree
        .nodes
        .values()
        .find(|n| matches!(&n.change, Change::Insert { text, .. } if text == "A"))
        .unwrap();
    assert_eq!(a_node.children.len(), 2);
}

#[test]
fn test_apply_change() {
    let mut s = String::from("hello world");
    let change = Change::Replace {
        pos: 6,
        old_text: "world".to_string(),
        new_text: "Rust".to_string(),
    };
    change.apply_to_string(&mut s);
    assert_eq!(s, "hello Rust");
}

#[test]
fn test_saved_state() {
    let mut tree = UndoTree::new();
    tree.push(Change::Insert {
        pos: 0,
        text: "x".to_string(),
    });
    tree.mark_saved();
    assert!(tree.is_saved());
    tree.push(Change::Insert {
        pos: 1,
        text: "y".to_string(),
    });
    assert!(!tree.is_saved());
    tree.undo();
    assert!(tree.is_saved());
}

#[test]
fn test_undo_redo_all() {
    let mut tree = UndoTree::new();
    tree.push(Change::Insert {
        pos: 0,
        text: "a".to_string(),
    });
    tree.push(Change::Insert {
        pos: 1,
        text: "b".to_string(),
    });
    tree.push(Change::Insert {
        pos: 2,
        text: "c".to_string(),
    });
    assert_eq!(tree.current_seq(), 3);
    tree.undo_all();
    assert_eq!(tree.current_seq(), 0);
    tree.redo_all();
    assert_eq!(tree.current_seq(), 3);
}

#[test]
fn test_goto() {
    let mut tree = UndoTree::new();
    tree.push(Change::Insert {
        pos: 0,
        text: "a".to_string(),
    });
    let node1 = tree.current();
    tree.push(Change::Insert {
        pos: 1,
        text: "b".to_string(),
    });
    tree.goto(node1);
    assert_eq!(tree.current_seq(), 1);
}

#[test]
fn test_reverse() {
    let insert = Change::Insert {
        pos: 0,
        text: "hello".to_string(),
    };
    let reversed = insert.reverse();
    assert!(matches!(reversed, Change::Delete { pos: 0, old_text } if old_text == "hello"));
}

#[test]
fn test_compound_reverse() {
    let compound = Change::Compound(vec![
        Change::Insert {
            pos: 0,
            text: "a".to_string(),
        },
        Change::Insert {
            pos: 1,
            text: "b".to_string(),
        },
    ]);
    let reversed = compound.reverse();
    match reversed {
        Change::Compound(changes) => {
            assert_eq!(changes.len(), 2);
            assert!(matches!(&changes[0], Change::Delete { old_text, .. } if old_text == "b"));
            assert!(matches!(&changes[1], Change::Delete { old_text, .. } if old_text == "a"));
        }
        _ => panic!("Expected Compound"),
    }
}

#[test]
fn test_changes_to_current() {
    let mut tree = UndoTree::new();
    tree.push(Change::Insert {
        pos: 0,
        text: "a".to_string(),
    });
    tree.push(Change::Insert {
        pos: 1,
        text: "b".to_string(),
    });
    let changes = tree.changes_to_current();
    assert_eq!(changes.len(), 2);
}

#[test]
fn test_prune_removes_unrelated_branches() {
    let mut tree = UndoTree::with_capacity(6);
    // Build a tree with a branch we can prune:
    // root -> a -> b -> c (main chain)
    //        \-> d (side branch, will be pruned)
    tree.push(Change::Insert {
        pos: 0,
        text: "a".to_string(),
    }); // seq 1
    tree.push(Change::Insert {
        pos: 1,
        text: "b".to_string(),
    }); // seq 2
    tree.push(Change::Insert {
        pos: 2,
        text: "c".to_string(),
    }); // seq 3
    tree.undo(); // back to b (seq 2)
    tree.undo(); // back to a (seq 1)
    tree.push(Change::Insert {
        pos: 1,
        text: "d".to_string(),
    }); // seq 4, branch from a
    // Now current is on branch d. Main chain nodes a,b,c are ancestors — kept.
    // We need a node that's neither ancestor nor descendant of current.
    // Go back to root and create another unrelated branch.
    tree.undo(); // back to a
    tree.undo(); // back to root
    tree.push(Change::Insert {
        pos: 0,
        text: "e".to_string(),
    }); // seq 5, from root
    // Now current is e. Nodes a, d are on a different branch (not ancestors of e, not descendants).
    // But root is ancestor of e. Let's push more to exceed capacity.
    tree.push(Change::Insert {
        pos: 1,
        text: "f".to_string(),
    }); // seq 6
    tree.push(Change::Insert {
        pos: 2,
        text: "g".to_string(),
    }); // seq 7 -> triggers prune
    // Prune should remove some nodes not on the e-f-g ancestor chain.
    assert!(
        tree.len() <= 6,
        "expected <= 6 nodes after prune, got {}",
        tree.len()
    );
}

#[test]
fn test_prune_does_not_leave_dangling_parents() {
    let mut tree = UndoTree::with_capacity(4);
    // root -> a -> b -> c (main)
    //        \-> d -> e (side, will be pruned)
    tree.push(Change::Insert {
        pos: 0,
        text: "a".to_string(),
    });
    tree.push(Change::Insert {
        pos: 1,
        text: "b".to_string(),
    });
    tree.push(Change::Insert {
        pos: 2,
        text: "c".to_string(),
    });
    tree.undo();
    tree.undo();
    tree.push(Change::Insert {
        pos: 1,
        text: "d".to_string(),
    });
    tree.push(Change::Insert {
        pos: 2,
        text: "e".to_string(),
    });
    // current is e on d-e branch. Need unrelated branch from root.
    tree.undo();
    tree.undo();
    tree.undo(); // root
    tree.push(Change::Insert {
        pos: 0,
        text: "f".to_string(),
    });
    // Push until prune triggers; the a-d-e subtree should be removed entirely.
    tree.push(Change::Insert {
        pos: 1,
        text: "g".to_string(),
    });
    tree.push(Change::Insert {
        pos: 2,
        text: "h".to_string(),
    });

    for node in tree.nodes.values() {
        if let Some(parent) = node.parent {
            assert!(
                tree.nodes.contains_key(&parent),
                "node {:?} has dangling parent {:?}",
                node.id,
                parent
            );
        }
    }
}

#[test]
fn test_serialize_roundtrip() {
    let mut tree = UndoTree::new();
    tree.push(Change::Insert {
        pos: 0,
        text: "hello".to_string(),
    });
    tree.push(Change::Replace {
        pos: 0,
        old_text: "hello".to_string(),
        new_text: "world".to_string(),
    });
    tree.push(Change::Compound(vec![Change::Insert {
        pos: 5,
        text: "!".to_string(),
    }]));

    let temp = std::env::temp_dir().join("yvim_undo_test.json");
    tree.set_persistent_path(temp.clone());
    tree.save_persistent().unwrap();

    let mut tree2 = UndoTree::new();
    tree2.set_persistent_path(temp.clone());
    tree2.load_persistent().unwrap();

    assert_eq!(tree2.current_seq(), tree.current_seq());
    assert_eq!(tree2.len(), tree.len());

    std::fs::remove_file(temp).ok();
}

#[test]
fn test_redo_returns_along_same_branch() {
    let mut tree = UndoTree::new();
    tree.push(Change::Insert {
        pos: 0,
        text: "A".to_string(),
    });
    tree.push(Change::Insert {
        pos: 1,
        text: "B".to_string(),
    });
    tree.undo();
    tree.push(Change::Insert {
        pos: 1,
        text: "C".to_string(),
    });
    // Current is now on the C branch.
    let c_seq = tree.current_seq();
    tree.undo();
    tree.undo(); // back to root
    // Redo should follow the C branch, not the B branch.
    tree.redo();
    assert_eq!(tree.current_seq(), 1);
    tree.redo();
    assert_eq!(tree.current_seq(), c_seq);
}

#[test]
fn test_redo_all_replays_exact_path() {
    let mut tree = UndoTree::new();
    tree.push(Change::Insert {
        pos: 0,
        text: "a".to_string(),
    });
    tree.push(Change::Insert {
        pos: 1,
        text: "b".to_string(),
    });
    tree.push(Change::Insert {
        pos: 2,
        text: "c".to_string(),
    });
    let original = tree.current_seq();
    tree.undo_all();
    tree.redo_all();
    assert_eq!(tree.current_seq(), original);
}

#[test]
fn test_new_change_clears_redo_path() {
    let mut tree = UndoTree::new();
    tree.push(Change::Insert {
        pos: 0,
        text: "a".to_string(),
    });
    tree.push(Change::Insert {
        pos: 1,
        text: "b".to_string(),
    });
    tree.undo();
    // A new edit from here should discard the redo path to "b".
    tree.push(Change::Insert {
        pos: 1,
        text: "c".to_string(),
    });
    tree.undo();
    tree.undo(); // root
    tree.redo();
    assert_eq!(tree.current_seq(), 1);
    tree.redo();
    // Should be "c", not "b".
    let node = tree.get(tree.current()).unwrap();
    assert!(matches!(&node.change, Change::Insert { text, .. } if text == "c"));
}

#[test]
fn test_undo_redo_with_empty_tree() {
    let mut tree = UndoTree::new();
    assert!(tree.undo().is_none());
    assert!(tree.redo().is_none());
}

#[derive(Debug, Clone)]
enum RawOp {
    Insert {
        pos: usize,
        text: String,
    },
    Delete {
        pos: usize,
        len: usize,
    },
    Replace {
        pos: usize,
        len: usize,
        text: String,
    },
}

fn gen_ascii(g: &mut Gen) -> String {
    let len = usize::arbitrary(g) % 16;
    (0..len)
        .map(|_| (b'a' + (u8::arbitrary(g) % 26)) as char)
        .collect()
}

impl Arbitrary for RawOp {
    fn arbitrary(g: &mut Gen) -> Self {
        let kind = u8::arbitrary(g) % 3;
        match kind {
            0 => RawOp::Insert {
                pos: usize::arbitrary(g),
                text: gen_ascii(g),
            },
            1 => RawOp::Delete {
                pos: usize::arbitrary(g),
                len: (usize::arbitrary(g) % 16) + 1,
            },
            _ => RawOp::Replace {
                pos: usize::arbitrary(g),
                len: (usize::arbitrary(g) % 16) + 1,
                text: gen_ascii(g),
            },
        }
    }
}

fn apply_op(s: &mut String, op: &RawOp) -> Change {
    let len_chars = s.chars().count();
    match op {
        RawOp::Insert { pos, text } => {
            let pos = if len_chars == 0 {
                0
            } else {
                pos % (len_chars + 1)
            };
            let change = Change::Insert {
                pos,
                text: text.clone(),
            };
            change.apply_to_string(s);
            change
        }
        RawOp::Delete { pos, len } => {
            if len_chars == 0 {
                let change = Change::Delete {
                    pos: 0,
                    old_text: String::new(),
                };
                change.apply_to_string(s);
                return change;
            }
            let pos = pos % len_chars;
            let max_len = len_chars - pos;
            let len = if max_len == 0 { 0 } else { 1 + (len % max_len) };
            let old_text: String = s.chars().skip(pos).take(len).collect();
            let change = Change::Delete {
                pos,
                old_text: old_text.clone(),
            };
            change.apply_to_string(s);
            change
        }
        RawOp::Replace { pos, len, text } => {
            if len_chars == 0 {
                let change = Change::Replace {
                    pos: 0,
                    old_text: String::new(),
                    new_text: text.clone(),
                };
                change.apply_to_string(s);
                return change;
            }
            let pos = pos % len_chars;
            let max_len = len_chars - pos;
            let len = if max_len == 0 { 0 } else { 1 + (len % max_len) };
            let old_text: String = s.chars().skip(pos).take(len).collect();
            let change = Change::Replace {
                pos,
                old_text,
                new_text: text.clone(),
            };
            change.apply_to_string(s);
            change
        }
    }
}

quickcheck! {
    fn changes_to_current_reconstructs_state(initial: String, ops: Vec<RawOp>) -> bool {
        let mut tree = UndoTree::new();
        let mut expected = initial.clone();
        for op in &ops {
            let change = apply_op(&mut expected, op);
            tree.push(change);
        }

        let mut actual = initial;
        for change in tree.changes_to_current() {
            change.apply_to_string(&mut actual);
        }

        actual == expected && tree.current_seq() == ops.len() as u64
    }

    fn undo_all_then_redo_all_returns_to_original(ops: Vec<RawOp>) -> bool {
        let mut tree = UndoTree::new();
        let mut scratch = String::new();
        for op in &ops {
            let change = apply_op(&mut scratch, op);
            tree.push(change);
        }
        let original_seq = tree.current_seq();
        tree.undo_all();
        tree.redo_all();
        tree.current_seq() == original_seq
    }
}

#[test]
fn new_tree_has_root_saved_and_seq_zero() {
    let tree = UndoTree::new();
    assert_eq!(tree.current_seq(), 0);
    assert!(tree.is_saved());
    assert!(tree.is_empty());
}

#[test]
fn len_includes_root() {
    let mut tree = UndoTree::new();
    assert_eq!(tree.len(), 1);
    tree.push(Change::Insert {
        pos: 0,
        text: "a".to_string(),
    });
    assert_eq!(tree.len(), 2);
}

#[test]
fn undo_n_and_redo_n_counts() {
    let mut tree = UndoTree::new();
    for i in 0..5 {
        tree.push(Change::Insert {
            pos: i,
            text: "x".to_string(),
        });
    }
    assert_eq!(tree.current_seq(), 5);
    let undone = tree.undo_n(2);
    assert_eq!(undone.len(), 2);
    assert_eq!(tree.current_seq(), 3);
    let redone = tree.redo_n(1);
    assert_eq!(redone.len(), 1);
    assert_eq!(tree.current_seq(), 4);
}

#[test]
fn undo_n_exceeds_root_stops_at_root() {
    let mut tree = UndoTree::new();
    tree.push(Change::Insert {
        pos: 0,
        text: "a".to_string(),
    });
    let undone = tree.undo_n(10);
    assert_eq!(undone.len(), 1);
    assert_eq!(tree.current_seq(), 0);
}

#[test]
fn redo_n_exceeds_leaves_stops_at_leaf() {
    let mut tree = UndoTree::new();
    tree.push(Change::Insert {
        pos: 0,
        text: "a".to_string(),
    });
    tree.undo();
    let redone = tree.redo_n(10);
    assert_eq!(redone.len(), 1);
    assert_eq!(tree.current_seq(), 1);
}

#[test]
fn undo_all_returns_changes_in_order() {
    let mut tree = UndoTree::new();
    tree.push(Change::Insert {
        pos: 0,
        text: "a".to_string(),
    });
    tree.push(Change::Insert {
        pos: 1,
        text: "b".to_string(),
    });
    let changes = tree.undo_all();
    assert_eq!(changes.len(), 2);
    assert!(matches!(&changes[0], Change::Insert { text, .. } if text == "b"));
    assert!(matches!(&changes[1], Change::Insert { text, .. } if text == "a"));
}

#[test]
fn goto_invalid_id_leaves_current_unchanged() {
    let mut tree = UndoTree::new();
    tree.push(Change::Insert {
        pos: 0,
        text: "a".to_string(),
    });
    let before = tree.current();
    assert!(tree.goto(UndoNodeId(999)).is_none());
    assert_eq!(tree.current(), before);
}

#[test]
fn goto_root_clears_redo_path() {
    let mut tree = UndoTree::new();
    tree.push(Change::Insert {
        pos: 0,
        text: "a".to_string(),
    });
    tree.push(Change::Insert {
        pos: 1,
        text: "b".to_string(),
    });
    tree.undo();
    tree.goto(tree.root());
    tree.redo();
    assert_eq!(tree.current_seq(), 1);
}

#[test]
fn push_after_goto_branches() {
    let mut tree = UndoTree::new();
    tree.push(Change::Insert {
        pos: 0,
        text: "a".to_string(),
    });
    tree.push(Change::Insert {
        pos: 1,
        text: "b".to_string(),
    });
    let first = tree.current();
    tree.undo();
    let second = tree.current();
    tree.push(Change::Insert {
        pos: 1,
        text: "c".to_string(),
    });
    assert_ne!(tree.current(), first);
    let parent = tree.get(tree.current()).unwrap().parent.unwrap();
    assert_eq!(parent, second);
}

#[test]
fn persistent_save_load_without_path_is_ok() {
    let tree = UndoTree::new();
    assert!(tree.save_persistent().is_ok());
    let mut tree = UndoTree::new();
    assert!(tree.load_persistent().is_ok());
}

#[test]
fn persistent_load_missing_file_fails() {
    let mut tree = UndoTree::new();
    tree.set_persistent_path(std::path::PathBuf::from("/definitely/does/not/exist.json"));
    assert!(tree.load_persistent().is_err());
}

#[test]
fn persistent_load_invalid_json_fails() {
    let temp = std::env::temp_dir().join("yvim_undo_invalid.json");
    std::fs::write(&temp, b"not json").unwrap();
    let mut tree = UndoTree::new();
    tree.set_persistent_path(temp.clone());
    assert!(tree.load_persistent().is_err());
    std::fs::remove_file(temp).ok();
}

#[test]
fn persistent_path_survives_load() {
    let mut tree = UndoTree::new();
    tree.push(Change::Insert {
        pos: 0,
        text: "persist".to_string(),
    });
    let temp = std::env::temp_dir().join("yvim_undo_path_test.json");
    tree.set_persistent_path(temp.clone());
    tree.save_persistent().unwrap();

    let mut tree2 = UndoTree::new();
    tree2.set_persistent_path(temp.clone());
    tree2.load_persistent().unwrap();
    assert_eq!(tree2.current_seq(), tree.current_seq());
    assert!(tree2.save_persistent().is_ok());

    std::fs::remove_file(temp).ok();
}

#[test]
fn saved_state_survives_serialize() {
    let mut tree = UndoTree::new();
    tree.push(Change::Insert {
        pos: 0,
        text: "x".to_string(),
    });
    tree.mark_saved();
    assert!(tree.is_saved());

    let temp = std::env::temp_dir().join("yvim_undo_saved.json");
    tree.set_persistent_path(temp.clone());
    tree.save_persistent().unwrap();

    let mut tree2 = UndoTree::new();
    tree2.set_persistent_path(temp.clone());
    tree2.load_persistent().unwrap();
    assert!(tree2.is_saved());

    std::fs::remove_file(temp).ok();
}

#[test]
fn deserialize_preserves_branching() {
    let mut tree = UndoTree::new();
    tree.push(Change::Insert {
        pos: 0,
        text: "a".to_string(),
    });
    tree.push(Change::Insert {
        pos: 1,
        text: "b".to_string(),
    });
    tree.undo();
    tree.push(Change::Insert {
        pos: 1,
        text: "c".to_string(),
    });

    let temp = std::env::temp_dir().join("yvim_undo_branch.json");
    tree.set_persistent_path(temp.clone());
    tree.save_persistent().unwrap();

    let mut tree2 = UndoTree::new();
    tree2.set_persistent_path(temp.clone());
    tree2.load_persistent().unwrap();

    let a_node = tree2
        .nodes()
        .values()
        .find(|n| matches!(&n.change, Change::Insert { text, .. } if text == "a"))
        .unwrap();
    assert_eq!(a_node.children.len(), 2);

    std::fs::remove_file(temp).ok();
}

#[test]
fn prune_keeps_current_and_root_and_ancestors() {
    let mut tree = UndoTree::with_capacity(5);
    // root -> a -> b -> c (current will be c)
    tree.push(Change::Insert {
        pos: 0,
        text: "a".to_string(),
    });
    tree.push(Change::Insert {
        pos: 1,
        text: "b".to_string(),
    });
    tree.push(Change::Insert {
        pos: 2,
        text: "c".to_string(),
    });
    // Create a side branch that will be pruned.
    tree.undo();
    tree.undo();
    tree.push(Change::Insert {
        pos: 1,
        text: "d".to_string(),
    });
    tree.undo();
    tree.undo(); // root
    // Grow an unrelated chain from root to trigger pruning.
    tree.push(Change::Insert {
        pos: 0,
        text: "x".to_string(),
    });
    tree.push(Change::Insert {
        pos: 1,
        text: "y".to_string(),
    });
    tree.push(Change::Insert {
        pos: 2,
        text: "z".to_string(),
    });

    assert!(tree.len() <= tree.max_nodes);
    assert!(tree.get(tree.root()).is_some());
    assert!(tree.get(tree.current()).is_some());

    for node in tree.nodes().values() {
        if let Some(parent) = node.parent {
            assert!(tree.get(parent).is_some());
        }
    }
}

#[test]
fn prune_then_redo_follows_remaining_child() {
    let mut tree = UndoTree::with_capacity(4);
    tree.push(Change::Insert {
        pos: 0,
        text: "a".to_string(),
    });
    tree.push(Change::Insert {
        pos: 1,
        text: "b".to_string(),
    });
    tree.undo();
    tree.undo(); // root

    // Push an unrelated chain from root; this prunes the a-b branch.
    tree.push(Change::Insert {
        pos: 0,
        text: "x".to_string(),
    });
    tree.push(Change::Insert {
        pos: 1,
        text: "y".to_string(),
    });
    tree.push(Change::Insert {
        pos: 2,
        text: "z".to_string(),
    });

    // After pruning, the remaining redo path from root should lead to x.
    tree.undo_all();
    tree.redo();
    let node = tree.get(tree.current()).unwrap();
    assert!(matches!(&node.change, Change::Insert { text, .. } if text == "x"));
}

#[test]
fn changes_to_current_at_root_is_empty() {
    let tree = UndoTree::new();
    assert!(tree.changes_to_current().is_empty());
}

#[test]
fn get_missing_returns_none() {
    let tree = UndoTree::new();
    assert!(tree.get(UndoNodeId(999)).is_none());
}

#[test]
fn push_compound_change() {
    let mut tree = UndoTree::new();
    tree.push(Change::Compound(vec![
        Change::Insert {
            pos: 0,
            text: "h".to_string(),
        },
        Change::Insert {
            pos: 1,
            text: "i".to_string(),
        },
    ]));
    assert_eq!(tree.current_seq(), 1);
    assert_eq!(tree.changes_to_current().len(), 1);
}

#[test]
fn seq_increments_monotonically_across_branches() {
    let mut tree = UndoTree::new();
    tree.push(Change::Insert {
        pos: 0,
        text: "a".to_string(),
    });
    tree.undo();
    tree.push(Change::Insert {
        pos: 0,
        text: "b".to_string(),
    });
    let a = tree
        .nodes()
        .values()
        .find(|n| matches!(&n.change, Change::Insert { text, .. } if text == "a"))
        .unwrap();
    let b = tree
        .nodes()
        .values()
        .find(|n| matches!(&n.change, Change::Insert { text, .. } if text == "b"))
        .unwrap();
    assert!(b.seq > a.seq);
}

#[test]
fn time_travel_backward_and_forward() {
    let mut tree = UndoTree::new();
    tree.push(Change::Insert {
        pos: 0,
        text: "a".to_string(),
    });
    tree.push(Change::Insert {
        pos: 1,
        text: "b".to_string(),
    });
    tree.push(Change::Insert {
        pos: 2,
        text: "c".to_string(),
    });
    tree.time_travel_backward(2);
    assert_eq!(tree.current_seq(), 1);
    tree.time_travel_forward(1);
    assert_eq!(tree.current_seq(), 2);
}

#[test]
fn max_nodes_zero_does_not_panic() {
    let mut tree = UndoTree::with_capacity(0);
    tree.push(Change::Insert {
        pos: 0,
        text: "a".to_string(),
    });
    assert_eq!(tree.len(), 2);
}

#[test]
fn redo_after_goto_follows_first_child() {
    let mut tree = UndoTree::new();
    tree.push(Change::Insert {
        pos: 0,
        text: "a".to_string(),
    });
    tree.push(Change::Insert {
        pos: 1,
        text: "b".to_string(),
    });
    tree.goto(tree.root());
    tree.redo();
    let node = tree.get(tree.current()).unwrap();
    assert!(matches!(&node.change, Change::Insert { text, .. } if text == "a"));
}
