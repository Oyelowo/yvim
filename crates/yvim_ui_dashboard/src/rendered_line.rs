/// A single line of rendered dashboard output.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RenderedLine {
    /// Display text for this line.
    pub text: String,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_rendered_line_new() {
        let line = RenderedLine {
            text: "hello".to_string(),
        };
        assert_eq!(line.text, "hello");
    }

    #[test]
    fn test_rendered_line_empty() {
        let line = RenderedLine {
            text: String::new(),
        };
        assert!(line.text.is_empty());
    }

    #[test]
    fn test_rendered_line_clone_equality() {
        let line = RenderedLine {
            text: "hello".to_string(),
        };
        let cloned = line.clone();
        assert_eq!(line, cloned);
    }
}
