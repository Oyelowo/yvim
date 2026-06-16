use super::*;

impl Editor {
    pub(crate) fn refresh_syntax(&mut self, buffer_id: u64) {
        let buf = match self.buffers.iter().find(|b| b.id == buffer_id) {
            Some(b) => b,
            None => {
                self.syntax_spans.remove(&buffer_id);
                return;
            }
        };
        let name = buf.name.to_lowercase();
        let definition = if name.ends_with(".rs") {
            Some(yvim_syntax::rust())
        } else if name.ends_with(".py") {
            Some(yvim_syntax::python())
        } else if name.ends_with(".js")
            || name.ends_with(".jsx")
            || name.ends_with(".ts")
            || name.ends_with(".tsx")
        {
            Some(yvim_syntax::javascript())
        } else if name.ends_with(".md") {
            Some(yvim_syntax::markdown())
        } else if name.ends_with(".toml") {
            Some(yvim_syntax::toml())
        } else if name.ends_with(".yaml") || name.ends_with(".yml") {
            Some(yvim_syntax::yaml())
        } else {
            None
        };
        if let Some(def) = definition {
            let highlighter = yvim_syntax::SyntaxHighlighter::new(def);
            let spans = highlighter.highlight(&buf.to_string());
            self.syntax_spans.insert(buffer_id, spans);
        } else {
            self.syntax_spans.remove(&buffer_id);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn editor_with_text(text: &str, name: &str) -> Editor {
        let mut editor = Editor::new();
        let mut buf = yvim_buffer::Buffer::new(1);
        buf.set_text(text);
        buf.name = name.to_string();
        editor.buffers.push(buf);
        editor.refresh_syntax(1);
        editor
    }

    #[test]
    fn refresh_syntax_creates_spans_for_rust() {
        let editor = editor_with_text("fn main() {}", "main.rs");
        assert!(!editor.syntax_spans.get(&1).unwrap().is_empty());
    }

    #[test]
    fn refresh_syntax_creates_spans_for_python() {
        let editor = editor_with_text("def foo():\n    pass", "main.py");
        assert!(editor.syntax_spans.contains_key(&1));
    }

    #[test]
    fn refresh_syntax_unknown_language_clears_spans() {
        let mut editor = editor_with_text("hello", "main.xyz");
        assert!(!editor.syntax_spans.contains_key(&1));
        editor.syntax_spans.insert(1, Vec::new());
        editor.refresh_syntax(1);
        assert!(!editor.syntax_spans.contains_key(&1));
    }
}
