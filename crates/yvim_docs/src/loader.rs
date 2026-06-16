//! User help file loader.
//!
//! Loads markdown-like help documents from `~/.config/yvim/doc/` and the
//! project-local `./doc/` directory into a [`HelpRegistry`].

use crate::{HelpRegistry, HelpTopic};
use std::fmt;
use std::fs;
use std::io;
use std::path::{Path, PathBuf};

/// Error type for help file loading.
#[derive(Debug)]
pub enum HelpLoadError {
    /// An I/O error occurred while reading a directory or file.
    Io(io::Error),
    /// A help file has a malformed header.
    MalformedHeader {
        /// Path of the offending file.
        path: PathBuf,
        /// Details about the problem.
        reason: String,
    },
}

impl fmt::Display for HelpLoadError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            HelpLoadError::Io(e) => write!(f, "io error: {e}"),
            HelpLoadError::MalformedHeader { path, reason } => {
                write!(f, "malformed header in {}: {reason}", path.display())
            }
        }
    }
}

impl std::error::Error for HelpLoadError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            HelpLoadError::Io(e) => Some(e),
            HelpLoadError::MalformedHeader { .. } => None,
        }
    }
}

impl From<io::Error> for HelpLoadError {
    fn from(e: io::Error) -> Self {
        HelpLoadError::Io(e)
    }
}

/// Load user help files from the standard locations.
///
/// Files are read from `~/.config/yvim/doc/` and `./doc/` (in that order).
/// Later files may replace earlier topics with the same name. The returned
/// value is the number of topics loaded.
///
/// Directories that do not exist are ignored.
pub fn load_user_docs(registry: &mut HelpRegistry) -> Result<usize, HelpLoadError> {
    let mut count = 0;

    if let Some(config_dir) = user_config_doc_dir()
        && config_dir.is_dir()
    {
        count += load_from_dir(registry, &config_dir)?;
    }

    let local_doc = Path::new("doc");
    if local_doc.is_dir() {
        count += load_from_dir(registry, local_doc)?;
    }

    Ok(count)
}

/// Load every `*.md` and `*.txt` file in `dir` as a help topic.
///
/// The file stem is used as the topic name. A simple optional header may be
/// used to override the title and tags:
///
/// ```text
/// ---
/// title: My Topic
/// tags: tag1, tag2
/// see_also: other_topic
/// ---
/// ```
///
/// Lines before the first `#` heading or code fence are treated as frontmatter
/// only if they start with `title:`, `tags:` or `see_also:`.
pub fn load_from_dir(registry: &mut HelpRegistry, dir: &Path) -> Result<usize, HelpLoadError> {
    let mut count = 0;

    let mut entries: Vec<PathBuf> = Vec::new();
    for entry in fs::read_dir(dir)? {
        let entry = entry?;
        let path = entry.path();
        if path.is_file() {
            let ext = path.extension().and_then(|e| e.to_str()).unwrap_or("");
            if ext.eq_ignore_ascii_case("md") || ext.eq_ignore_ascii_case("txt") {
                entries.push(path);
            }
        }
    }

    entries.sort();

    for path in entries {
        let topic = load_topic_file(&path)?;
        registry.register(topic);
        count += 1;
    }

    Ok(count)
}

/// Load a single help topic from a file.
pub fn load_topic_file(path: &Path) -> Result<HelpTopic, HelpLoadError> {
    let content = fs::read_to_string(path)?;
    let stem = path
        .file_stem()
        .and_then(|s| s.to_str())
        .unwrap_or("unnamed")
        .to_string();

    let (title, tags, see_also, body) = parse_frontmatter(&content, &stem);

    let mut topic = HelpTopic::new(stem, title, body);
    for tag in tags {
        topic = topic.with_tag(tag);
    }
    for see in see_also {
        topic = topic.with_see_also(see);
    }

    Ok(topic)
}

/// Parse an optional frontmatter block and return the remaining body.
fn parse_frontmatter(
    content: &str,
    fallback_title: &str,
) -> (String, Vec<String>, Vec<String>, String) {
    let mut title = fallback_title.to_string();
    let mut tags = Vec::new();
    let mut see_also = Vec::new();

    let mut lines = content.lines().peekable();

    // Consume optional `---` opener.
    if lines.peek() == Some(&"---") {
        lines.next();
    }

    while let Some(line) = lines.peek() {
        let trimmed = line.trim();
        if trimmed == "---" {
            lines.next();
            break;
        }

        if let Some(value) = trimmed.strip_prefix("title:") {
            title = value.trim().to_string();
            lines.next();
        } else if let Some(value) = trimmed.strip_prefix("tags:") {
            for tag in value.split(',') {
                let tag = tag.trim();
                if !tag.is_empty() {
                    tags.push(tag.to_string());
                }
            }
            lines.next();
        } else if let Some(value) = trimmed.strip_prefix("see_also:") {
            for item in value.split(',') {
                let item = item.trim();
                if !item.is_empty() {
                    see_also.push(item.to_string());
                }
            }
            lines.next();
        } else {
            // First non-header line: stop parsing frontmatter.
            break;
        }
    }

    let body: String = lines.collect::<Vec<_>>().join("\n");
    (title, tags, see_also, body)
}

/// Return the user config doc directory `~/.config/yvim/doc`, if it exists.
fn user_config_doc_dir() -> Option<PathBuf> {
    #[cfg(target_os = "windows")]
    {
        std::env::var_os("APPDATA")
            .map(PathBuf::from)
            .map(|p| p.join("yvim").join("doc"))
    }
    #[cfg(not(target_os = "windows"))]
    {
        std::env::var_os("HOME")
            .map(PathBuf::from)
            .map(|p| p.join(".config").join("yvim").join("doc"))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::Write;

    #[test]
    fn parse_frontmatter_extracts_metadata() {
        let input = "---\ntitle: My Topic\ntags: a, b\nsee_also: other\n---\nBody line.";
        let (title, tags, see_also, body) = parse_frontmatter(input, "fallback");
        assert_eq!(title, "My Topic");
        assert_eq!(tags, vec!["a", "b"]);
        assert_eq!(see_also, vec!["other"]);
        assert_eq!(body, "Body line.");
    }

    #[test]
    fn parse_frontmatter_without_delimiter() {
        let input = "Just body text.";
        let (title, tags, see_also, body) = parse_frontmatter(input, "fallback");
        assert_eq!(title, "fallback");
        assert!(tags.is_empty());
        assert!(see_also.is_empty());
        assert_eq!(body, "Just body text.");
    }

    #[test]
    fn load_topic_file_uses_stem() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("my_topic.md");
        let mut file = fs::File::create(&path).unwrap();
        write!(file, "---\ntitle: Custom\n---\nHello.").unwrap();

        let topic = load_topic_file(&path).unwrap();
        assert_eq!(topic.name, "my_topic");
        assert_eq!(topic.title, "Custom");
        assert!(topic.content.contains("Hello."));
    }

    #[test]
    fn load_from_dir_loads_multiple_files() {
        let dir = tempfile::tempdir().unwrap();
        fs::write(dir.path().join("a.md"), "Topic A.").unwrap();
        fs::write(dir.path().join("b.txt"), "Topic B.").unwrap();
        fs::write(dir.path().join("ignored.rs"), "ignored").unwrap();

        let mut reg = HelpRegistry::new();
        let count = load_from_dir(&mut reg, dir.path()).unwrap();
        assert_eq!(count, 2);
        assert!(reg.get("a").is_some());
        assert!(reg.get("b").is_some());
        assert!(reg.get("ignored").is_none());
    }

    #[test]
    fn load_user_docs_ignores_missing_dirs() {
        // Use a temporary HOME so that ~/.config/yvim/doc does not exist.
        let home = tempfile::tempdir().unwrap();
        // SAFETY: this test is single-threaded and no other code reads HOME.
        unsafe { std::env::set_var("HOME", home.path()) };

        let mut reg = HelpRegistry::new();
        let count = load_user_docs(&mut reg).unwrap();
        assert_eq!(count, 0);
    }
}
