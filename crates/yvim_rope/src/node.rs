use std::sync::Arc;

mod build;

pub(crate) use build::{concat, node_from_str, split_node};

/// Maximum byte size of a leaf node.  When a leaf exceeds this it is split.
pub(crate) const MAX_LEAF_BYTES: usize = 16384;
/// Minimum byte size of a leaf node.  The tree tries to merge adjacent
/// leaves that are smaller than this.
pub(crate) const MIN_LEAF_BYTES: usize = 4096;

/// The internal tree node.  Public only within the crate.
#[derive(Debug)]
pub(crate) enum Node {
    Leaf {
        text: String,
        len: usize,      // char count
        byte_len: usize, // byte count
        line_breaks: usize,
    },
    Internal {
        left: Arc<Node>,
        right: Arc<Node>,
        weight: usize,      // char count of left subtree
        byte_weight: usize, // byte count of left subtree
        line_breaks: usize, // total line breaks in this node
    },
}

impl Node {
    /// Character length of this node.
    pub(crate) fn len(&self) -> usize {
        match self {
            Node::Leaf { len, .. } => *len,
            Node::Internal { weight, right, .. } => weight + right.len(),
        }
    }

    /// Byte length of this node.
    pub(crate) fn byte_len(&self) -> usize {
        match self {
            Node::Leaf { byte_len, .. } => *byte_len,
            Node::Internal {
                byte_weight, right, ..
            } => byte_weight + right.byte_len(),
        }
    }

    /// Total newline count in this node.
    pub(crate) fn line_breaks(&self) -> usize {
        match self {
            Node::Leaf { line_breaks, .. } => *line_breaks,
            Node::Internal { line_breaks, .. } => *line_breaks,
        }
    }

    pub(crate) fn is_empty(&self) -> bool {
        match self {
            Node::Leaf { len, .. } => *len == 0,
            Node::Internal { weight, right, .. } => *weight == 0 && right.is_empty(),
        }
    }
}

pub(crate) fn count_line_breaks(s: &str) -> usize {
    s.bytes().filter(|&b| b == b'\n').count()
}

/// Find the closest char boundary at or before `byte_idx`.
pub(crate) fn find_char_boundary(s: &str, mut byte_idx: usize) -> usize {
    while byte_idx > 0 && !s.is_char_boundary(byte_idx) {
        byte_idx -= 1;
    }
    byte_idx
}

/// Convert a char index inside `text` to a byte index.
pub(crate) fn char_idx_to_byte_idx(text: &str, char_idx: usize) -> usize {
    if char_idx == 0 {
        return 0;
    }
    text.char_indices()
        .nth(char_idx)
        .map(|(i, _)| i)
        .unwrap_or(text.len())
}

/// Find the char index of the `n`-th newline (0-indexed) inside `node`.
/// Returns `None` if there is no such newline.
pub(crate) fn nth_newline(node: &Node, n: usize) -> Option<usize> {
    match node {
        Node::Leaf { text, .. } => {
            let mut count = 0;
            for (char_idx, ch) in text.chars().enumerate() {
                if ch == '\n' {
                    if count == n {
                        return Some(char_idx);
                    }
                    count += 1;
                }
            }
            None
        }
        Node::Internal {
            left,
            right,
            weight,
            ..
        } => {
            let left_lb = left.line_breaks();
            if n < left_lb {
                nth_newline(left, n)
            } else {
                nth_newline(right, n - left_lb).map(|idx| weight + idx)
            }
        }
    }
}

/// Return the line number (0-indexed) that contains `char_idx`.
pub(crate) fn char_to_line(node: &Node, char_idx: usize) -> usize {
    match node {
        Node::Leaf { text, .. } => {
            let mut count = 0;
            for (i, ch) in text.chars().enumerate() {
                if i >= char_idx {
                    break;
                }
                if ch == '\n' {
                    count += 1;
                }
            }
            count
        }
        Node::Internal {
            left,
            right,
            weight,
            ..
        } => {
            if char_idx < *weight {
                char_to_line(left, char_idx)
            } else {
                left.line_breaks() + char_to_line(right, char_idx - weight)
            }
        }
    }
}

/// Byte at `idx` inside `node`.
pub(crate) fn byte_at(node: &Node, idx: usize) -> Option<u8> {
    match node {
        Node::Leaf { text, .. } => text.as_bytes().get(idx).copied(),
        Node::Internal {
            left,
            right,
            byte_weight,
            ..
        } => {
            if idx < *byte_weight {
                byte_at(left, idx)
            } else {
                byte_at(right, idx - byte_weight)
            }
        }
    }
}
