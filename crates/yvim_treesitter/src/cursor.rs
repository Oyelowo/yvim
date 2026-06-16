use crate::tree::Node;

/// A frame on the cursor stack.
#[derive(Debug, Clone, Copy)]
struct CursorFrame<'a> {
    node: &'a Node,
    child_idx: usize,
}

/// A safe wrapper for tree traversal.
#[derive(Debug)]
pub struct TreeCursor<'a> {
    stack: Vec<CursorFrame<'a>>,
}

impl<'a> TreeCursor<'a> {
    /// Create a new cursor positioned at the root.
    #[must_use]
    pub fn new(root: &'a Node) -> Self {
        Self {
            stack: vec![CursorFrame {
                node: root,
                child_idx: 0,
            }],
        }
    }

    /// Get the current node.
    #[must_use]
    pub fn node(&self) -> &'a Node {
        self.stack.last().unwrap().node
    }

    /// Move to the first child.
    pub fn goto_first_child(&mut self) -> bool {
        let frame = self.stack.last().unwrap();
        if let Some(child) = frame.node.children.first() {
            self.stack.push(CursorFrame {
                node: child,
                child_idx: 0,
            });
            true
        } else {
            false
        }
    }

    /// Move to the next sibling.
    pub fn goto_next_sibling(&mut self) -> bool {
        if self.stack.len() < 2 {
            return false;
        }
        let parent_idx = self.stack.len() - 2;
        let current_frame = self.stack.last().unwrap();
        let next_idx = current_frame.child_idx + 1;
        if let Some(sibling) = self.stack[parent_idx].node.children.get(next_idx) {
            self.stack.pop();
            self.stack.push(CursorFrame {
                node: sibling,
                child_idx: next_idx,
            });
            true
        } else {
            false
        }
    }

    /// Move back to the parent.
    pub fn goto_parent(&mut self) -> bool {
        if self.stack.len() > 1 {
            self.stack.pop();
            true
        } else {
            false
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn cursor_traversal() {
        let mut root = Node::new("root", 0, 10);
        root.add_child(Node::new("child1", 0, 3));
        root.add_child(Node::new("child2", 3, 6));

        let mut cursor = TreeCursor::new(&root);
        assert_eq!(cursor.node().kind, "root");

        assert!(cursor.goto_first_child());
        assert_eq!(cursor.node().kind, "child1");

        assert!(cursor.goto_next_sibling());
        assert_eq!(cursor.node().kind, "child2");

        assert!(!cursor.goto_next_sibling());

        assert!(cursor.goto_parent());
        assert_eq!(cursor.node().kind, "root");

        assert!(!cursor.goto_parent());
    }

    #[test]
    fn no_children() {
        let root = Node::new("root", 0, 10);
        let mut cursor = TreeCursor::new(&root);
        assert!(!cursor.goto_first_child());
    }

    #[test]
    fn goto_next_sibling_at_root_fails() {
        let root = Node::new("root", 0, 10);
        let mut cursor = TreeCursor::new(&root);
        assert!(!cursor.goto_next_sibling());
    }

    #[test]
    fn goto_parent_at_root_fails() {
        let root = Node::new("root", 0, 10);
        let mut cursor = TreeCursor::new(&root);
        assert!(!cursor.goto_parent());
    }

    #[test]
    fn deep_traversal_visits_all_nodes() {
        let mut root = Node::new("root", 0, 30);
        let mut branch = Node::new("branch", 0, 15);
        branch.add_child(Node::new("leaf1", 0, 5));
        branch.add_child(Node::new("leaf2", 5, 15));
        root.add_child(branch);
        root.add_child(Node::new("leaf3", 15, 30));

        let mut cursor = TreeCursor::new(&root);
        let mut kinds = Vec::new();
        loop {
            kinds.push(cursor.node().kind.clone());
            if cursor.goto_first_child() {
                continue;
            }
            loop {
                if cursor.goto_next_sibling() {
                    break;
                }
                if !cursor.goto_parent() {
                    // Back at the root and there are no more siblings.
                    kinds.push(cursor.node().kind.clone());
                    assert_eq!(
                        kinds,
                        vec!["root", "branch", "leaf1", "leaf2", "leaf3", "root"]
                    );
                    return;
                }
            }
        }
    }

    #[test]
    fn prop_cursor_visits_every_node() {
        fn count_nodes(node: &Node) -> usize {
            1 + node.children.iter().map(count_nodes).sum::<usize>()
        }

        fn prop(root: Node) -> bool {
            let expected = count_nodes(&root);
            let mut cursor = TreeCursor::new(&root);
            let mut visited = 0;

            loop {
                visited += 1;
                if cursor.goto_first_child() {
                    continue;
                }
                loop {
                    if cursor.goto_next_sibling() {
                        break;
                    }
                    if !cursor.goto_parent() {
                        return visited == expected && cursor.node().kind == root.kind;
                    }
                }
            }
        }

        quickcheck::quickcheck(prop as fn(Node) -> bool);
    }
}
