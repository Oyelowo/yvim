use crate::cursor::TreeCursor;
use crate::parser::Language;

/// A syntax tree node.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Node {
    /// Node kind (e.g. "function", "identifier").
    pub kind: String,
    /// Start byte offset.
    pub start_byte: usize,
    /// End byte offset.
    pub end_byte: usize,
    /// Child nodes.
    pub children: Vec<Node>,
}

impl Node {
    /// Create a new node.
    #[must_use]
    pub fn new(kind: impl Into<String>, start: usize, end: usize) -> Self {
        Self {
            kind: kind.into(),
            start_byte: start,
            end_byte: end,
            children: Vec::new(),
        }
    }

    /// Add a child node.
    pub fn add_child(&mut self, child: Node) {
        self.children.push(child);
    }

    /// Walk the tree with a cursor.
    #[must_use]
    pub fn walk(&self) -> TreeCursor<'_> {
        TreeCursor::new(self)
    }
}

/// A syntax tree produced by a parser.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SyntaxTree {
    /// The root node.
    pub root: Node,
    /// Source language.
    pub language: Language,
    /// Original source text.
    pub source: String,
}

impl SyntaxTree {
    /// Create a mock syntax tree for testing.
    #[must_use]
    pub fn mock(language: Language, source: &str) -> Self {
        let root = build_mock_tree(language, source);
        Self {
            root,
            language,
            source: source.to_string(),
        }
    }

    /// Get the root node.
    #[must_use]
    pub fn root_node(&self) -> &Node {
        &self.root
    }

    /// Walk the tree.
    #[must_use]
    pub fn walk(&self) -> TreeCursor<'_> {
        self.root.walk()
    }

    /// Edit the tree (incremental update stub).
    pub fn edit(&mut self, start: usize, _old_end: usize, new_end: usize) {
        self.root.start_byte = start;
        self.root.end_byte = new_end;
    }
}

fn build_mock_tree(language: Language, source: &str) -> Node {
    let mut root = Node::new("source_file", 0, source.len());

    match language {
        Language::Rust => build_mock_rust_tree(source, &mut root),
        Language::Python => build_mock_python_tree(source, &mut root),
        Language::JavaScript => build_mock_js_tree(source, &mut root),
        _ => {
            let mut offset = 0;
            for line in source.lines() {
                root.add_child(Node::new("line", offset, offset + line.len()));
                offset += line.len() + 1;
            }
        }
    }

    root
}

fn build_mock_rust_tree(source: &str, root: &mut Node) {
    root.add_child(Node::new("module", 0, source.len()));
    let mut offset = 0;
    for line in source.lines() {
        let trimmed = line.trim_start();
        if trimmed.starts_with("fn ") {
            root.add_child(Node::new("function_item", offset, offset + line.len()));
        }
        if trimmed.starts_with("struct ") {
            root.add_child(Node::new("struct_item", offset, offset + line.len()));
        }
        if trimmed.starts_with("impl ") {
            root.add_child(Node::new("impl_item", offset, offset + line.len()));
        }
        offset += line.len() + 1;
    }
}

fn build_mock_python_tree(source: &str, root: &mut Node) {
    root.add_child(Node::new("module", 0, source.len()));
    let mut offset = 0;
    for line in source.lines() {
        let trimmed = line.trim_start();
        if trimmed.starts_with("def ") {
            root.add_child(Node::new(
                "function_definition",
                offset,
                offset + line.len(),
            ));
        }
        if trimmed.starts_with("class ") {
            root.add_child(Node::new("class_definition", offset, offset + line.len()));
        }
        offset += line.len() + 1;
    }
}

fn build_mock_js_tree(source: &str, root: &mut Node) {
    root.add_child(Node::new("program", 0, source.len()));
    let mut offset = 0;
    for line in source.lines() {
        let trimmed = line.trim_start();
        if trimmed.starts_with("function ") {
            root.add_child(Node::new(
                "function_declaration",
                offset,
                offset + line.len(),
            ));
        }
        offset += line.len() + 1;
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use quickcheck::{Arbitrary, Gen};

    impl Arbitrary for Node {
        fn arbitrary(g: &mut Gen) -> Self {
            fn gen_node(g: &mut Gen, depth: u8) -> Node {
                let kind = (*g.choose(&["a", "b", "c", "d", "e"]).unwrap()).to_string();
                let start = usize::arbitrary(g) % 1_000;
                let len = usize::arbitrary(g) % 200;
                let mut node = Node::new(kind, start, start.saturating_add(len));
                if depth > 0 {
                    let child_count = usize::arbitrary(g) % 5;
                    for _ in 0..child_count {
                        node.add_child(gen_node(g, depth - 1));
                    }
                }
                node
            }
            gen_node(g, 4)
        }
    }

    #[test]
    fn node_new_invariants() {
        let node = Node::new("foo", 3, 7);
        assert_eq!(node.kind, "foo");
        assert_eq!(node.start_byte, 3);
        assert_eq!(node.end_byte, 7);
        assert!(node.children.is_empty());
    }

    #[test]
    fn node_add_child_appends() {
        let mut parent = Node::new("parent", 0, 10);
        parent.add_child(Node::new("c1", 0, 2));
        parent.add_child(Node::new("c2", 2, 4));
        assert_eq!(parent.children.len(), 2);
        assert_eq!(parent.children[0].kind, "c1");
        assert_eq!(parent.children[1].kind, "c2");
    }

    #[test]
    fn node_walk_returns_root_cursor() {
        let root = Node::new("root", 0, 5);
        let cursor = root.walk();
        assert_eq!(cursor.node().kind, "root");
    }

    #[test]
    fn mock_rust_tree() {
        let tree = SyntaxTree::mock(Language::Rust, "fn main() {}\nstruct Foo;");
        let kinds: Vec<_> = tree.root.children.iter().map(|n| n.kind.as_str()).collect();
        assert!(kinds.contains(&"function_item"));
        assert!(kinds.contains(&"struct_item"));
    }

    #[test]
    fn mock_python_tree() {
        let tree = SyntaxTree::mock(Language::Python, "def foo():\nclass Bar:");
        let kinds: Vec<_> = tree.root.children.iter().map(|n| n.kind.as_str()).collect();
        assert!(kinds.contains(&"function_definition"));
        assert!(kinds.contains(&"class_definition"));
    }

    #[test]
    fn mock_tree_for_all_languages() {
        for lang in [
            Language::Rust,
            Language::Python,
            Language::JavaScript,
            Language::TypeScript,
            Language::C,
            Language::Cpp,
            Language::Go,
        ] {
            let tree = SyntaxTree::mock(lang, "source");
            assert_eq!(tree.language, lang);
            assert_eq!(tree.root.kind, "source_file");
            assert_eq!(tree.root_node().kind, "source_file");
            assert_eq!(tree.source, "source");
        }
    }

    #[test]
    fn edit_tree() {
        let mut tree = SyntaxTree::mock(Language::Rust, "fn main() {}");
        tree.edit(0, 12, 14);
        assert_eq!(tree.root.end_byte, 14);
    }

    #[test]
    fn edit_tree_changes_bounds() {
        let mut tree = SyntaxTree::mock(Language::Rust, "fn main() {}");
        tree.edit(2, 5, 8);
        assert_eq!(tree.root.start_byte, 2);
        assert_eq!(tree.root.end_byte, 8);
    }

    #[test]
    fn edit_tree_noop_preserves_bounds() {
        let mut tree = SyntaxTree::mock(Language::Rust, "fn main() {}");
        let original_end = tree.root.end_byte;
        tree.edit(0, original_end, original_end);
        assert_eq!(tree.root.start_byte, 0);
        assert_eq!(tree.root.end_byte, original_end);
    }

    #[test]
    fn walk_returns_root_cursor() {
        let tree = SyntaxTree::mock(Language::Python, "def foo():");
        let cursor = tree.walk();
        assert_eq!(cursor.node().kind, "source_file");
    }

    #[test]
    fn prop_node_offsets_are_valid() {
        fn prop(node: Node) -> bool {
            fn check(n: &Node) -> bool {
                n.start_byte <= n.end_byte && n.children.iter().all(check)
            }
            check(&node)
        }
        quickcheck::quickcheck(prop as fn(Node) -> bool);
    }

    #[test]
    fn prop_mock_tree_root_bounds_match_source() {
        fn prop(lang_idx: u8, source: String) -> bool {
            let lang = match lang_idx % 7 {
                0 => Language::Rust,
                1 => Language::Python,
                2 => Language::JavaScript,
                3 => Language::TypeScript,
                4 => Language::C,
                5 => Language::Cpp,
                _ => Language::Go,
            };
            let tree = SyntaxTree::mock(lang, &source);
            tree.root.start_byte == 0 && tree.root.end_byte == source.len() && tree.source == source
        }
        quickcheck::quickcheck(prop as fn(u8, String) -> bool);
    }
}
