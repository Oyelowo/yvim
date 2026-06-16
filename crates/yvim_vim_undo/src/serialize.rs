//! Serialization support for persistent undo.

use std::collections::HashMap;
use std::time::SystemTime;

use crate::node::UndoNode;
use crate::tree::UndoTree;
use crate::types::{Change, UndoNodeId};

#[derive(serde::Serialize, serde::Deserialize)]
pub(crate) struct SerializedUndoTree {
    pub nodes: Vec<SerializedNode>,
    pub current: u64,
    pub root: u64,
    pub next_id: u64,
    pub next_seq: u64,
}

#[derive(serde::Serialize, serde::Deserialize, Clone, Debug)]
pub(crate) struct SerializedNode {
    pub id: u64,
    pub parent: Option<u64>,
    pub children: Vec<u64>,
    pub change: SerializedChange,
    pub seq: u64,
    pub saved: bool,
}

/// Serializable representation of a Change.
#[derive(serde::Serialize, serde::Deserialize, Clone, Debug, PartialEq, Eq)]
#[serde(tag = "kind")]
pub(crate) enum SerializedChange {
    Insert {
        pos: usize,
        text: String,
    },
    Delete {
        pos: usize,
        old_text: String,
    },
    Replace {
        pos: usize,
        old_text: String,
        new_text: String,
    },
    Compound {
        changes: Vec<SerializedChange>,
    },
}

impl From<Change> for SerializedChange {
    fn from(c: Change) -> Self {
        match c {
            Change::Insert { pos, text } => SerializedChange::Insert { pos, text },
            Change::Delete { pos, old_text } => SerializedChange::Delete { pos, old_text },
            Change::Replace {
                pos,
                old_text,
                new_text,
            } => SerializedChange::Replace {
                pos,
                old_text,
                new_text,
            },
            Change::Compound(changes) => SerializedChange::Compound {
                changes: changes.into_iter().map(Into::into).collect(),
            },
        }
    }
}

impl From<SerializedChange> for Change {
    fn from(sc: SerializedChange) -> Self {
        match sc {
            SerializedChange::Insert { pos, text } => Change::Insert { pos, text },
            SerializedChange::Delete { pos, old_text } => Change::Delete { pos, old_text },
            SerializedChange::Replace {
                pos,
                old_text,
                new_text,
            } => Change::Replace {
                pos,
                old_text,
                new_text,
            },
            SerializedChange::Compound { changes } => {
                Change::Compound(changes.into_iter().map(Into::into).collect())
            }
        }
    }
}

pub(crate) fn serialize_tree(tree: &UndoTree) -> SerializedUndoTree {
    SerializedUndoTree {
        nodes: tree
            .nodes()
            .values()
            .map(|n| SerializedNode {
                id: n.id.0,
                parent: n.parent.map(|p| p.0),
                children: n.children.iter().map(|c| c.0).collect(),
                change: n.change.clone().into(),
                seq: n.seq,
                saved: n.saved,
            })
            .collect(),
        current: tree.current().0,
        root: tree.root().0,
        next_id: tree.next_id(),
        next_seq: tree.next_seq(),
    }
}

pub(crate) fn deserialize_tree(serialized: SerializedUndoTree) -> UndoTree {
    let mut nodes = HashMap::new();
    for sn in &serialized.nodes {
        let node = UndoNode {
            id: UndoNodeId(sn.id),
            parent: sn.parent.map(UndoNodeId),
            children: sn.children.iter().map(|&c| UndoNodeId(c)).collect(),
            change: sn.change.clone().into(),
            timestamp: SystemTime::now(),
            seq: sn.seq,
            saved: sn.saved,
        };
        nodes.insert(node.id, node);
    }
    UndoTree::from_parts(
        nodes,
        UndoNodeId(serialized.current),
        UndoNodeId(serialized.root),
        serialized.next_id,
        serialized.next_seq,
    )
}
