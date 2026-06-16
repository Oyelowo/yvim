//! Help command parser and executor.
//!
//! Provides [`HelpCommand`] which can parse Ex-style `:help <topic>`
//! invocations (including an optional language suffix such as
//! `:help motion_w@en`) and execute them against a [`HelpRegistry`].

use crate::{HelpRegistry, HelpRenderer};
use std::fmt;

/// Error type for help command parsing and execution.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum HelpCommandError {
    /// The input is empty or contains only whitespace.
    EmptyInput,
    /// The input is not a `:help` command.
    NotAHelpCommand(String),
    /// No topic was supplied after `:help`.
    MissingTopic,
    /// The requested topic was not found.
    TopicNotFound(String),
    /// The requested language is not available.
    LanguageNotAvailable {
        /// Requested topic.
        topic: String,
        /// Requested language.
        lang: String,
    },
}

impl fmt::Display for HelpCommandError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            HelpCommandError::EmptyInput => write!(f, "empty help command"),
            HelpCommandError::NotAHelpCommand(s) => write!(f, "not a help command: {s}"),
            HelpCommandError::MissingTopic => write!(f, ":help requires a topic"),
            HelpCommandError::TopicNotFound(t) => write!(f, "no help for {t}"),
            HelpCommandError::LanguageNotAvailable { topic, lang } => {
                write!(f, "no help for {topic} in language '{lang}'")
            }
        }
    }
}

impl std::error::Error for HelpCommandError {}

/// A parsed help command.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum HelpCommand {
    /// Show help for a topic, optionally restricted to a language.
    Topic {
        /// Topic name.
        topic: String,
        /// Optional language code (e.g. `en`).
        lang: Option<String>,
    },
}

impl HelpCommand {
    /// Parse an Ex-style help command.
    ///
    /// Accepted forms:
    ///
    /// - `:help <topic>`
    /// - `:help <topic>@<lang>`
    /// - `help <topic>` (leading colon is optional)
    ///
    /// # Examples
    ///
    /// ```
    /// use yvim_docs::command::HelpCommand;
    ///
    /// let cmd = HelpCommand::parse(":help motion_w").unwrap();
    /// assert!(matches!(cmd, HelpCommand::Topic { topic, lang } if topic == "motion_w" && lang.is_none()));
    ///
    /// let cmd = HelpCommand::parse("help motion_w@en").unwrap();
    /// assert!(matches!(cmd, HelpCommand::Topic { topic, lang } if topic == "motion_w" && lang.as_deref() == Some("en")));
    /// ```
    pub fn parse(input: &str) -> Result<Self, HelpCommandError> {
        let trimmed = input.trim();
        if trimmed.is_empty() {
            return Err(HelpCommandError::EmptyInput);
        }

        let without_prefix = trimmed.strip_prefix(':').unwrap_or(trimmed).trim_start();

        // Split command from arguments.
        let mut parts = without_prefix.splitn(2, char::is_whitespace);
        let cmd = parts.next().unwrap_or("");
        let args = parts.next().unwrap_or("").trim();

        if !cmd.eq_ignore_ascii_case("help") && !cmd.eq_ignore_ascii_case("h") {
            return Err(HelpCommandError::NotAHelpCommand(trimmed.to_string()));
        }

        if args.is_empty() {
            return Err(HelpCommandError::MissingTopic);
        }

        let (topic, lang) = if let Some((t, l)) = args.rsplit_once('@') {
            (t.to_string(), Some(l.to_string()))
        } else {
            (args.to_string(), None)
        };

        if topic.is_empty() {
            return Err(HelpCommandError::MissingTopic);
        }

        Ok(HelpCommand::Topic { topic, lang })
    }

    /// Look up the requested topic and return rendered help lines.
    ///
    /// If the topic is not found by exact name, a prefix search and then a
    /// fuzzy search are tried as fallbacks. The first matching topic is
    /// rendered with the supplied terminal `width`.
    pub fn execute(
        &self,
        registry: &HelpRegistry,
        width: usize,
    ) -> Result<Vec<String>, HelpCommandError> {
        match self {
            HelpCommand::Topic { topic, lang } => {
                if let Some(l) = lang {
                    // Language support is not yet implemented for user files;
                    // reject explicit language requests for now.
                    return Err(HelpCommandError::LanguageNotAvailable {
                        topic: topic.clone(),
                        lang: l.clone(),
                    });
                }

                let found = registry
                    .get(topic)
                    .or_else(|| registry.search_prefix(topic).into_iter().next())
                    .or_else(|| registry.search_fuzzy(topic).into_iter().next())
                    .ok_or_else(|| HelpCommandError::TopicNotFound(topic.clone()))?;

                let renderer = HelpRenderer::new(width);
                Ok(renderer.render(found))
            }
        }
    }

    /// Return the topic name from this command.
    pub fn topic(&self) -> &str {
        match self {
            HelpCommand::Topic { topic, .. } => topic,
        }
    }

    /// Return the requested language, if any.
    pub fn lang(&self) -> Option<&str> {
        match self {
            HelpCommand::Topic { lang, .. } => lang.as_deref(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{HelpRegistry, HelpTopic, register_builtins};

    #[test]
    fn parse_help_topic() {
        let cmd = HelpCommand::parse(":help motion_w").unwrap();
        assert_eq!(cmd.topic(), "motion_w");
        assert_eq!(cmd.lang(), None);
    }

    #[test]
    fn parse_help_topic_with_lang() {
        let cmd = HelpCommand::parse(":help motion_w@en").unwrap();
        assert_eq!(cmd.topic(), "motion_w");
        assert_eq!(cmd.lang(), Some("en"));
    }

    #[test]
    fn parse_without_leading_colon() {
        let cmd = HelpCommand::parse("help motion_w").unwrap();
        assert_eq!(cmd.topic(), "motion_w");
    }

    #[test]
    fn parse_help_abbreviation() {
        let cmd = HelpCommand::parse(":h motion_w").unwrap();
        assert_eq!(cmd.topic(), "motion_w");
    }

    #[test]
    fn parse_rejects_non_help() {
        assert!(matches!(
            HelpCommand::parse(":write"),
            Err(HelpCommandError::NotAHelpCommand(_))
        ));
    }

    #[test]
    fn parse_rejects_empty() {
        assert_eq!(HelpCommand::parse(""), Err(HelpCommandError::EmptyInput));
    }

    #[test]
    fn parse_rejects_missing_topic() {
        assert_eq!(
            HelpCommand::parse(":help"),
            Err(HelpCommandError::MissingTopic)
        );
        assert_eq!(
            HelpCommand::parse(":help   "),
            Err(HelpCommandError::MissingTopic)
        );
    }

    #[test]
    fn execute_exact_topic() {
        let mut reg = HelpRegistry::new();
        register_builtins(&mut reg);
        let cmd = HelpCommand::parse(":help motion_w").unwrap();
        let lines = cmd.execute(&reg, 80).unwrap();
        assert!(lines.iter().any(|l| l.contains("Word motion")));
    }

    #[test]
    fn execute_prefix_fallback() {
        let mut reg = HelpRegistry::new();
        register_builtins(&mut reg);
        let cmd = HelpCommand::parse(":help motion").unwrap();
        let lines = cmd.execute(&reg, 80).unwrap();
        assert!(lines.iter().any(|l| l.contains("motion")));
    }

    #[test]
    fn execute_fuzzy_fallback() {
        let mut reg = HelpRegistry::new();
        reg.register(HelpTopic::new("motion_w", "Word motion", "Move by word."));
        let cmd = HelpCommand::parse(":help mtnw").unwrap();
        let lines = cmd.execute(&reg, 80).unwrap();
        assert!(lines.iter().any(|l| l.contains("Word motion")));
    }

    #[test]
    fn execute_topic_not_found() {
        let reg = HelpRegistry::new();
        let cmd = HelpCommand::parse(":help xyzzy").unwrap();
        assert!(matches!(
            cmd.execute(&reg, 80),
            Err(HelpCommandError::TopicNotFound(_))
        ));
    }

    #[test]
    fn execute_language_rejected() {
        let mut reg = HelpRegistry::new();
        register_builtins(&mut reg);
        let cmd = HelpCommand::parse(":help motion_w@fr").unwrap();
        assert!(matches!(
            cmd.execute(&reg, 80),
            Err(HelpCommandError::LanguageNotAvailable { .. })
        ));
    }
}
