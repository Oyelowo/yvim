//! Undo node type and graph operations.

use std::collections::HashMap;
use std::time::SystemTime;

use crate::types::{Change, UndoNodeId};

/// A node in the undo tree.
#[derive(Clone, Debug)]
pub struct UndoNode {
    pub id: UndoNodeId,
    pub parent: Option<UndoNodeId>,
    pub children: Vec<UndoNodeId>,
    pub change: Change,
    pub timestamp: SystemTime,
    pub seq: u64,
    /// Whether this node represents a save point.
    pub saved: bool,
}

pub(crate) fn is_ancestor_of(
    nodes: &HashMap<UndoNodeId, UndoNode>,
    ancestor: UndoNodeId,
    descendant: UndoNodeId,
) -> bool {
    let mut id = Some(descendant);
    while let Some(node_id) = id {
        if node_id == ancestor {
            return true;
        }
        id = nodes.get(&node_id).and_then(|n| n.parent);
    }
    false
}

pub(crate) fn is_descendant_of(
    nodes: &HashMap<UndoNodeId, UndoNode>,
    descendant: UndoNodeId,
    ancestor: UndoNodeId,
) -> bool {
    is_ancestor_of(nodes, ancestor, descendant)
}

pub(crate) fn is_parent_of(
    nodes: &HashMap<UndoNodeId, UndoNode>,
    parent: UndoNodeId,
    child: UndoNodeId,
) -> bool {
    nodes
        .get(&child)
        .and_then(|n| n.parent)
        .map(|p| p == parent)
        .unwrap_or(false)
}

/// Remove a node and all of its descendants from the graph.
///
/// Removing the whole subtree prevents dangling parent pointers in children that
/// would otherwise reference a deleted node.
pub(crate) fn remove_subtree(nodes: &mut HashMap<UndoNodeId, UndoNode>, id: UndoNodeId) -> usize {
    let mut removed = 0;
    let mut to_remove = vec![id];
    while let Some(node_id) = to_remove.pop() {
        if let Some(node) = nodes.remove(&node_id) {
            removed += 1;
            to_remove.extend(node.children.iter().copied());
            if let Some(parent) = node.parent.and_then(|p| nodes.get_mut(&p)) {
                parent.children.retain(|&c| c != node_id);
            }
        }
    }
    removed
}

#[cfg(test)]
mod tests;
