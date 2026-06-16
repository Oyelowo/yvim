use std::sync::Arc;

use super::{MAX_LEAF_BYTES, MIN_LEAF_BYTES, Node, count_line_breaks};

/// Build a balanced tree from a string.
pub(crate) fn node_from_str(s: &str) -> Arc<Node> {
    if s.len() <= MAX_LEAF_BYTES {
        return Arc::new(Node::Leaf {
            text: s.to_string(),
            len: s.chars().count(),
            byte_len: s.len(),
            line_breaks: count_line_breaks(s),
        });
    }
    let mid = super::find_char_boundary(s, s.len() / 2);
    let left = node_from_str(&s[..mid]);
    let right = node_from_str(&s[mid..]);
    concat(left, right)
}

/// Concatenate two nodes, merging leaves when possible.
pub(crate) fn concat(left: Arc<Node>, right: Arc<Node>) -> Arc<Node> {
    if left.is_empty() {
        return right;
    }
    if right.is_empty() {
        return left;
    }

    // Merge two adjacent leaves when it keeps the node under the max size.
    if let (Node::Leaf { text: lt, .. }, Node::Leaf { text: rt, .. }) =
        (left.as_ref(), right.as_ref())
        && lt.len() + rt.len() <= MAX_LEAF_BYTES
    {
        let mut text = String::with_capacity(lt.len() + rt.len());
        text.push_str(lt);
        text.push_str(rt);
        let len = text.chars().count();
        let byte_len = text.len();
        let line_breaks = count_line_breaks(&text);
        return Arc::new(Node::Leaf {
            text,
            len,
            byte_len,
            line_breaks,
        });
    }

    // If the left side is a small leaf, try to steal text from the right
    // side's leftmost leaf so the left leaf grows.
    if let Node::Leaf { text: lt, .. } = left.as_ref()
        && lt.len() < MIN_LEAF_BYTES
        && let Some((stolen_text, _stolen_lb, new_right)) = steal_leftmost_leaf(right.clone())
        && lt.len() + stolen_text.len() <= MAX_LEAF_BYTES
    {
        let mut text = String::with_capacity(lt.len() + stolen_text.len());
        text.push_str(lt);
        text.push_str(&stolen_text);
        let len = text.chars().count();
        let byte_len = text.len();
        let line_breaks = count_line_breaks(&text);
        let merged = Arc::new(Node::Leaf {
            text,
            len,
            byte_len,
            line_breaks,
        });
        return concat(merged, new_right);
    }

    // Symmetrically, if the right side is a small leaf, try to steal from
    // the left side's rightmost leaf.
    if let Node::Leaf { text: rt, .. } = right.as_ref()
        && rt.len() < MIN_LEAF_BYTES
        && let Some((new_left, stolen_text, _stolen_lb)) = steal_rightmost_leaf(left.clone())
        && stolen_text.len() + rt.len() <= MAX_LEAF_BYTES
    {
        let mut text = String::with_capacity(stolen_text.len() + rt.len());
        text.push_str(&stolen_text);
        text.push_str(rt);
        let len = text.chars().count();
        let byte_len = text.len();
        let line_breaks = count_line_breaks(&text);
        let merged = Arc::new(Node::Leaf {
            text,
            len,
            byte_len,
            line_breaks,
        });
        return concat(new_left, merged);
    }

    let weight = left.len();
    let byte_weight = left.byte_len();
    let line_breaks = left.line_breaks() + right.line_breaks();
    Arc::new(Node::Internal {
        left,
        right,
        weight,
        byte_weight,
        line_breaks,
    })
}

/// Remove and return the leftmost leaf of `node`, together with the
/// remaining tree.  Returns `None` if `node` is empty.
fn steal_leftmost_leaf(node: Arc<Node>) -> Option<(String, usize, Arc<Node>)> {
    match node.as_ref() {
        Node::Leaf {
            text, line_breaks, ..
        } => {
            let remaining = Arc::new(Node::Leaf {
                text: String::new(),
                len: 0,
                byte_len: 0,
                line_breaks: 0,
            });
            Some((text.clone(), *line_breaks, remaining))
        }
        Node::Internal { left, right, .. } => {
            let (stolen, lb, new_left) = steal_leftmost_leaf(left.clone())?;
            if new_left.is_empty() {
                Some((stolen, lb, right.clone()))
            } else {
                let new_node = Arc::new(Node::Internal {
                    left: new_left.clone(),
                    right: right.clone(),
                    weight: new_left.len(),
                    byte_weight: new_left.byte_len(),
                    line_breaks: new_left.line_breaks() + right.line_breaks(),
                });
                Some((stolen, lb, new_node))
            }
        }
    }
}

/// Remove and return the rightmost leaf of `node`, together with the
/// remaining tree.  Returns `None` if `node` is empty.
fn steal_rightmost_leaf(node: Arc<Node>) -> Option<(Arc<Node>, String, usize)> {
    match node.as_ref() {
        Node::Leaf {
            text, line_breaks, ..
        } => {
            let remaining = Arc::new(Node::Leaf {
                text: String::new(),
                len: 0,
                byte_len: 0,
                line_breaks: 0,
            });
            Some((remaining, text.clone(), *line_breaks))
        }
        Node::Internal { left, right, .. } => {
            let (new_right, stolen, lb) = steal_rightmost_leaf(right.clone())?;
            if new_right.is_empty() {
                Some((left.clone(), stolen, lb))
            } else {
                let new_node = Arc::new(Node::Internal {
                    left: left.clone(),
                    right: new_right.clone(),
                    weight: left.len(),
                    byte_weight: left.byte_len(),
                    line_breaks: left.line_breaks() + new_right.line_breaks(),
                });
                Some((new_node, stolen, lb))
            }
        }
    }
}

/// Split a node at char index `idx`.  Returns `(left, right)`.
pub(crate) fn split_node(node: Arc<Node>, idx: usize) -> (Arc<Node>, Arc<Node>) {
    let node_len = node.len();
    if idx == 0 {
        return (
            Arc::new(Node::Leaf {
                text: String::new(),
                len: 0,
                byte_len: 0,
                line_breaks: 0,
            }),
            node,
        );
    }
    if idx >= node_len {
        return (
            node,
            Arc::new(Node::Leaf {
                text: String::new(),
                len: 0,
                byte_len: 0,
                line_breaks: 0,
            }),
        );
    }

    match node.as_ref() {
        Node::Leaf {
            text, line_breaks, ..
        } => {
            let byte_pos = super::char_idx_to_byte_idx(text, idx);
            let left_text = text[..byte_pos].to_string();
            let right_text = text[byte_pos..].to_string();
            let left_lb = count_line_breaks(&left_text);
            let right_lb = line_breaks - left_lb;
            (
                Arc::new(Node::Leaf {
                    text: left_text,
                    len: idx,
                    byte_len: byte_pos,
                    line_breaks: left_lb,
                }),
                Arc::new(Node::Leaf {
                    text: right_text,
                    len: node_len - idx,
                    byte_len: text.len() - byte_pos,
                    line_breaks: right_lb,
                }),
            )
        }
        Node::Internal {
            left,
            right,
            weight,
            ..
        } => {
            if idx < *weight {
                let (l, r) = split_node(left.clone(), idx);
                (l, concat(r, right.clone()))
            } else {
                let (l, r) = split_node(right.clone(), idx - weight);
                (concat(left.clone(), l), r)
            }
        }
    }
}
