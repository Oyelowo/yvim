use crate::parser::Language;
use crate::tree::{Node, SyntaxTree};
use tracing::trace;
use yvim_colors::HighlightGroup;

/// A highlight query parsed from `.scm` query patterns.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct HighlightQuery {
    patterns: Vec<QueryPattern>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
struct QueryPattern {
    node_kind: String,
    group: HighlightGroup,
}

impl HighlightQuery {
    /// Create a new empty query.
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// Load built-in highlight patterns for a language.
    #[must_use]
    pub fn builtin(language: Language) -> Self {
        trace!("loading builtin query for {:?}", language);
        let patterns = match language {
            Language::Rust => rust_patterns(),
            Language::Python => python_patterns(),
            Language::JavaScript => js_patterns(),
            _ => Vec::new(),
        };
        Self { patterns }
    }

    /// Apply this query to a syntax tree, returning highlight spans.
    ///
    /// Returns tuples of `(start_byte, end_byte, highlight_group)`.
    pub fn apply(&self, tree: &SyntaxTree) -> Vec<(usize, usize, HighlightGroup)> {
        let mut results = Vec::new();
        self.visit_node(&tree.root, &mut results);
        results
    }

    fn visit_node(&self, node: &Node, results: &mut Vec<(usize, usize, HighlightGroup)>) {
        for pattern in &self.patterns {
            if pattern.node_kind == node.kind {
                results.push((node.start_byte, node.end_byte, pattern.group));
            }
        }
        for child in &node.children {
            self.visit_node(child, results);
        }
    }
}

fn rust_patterns() -> Vec<QueryPattern> {
    vec![
        qp("function_item", HighlightGroup::Function),
        qp("struct_item", HighlightGroup::Type),
        qp("identifier", HighlightGroup::Identifier),
        qp("string_literal", HighlightGroup::String),
        qp("integer_literal", HighlightGroup::Number),
        qp("line_comment", HighlightGroup::Comment),
    ]
}

fn python_patterns() -> Vec<QueryPattern> {
    vec![
        qp("function_definition", HighlightGroup::Function),
        qp("class_definition", HighlightGroup::Type),
        qp("identifier", HighlightGroup::Identifier),
        qp("string", HighlightGroup::String),
        qp("integer", HighlightGroup::Number),
        qp("comment", HighlightGroup::Comment),
    ]
}

fn js_patterns() -> Vec<QueryPattern> {
    vec![
        qp("function_declaration", HighlightGroup::Function),
        qp("identifier", HighlightGroup::Identifier),
        qp("string", HighlightGroup::String),
        qp("number", HighlightGroup::Number),
        qp("comment", HighlightGroup::Comment),
    ]
}

fn qp(kind: &str, group: HighlightGroup) -> QueryPattern {
    QueryPattern {
        node_kind: kind.to_string(),
        group,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::parser::Language;
    use crate::tree::{Node, SyntaxTree};

    #[test]
    fn apply_rust_query() {
        let tree = SyntaxTree::mock(Language::Rust, "fn main() {}\nstruct Foo;");
        let query = HighlightQuery::builtin(Language::Rust);
        let spans = query.apply(&tree);
        let groups: Vec<_> = spans.iter().map(|(_, _, g)| *g).collect();
        assert!(groups.contains(&HighlightGroup::Function));
        assert!(groups.contains(&HighlightGroup::Type));
    }

    #[test]
    fn apply_python_query() {
        let tree = SyntaxTree::mock(Language::Python, "def foo():\nclass Bar:");
        let query = HighlightQuery::builtin(Language::Python);
        let spans = query.apply(&tree);
        let groups: Vec<_> = spans.iter().map(|(_, _, g)| *g).collect();
        assert!(groups.contains(&HighlightGroup::Function));
        assert!(groups.contains(&HighlightGroup::Type));
    }

    #[test]
    fn apply_javascript_query() {
        let tree = SyntaxTree::mock(Language::JavaScript, "function foo() {}");
        let query = HighlightQuery::builtin(Language::JavaScript);
        let spans = query.apply(&tree);
        let groups: Vec<_> = spans.iter().map(|(_, _, g)| *g).collect();
        assert!(groups.contains(&HighlightGroup::Function));
    }

    #[test]
    fn new_query_is_empty() {
        let tree = SyntaxTree::mock(Language::Rust, "fn main() {}");
        let query = HighlightQuery::new();
        assert!(query.apply(&tree).is_empty());
    }

    #[test]
    fn builtin_for_unsupported_language_is_empty() {
        let tree = SyntaxTree::mock(Language::Go, "package main");
        let query = HighlightQuery::builtin(Language::Go);
        assert!(query.apply(&tree).is_empty());
    }

    #[test]
    fn apply_collects_nested_matches() {
        let mut root = Node::new("source_file", 0, 100);
        let mut func = Node::new("function_item", 0, 50);
        func.add_child(Node::new("identifier", 3, 7));
        root.add_child(func);

        let tree = SyntaxTree {
            root,
            language: Language::Rust,
            source: String::new(),
        };
        let query = HighlightQuery::builtin(Language::Rust);
        let spans = query.apply(&tree);
        let groups: Vec<_> = spans.iter().map(|(_, _, g)| *g).collect();
        assert!(groups.contains(&HighlightGroup::Function));
        assert!(groups.contains(&HighlightGroup::Identifier));
    }

    #[test]
    fn apply_spans_are_ordered_by_preorder() {
        let mut root = Node::new("source_file", 0, 100);
        root.add_child(Node::new("function_item", 0, 10));
        root.add_child(Node::new("struct_item", 10, 20));
        let tree = SyntaxTree {
            root,
            language: Language::Rust,
            source: String::new(),
        };
        let query = HighlightQuery::builtin(Language::Rust);
        let spans = query.apply(&tree);
        assert_eq!(spans.len(), 2);
        assert_eq!(spans[0].0, 0);
        assert_eq!(spans[1].0, 10);
    }

    #[test]
    fn prop_empty_query_yields_no_spans() {
        fn prop(root: Node) -> bool {
            let tree = SyntaxTree {
                root,
                language: Language::Rust,
                source: String::new(),
            };
            HighlightQuery::new().apply(&tree).is_empty()
        }
        quickcheck::quickcheck(prop as fn(Node) -> bool);
    }
}
