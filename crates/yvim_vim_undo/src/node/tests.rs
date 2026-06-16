use std::collections::HashMap;
use std::time::SystemTime;

use crate::node::{UndoNode, is_ancestor_of, is_descendant_of, is_parent_of, remove_subtree};
use crate::types::{Change, UndoNodeId};

fn node(id: u64, parent: Option<u64>, children: Vec<u64>) -> UndoNode {
    UndoNode {
        id: UndoNodeId(id),
        parent: parent.map(UndoNodeId),
        children: children.into_iter().map(UndoNodeId).collect(),
        change: Change::Compound(Vec::new()),
        timestamp: SystemTime::UNIX_EPOCH,
        seq: id,
        saved: false,
    }
}

fn build_map(nodes: Vec<UndoNode>) -> HashMap<UndoNodeId, UndoNode> {
    nodes.into_iter().map(|n| (n.id, n)).collect()
}

#[test]
fn ancestor_reflexive_and_transitive() {
    let nodes = build_map(vec![
        node(0, None, vec![1]),
        node(1, Some(0), vec![2]),
        node(2, Some(1), vec![]),
    ]);
    assert!(is_ancestor_of(&nodes, UndoNodeId(0), UndoNodeId(2)));
    assert!(is_ancestor_of(&nodes, UndoNodeId(1), UndoNodeId(2)));
    assert!(is_ancestor_of(&nodes, UndoNodeId(2), UndoNodeId(2)));
    assert!(!is_ancestor_of(&nodes, UndoNodeId(2), UndoNodeId(1)));
    assert!(!is_ancestor_of(&nodes, UndoNodeId(2), UndoNodeId(0)));
}

#[test]
fn descendant_is_inverse_of_ancestor() {
    let nodes = build_map(vec![
        node(0, None, vec![1]),
        node(1, Some(0), vec![2]),
        node(2, Some(1), vec![]),
    ]);
    assert!(is_descendant_of(&nodes, UndoNodeId(2), UndoNodeId(0)));
    assert!(is_descendant_of(&nodes, UndoNodeId(2), UndoNodeId(1)));
    assert!(is_descendant_of(&nodes, UndoNodeId(0), UndoNodeId(0)));
    assert!(!is_descendant_of(&nodes, UndoNodeId(0), UndoNodeId(2)));
}

#[test]
fn parent_of_only_direct() {
    let nodes = build_map(vec![
        node(0, None, vec![1, 2]),
        node(1, Some(0), vec![3]),
        node(2, Some(0), vec![]),
        node(3, Some(1), vec![]),
    ]);
    assert!(is_parent_of(&nodes, UndoNodeId(0), UndoNodeId(1)));
    assert!(is_parent_of(&nodes, UndoNodeId(0), UndoNodeId(2)));
    assert!(is_parent_of(&nodes, UndoNodeId(1), UndoNodeId(3)));
    assert!(!is_parent_of(&nodes, UndoNodeId(0), UndoNodeId(3)));
    assert!(!is_parent_of(&nodes, UndoNodeId(1), UndoNodeId(2)));
}

#[test]
fn remove_subtree_leaf_updates_parent() {
    let mut nodes = build_map(vec![
        node(0, None, vec![1, 2]),
        node(1, Some(0), vec![]),
        node(2, Some(0), vec![]),
    ]);
    assert_eq!(remove_subtree(&mut nodes, UndoNodeId(1)), 1);
    assert!(!nodes.contains_key(&UndoNodeId(1)));
    let root = nodes.get(&UndoNodeId(0)).unwrap();
    assert_eq!(root.children, vec![UndoNodeId(2)]);
}

#[test]
fn remove_subtree_removes_descendants() {
    let mut nodes = build_map(vec![
        node(0, None, vec![1]),
        node(1, Some(0), vec![2, 3]),
        node(2, Some(1), vec![]),
        node(3, Some(1), vec![]),
    ]);
    assert_eq!(remove_subtree(&mut nodes, UndoNodeId(1)), 3);
    assert_eq!(nodes.len(), 1);
    assert!(nodes.contains_key(&UndoNodeId(0)));
}

#[test]
fn remove_subtree_root_removes_everything() {
    let mut nodes = build_map(vec![
        node(0, None, vec![1]),
        node(1, Some(0), vec![2]),
        node(2, Some(1), vec![]),
    ]);
    assert_eq!(remove_subtree(&mut nodes, UndoNodeId(0)), 3);
    assert!(nodes.is_empty());
}

#[test]
fn remove_subtree_nonexistent_returns_zero() {
    let mut nodes = build_map(vec![node(0, None, vec![1]), node(1, Some(0), vec![])]);
    assert_eq!(remove_subtree(&mut nodes, UndoNodeId(99)), 0);
    assert_eq!(nodes.len(), 2);
}

#[test]
fn remove_subtree_does_not_leave_dangling_parents() {
    let mut nodes = build_map(vec![
        node(0, None, vec![1]),
        node(1, Some(0), vec![2]),
        node(2, Some(1), vec![]),
        node(3, Some(0), vec![]),
    ]);
    remove_subtree(&mut nodes, UndoNodeId(1));
    for node in nodes.values() {
        if let Some(parent) = node.parent {
            assert!(nodes.contains_key(&parent));
        }
    }
}
