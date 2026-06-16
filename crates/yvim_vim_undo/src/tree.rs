//! The undo tree with branching history.

use std::collections::HashMap;
use std::time::SystemTime;

use crate::node::{UndoNode, is_ancestor_of, is_descendant_of, is_parent_of, remove_subtree};
use crate::serialize::{SerializedUndoTree, deserialize_tree, serialize_tree};
use crate::types::{Change, UndoNodeId};

/// Undo tree with branching history.
pub struct UndoTree {
    pub(crate) nodes: HashMap<UndoNodeId, UndoNode>,
    current: UndoNodeId,
    root: UndoNodeId,
    next_id: u64,
    next_seq: u64,
    max_nodes: usize,
    /// Path for persistent undo storage.
    persistent_path: Option<std::path::PathBuf>,
    /// Stack of nodes we moved away from via undo, used to replay the exact path with redo.
    redo_stack: Vec<UndoNodeId>,
}

impl Default for UndoTree {
    fn default() -> Self {
        Self::new()
    }
}

impl UndoTree {
    pub fn new() -> Self {
        Self::with_capacity(10000)
    }

    pub fn with_capacity(max: usize) -> Self {
        let root_id = UndoNodeId(0);
        let root = UndoNode {
            id: root_id,
            parent: None,
            children: Vec::new(),
            change: Change::Compound(Vec::new()),
            timestamp: SystemTime::now(),
            seq: 0,
            saved: true,
        };
        let mut nodes = HashMap::new();
        nodes.insert(root_id, root);
        Self {
            nodes,
            current: root_id,
            root: root_id,
            next_id: 1,
            next_seq: 1,
            max_nodes: max,
            persistent_path: None,
            redo_stack: Vec::new(),
        }
    }

    pub(crate) fn from_parts(
        nodes: HashMap<UndoNodeId, UndoNode>,
        current: UndoNodeId,
        root: UndoNodeId,
        next_id: u64,
        next_seq: u64,
    ) -> Self {
        Self {
            nodes,
            current,
            root,
            next_id,
            next_seq,
            max_nodes: 10000,
            persistent_path: None,
            redo_stack: Vec::new(),
        }
    }

    pub(crate) fn nodes(&self) -> &HashMap<UndoNodeId, UndoNode> {
        &self.nodes
    }

    pub fn current(&self) -> UndoNodeId {
        self.current
    }

    pub(crate) fn root(&self) -> UndoNodeId {
        self.root
    }

    pub(crate) fn next_id(&self) -> u64 {
        self.next_id
    }

    pub(crate) fn next_seq(&self) -> u64 {
        self.next_seq
    }

    /// Record a new change. Creates a new node branching from current.
    pub fn push(&mut self, change: Change) -> UndoNodeId {
        let id = UndoNodeId(self.next_id);
        self.next_id += 1;
        let seq = self.next_seq;
        self.next_seq += 1;

        let node = UndoNode {
            id,
            parent: Some(self.current),
            children: Vec::new(),
            change,
            timestamp: SystemTime::now(),
            seq,
            saved: false,
        };

        if let Some(parent) = self.nodes.get_mut(&self.current) {
            parent.children.push(id);
        }

        self.nodes.insert(id, node);
        self.current = id;
        self.redo_stack.clear();
        self.prune_if_needed();
        id
    }

    /// Undo one step: move to parent.
    pub fn undo(&mut self) -> Option<&Change> {
        let current = self.nodes.get(&self.current)?;
        let parent_id = current.parent?;
        self.redo_stack.push(self.current);
        self.current = parent_id;
        Some(&current.change)
    }

    /// Redo one step: move to the next node on the redo path if available, otherwise to the first child.
    pub fn redo(&mut self) -> Option<&Change> {
        let target = self.next_redo_target()?;
        self.current = target;
        let child = self.nodes.get(&target)?;
        Some(&child.change)
    }

    /// Go to a specific node by ID.
    pub fn goto(&mut self, id: UndoNodeId) -> Option<&Change> {
        if self.nodes.contains_key(&id) {
            self.current = id;
            self.redo_stack.clear();
            self.nodes.get(&id).map(|n| &n.change)
        } else {
            None
        }
    }

    /// Go back N steps.
    pub fn undo_n(&mut self, n: usize) -> Vec<Change> {
        let mut changes = Vec::new();
        for _ in 0..n {
            if let Some(node_id) = self.nodes.get(&self.current).and_then(|n| n.parent) {
                let current_node = self.nodes.get(&self.current).unwrap();
                changes.push(current_node.change.clone());
                self.redo_stack.push(self.current);
                self.current = node_id;
            } else {
                break;
            }
        }
        changes
    }

    /// Go forward N steps.
    pub fn redo_n(&mut self, n: usize) -> Vec<Change> {
        let mut changes = Vec::new();
        for _ in 0..n {
            let target = self.next_redo_target();
            if let Some(target) = target {
                let child = self.nodes.get(&target).unwrap();
                changes.push(child.change.clone());
                self.current = target;
            } else {
                break;
            }
        }
        changes
    }

    /// Move backward by time (g-).
    pub fn time_travel_backward(&mut self, count: usize) -> Vec<Change> {
        self.undo_n(count)
    }

    /// Move forward by time (g+).
    pub fn time_travel_forward(&mut self, count: usize) -> Vec<Change> {
        self.redo_n(count)
    }

    /// Go to the oldest node.
    pub fn undo_all(&mut self) -> Vec<Change> {
        let mut changes = Vec::new();
        while let Some(node_id) = self.nodes.get(&self.current).and_then(|n| n.parent) {
            let current_node = self.nodes.get(&self.current).unwrap();
            changes.push(current_node.change.clone());
            self.redo_stack.push(self.current);
            self.current = node_id;
        }
        changes
    }

    /// Go to the newest node by replaying the redo path.
    pub fn redo_all(&mut self) -> Vec<Change> {
        let mut changes = Vec::new();
        while let Some(target) = self.next_redo_target() {
            let child = self.nodes.get(&target).unwrap();
            changes.push(child.change.clone());
            self.current = target;
        }
        changes
    }

    pub fn current_seq(&self) -> u64 {
        self.nodes.get(&self.current).map(|n| n.seq).unwrap_or(0)
    }

    pub fn mark_saved(&mut self) {
        if let Some(node) = self.nodes.get_mut(&self.current) {
            node.saved = true;
        }
    }

    pub fn is_saved(&self) -> bool {
        self.nodes
            .get(&self.current)
            .map(|n| n.saved)
            .unwrap_or(false)
    }

    pub fn get(&self, id: UndoNodeId) -> Option<&UndoNode> {
        self.nodes.get(&id)
    }

    pub fn changes_to_current(&self) -> Vec<&Change> {
        let mut path = Vec::new();
        let mut id = Some(self.current);
        while let Some(node_id) = id {
            if let Some(node) = self.nodes.get(&node_id) {
                if node_id != self.root {
                    path.push(&node.change);
                }
                id = node.parent;
            } else {
                break;
            }
        }
        path.reverse();
        path
    }

    pub fn len(&self) -> usize {
        self.nodes.len()
    }

    pub fn is_empty(&self) -> bool {
        self.nodes.len() <= 1
    }

    pub fn set_persistent_path(&mut self, path: std::path::PathBuf) {
        self.persistent_path = Some(path);
    }

    pub fn save_persistent(&self) -> std::io::Result<()> {
        if let Some(path) = &self.persistent_path {
            let data = serde_json::to_vec(&serialize_tree(self))?;
            std::fs::write(path, data)?;
        }
        Ok(())
    }

    pub fn load_persistent(&mut self) -> std::io::Result<()> {
        if let Some(path) = self.persistent_path.clone() {
            let data = std::fs::read(&path)?;
            let serialized: SerializedUndoTree = serde_json::from_slice(&data)?;
            *self = deserialize_tree(serialized);
            self.persistent_path = Some(path);
        }
        Ok(())
    }

    fn prune_if_needed(&mut self) {
        if self.nodes.len() <= self.max_nodes {
            return;
        }
        let target = self.max_nodes / 2;
        let mut to_remove = Vec::new();
        let mut sorted: Vec<_> = self.nodes.values().collect();
        sorted.sort_by_key(|n| n.seq);
        for node in sorted {
            if node.id == self.current || node.id == self.root {
                continue;
            }
            if self.nodes.len() - to_remove.len() <= target {
                break;
            }
            if !is_ancestor_of(&self.nodes, node.id, self.current)
                && !is_descendant_of(&self.nodes, node.id, self.current)
            {
                to_remove.push(node.id);
            }
        }
        self.redo_stack
            .retain(|id| !to_remove.contains(id) && self.nodes.contains_key(id));
        for id in to_remove {
            remove_subtree(&mut self.nodes, id);
        }
    }

    fn next_redo_target(&mut self) -> Option<UndoNodeId> {
        if let Some(&target) = self.redo_stack.last() {
            if is_parent_of(&self.nodes, self.current, target) {
                self.redo_stack.pop();
                return Some(target);
            }
            // Stale redo path (e.g., after a goto or prune): discard it.
            self.redo_stack.clear();
        }
        self.nodes
            .get(&self.current)
            .and_then(|n| n.children.first().copied())
    }
}

#[cfg(test)]
mod tests;
