//! `yvim_docs` — Built-in help system for YVIM.
//!
//! Provides a [`HelpRegistry`] for registering and searching help topics,
//! [`HelpTopic`] for individual documentation entries, a [`HelpCommand`]
//! parser/executor, a [`HelpRenderer`] for terminal output, and a loader for
//! user help files.
//!
//! [`HelpCommand`]: command::HelpCommand
//! [`HelpRenderer`]: renderer::HelpRenderer

#![warn(missing_docs)]

pub mod builtins;
pub mod command;
pub mod format;
pub mod loader;
pub mod registry;
pub mod renderer;
pub mod topic;

pub use builtins::{builtin_topics, register_builtins};
pub use command::HelpCommand;
pub use loader::{load_from_dir, load_user_docs};
pub use registry::HelpRegistry;
pub use renderer::HelpRenderer;
pub use topic::HelpTopic;

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_full_help_workflow() {
        let mut reg = HelpRegistry::new();
        register_builtins(&mut reg);

        // Search
        let results = reg.search("word");
        assert!(!results.is_empty());

        // Tag search
        let motions = reg.search_by_tag("motion");
        assert!(!motions.is_empty());

        // Exact lookup
        let topic = reg.get("motion_w").unwrap();
        assert_eq!(topic.name, "motion_w");

        // Format
        let formatted = reg.format_topic("motion_w", 80).unwrap();
        assert!(!formatted.is_empty());
    }

    #[test]
    fn test_help_topic_serde() {
        let topic = HelpTopic::new("test", "Test", "content")
            .with_tag("tag1")
            .with_see_also("other");
        let json = serde_json::to_string(&topic).unwrap();
        let back: HelpTopic = serde_json::from_str(&json).unwrap();
        assert_eq!(topic, back);
    }

    #[test]
    fn test_command_parser_integration() {
        let cmd = HelpCommand::parse(":help motion_w@en").unwrap();
        assert_eq!(cmd.topic(), "motion_w");
        assert_eq!(cmd.lang(), Some("en"));
    }

    #[test]
    fn test_renderer_integration() {
        let topic = HelpTopic::new("test", "Test Topic", "# Heading\nBody text.");
        let renderer = HelpRenderer::new(80).no_ansi();
        let lines = renderer.render(&topic);
        assert!(lines.iter().any(|l| l.contains("Test Topic")));
        assert!(lines.iter().any(|l| l.contains("Heading")));
    }
}
