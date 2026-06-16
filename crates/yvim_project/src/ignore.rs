//! `.gitignore` parsing and matching.
//!
//! Supports the core gitignore features used by real repositories:
//!
//! - blank lines and `#` comments
//! - `!` negation
//! - `/foo` anchored patterns vs `foo` unanchored patterns
//! - `dir/` directory-only patterns
//! - `*` and `?` wildcards (within one path component)
//! - `**` globstar
//! - `[abc]` and `[!abc]` character classes, including ranges like `[a-z]`
//!
//! Rules are scoped to the directory containing the `.gitignore` file that
//! defined them, so a `Gitignore` instance is always tied to a base path and
//! checks project-relative paths.

use std::path::{Path, PathBuf};

use crate::error::{Error, Result};

/// A single compiled gitignore rule.
#[derive(Debug, Clone)]
struct Rule {
    pattern: Pattern,
    negate: bool,
}

impl Rule {
    fn is_match(&self, components: &[&str], is_dir: bool) -> bool {
        self.pattern.is_match(components, is_dir)
    }
}

/// A parsed gitignore pattern.
#[derive(Debug, Clone)]
struct Pattern {
    /// `true` when the pattern contains a non-trailing `/` (including a leading
    /// `/`), meaning it is matched relative to the `.gitignore` base.
    anchored: bool,
    /// `true` when the original pattern ended with `/`.
    dir_only: bool,
    /// Path segments. `**` is represented by [`PatternPart::Globstar`].
    parts: Vec<PatternPart>,
}

#[derive(Debug, Clone)]
enum PatternPart {
    /// A glob pattern that matches exactly one path component.
    Glob(String),
    /// The `**` token, which matches zero or more whole path components.
    Globstar,
}

impl Pattern {
    fn is_match(&self, components: &[&str], is_dir: bool) -> bool {
        if self.anchored {
            self.match_from(components, 0, is_dir)
        } else {
            (0..components.len()).any(|start| self.match_from(components, start, is_dir))
        }
    }

    /// Match the pattern parts against `components[start..]`.
    ///
    /// A match succeeds when every pattern part is consumed. If the consumed
    /// prefix is shorter than the full path, the last matched component is
    /// treated as a directory prefix, so the whole path is ignored (this mirrors
    /// git's behaviour where ignoring a directory ignores its contents).
    fn match_from(&self, components: &[&str], start: usize, is_dir: bool) -> bool {
        self.match_recursive(components, start, 0, is_dir)
    }

    fn match_recursive(
        &self,
        components: &[&str],
        path_idx: usize,
        pat_idx: usize,
        is_dir: bool,
    ) -> bool {
        if pat_idx == self.parts.len() {
            if path_idx >= components.len() {
                // Full match: directory-only patterns require a directory.
                return !self.dir_only || is_dir;
            }
            // Prefix match: the matched prefix is a directory.
            return true;
        }

        if path_idx > components.len() {
            return false;
        }

        match &self.parts[pat_idx] {
            PatternPart::Globstar => {
                // `**` may consume zero or more components.
                let remaining = components.len() - path_idx;
                for n in 0..=remaining {
                    if self.match_recursive(components, path_idx + n, pat_idx + 1, is_dir) {
                        return true;
                    }
                }
                false
            }
            PatternPart::Glob(pattern) => {
                if path_idx >= components.len() {
                    return false;
                }
                if !glob_match(components[path_idx], pattern) {
                    return false;
                }
                self.match_recursive(components, path_idx + 1, pat_idx + 1, is_dir)
            }
        }
    }
}

/// Parse one non-empty, non-comment line into a rule.
fn parse_line(line: &str) -> Option<Rule> {
    let line = line.trim_start();
    if line.is_empty() {
        return None;
    }

    // Comment lines start with `#` unless the `#` is escaped.
    if line.starts_with('#') && !line.starts_with("\\#") {
        return None;
    }

    // Negation lines start with `!` unless the `!` is escaped.
    let (pattern, negate) = if line.starts_with("\\!") {
        // Escaped leading `!`: keep the backslash so the glob matcher treats
        // the `!` as a literal character.
        (line.to_string(), false)
    } else if let Some(rest) = line.strip_prefix('!') {
        (rest.to_string(), true)
    } else {
        (line.to_string(), false)
    };

    let pattern = trim_trailing_whitespace(&pattern);

    // Directory-only patterns end with `/`.
    let dir_only = pattern.ends_with('/');
    let pattern = if dir_only {
        pattern.trim_end_matches('/').to_string()
    } else {
        pattern
    };

    // A non-trailing `/` anchors the pattern to the `.gitignore` directory.
    let anchored = pattern.starts_with('/') || pattern.contains('/');
    let pattern = pattern.trim_start_matches('/').to_string();

    if pattern.is_empty() {
        return None;
    }

    let parts = pattern
        .split('/')
        .filter(|s| !s.is_empty())
        .map(|s| {
            if s == "**" {
                PatternPart::Globstar
            } else {
                PatternPart::Glob(s.to_string())
            }
        })
        .collect();

    Some(Rule {
        pattern: Pattern {
            anchored,
            dir_only,
            parts,
        },
        negate,
    })
}

/// Remove trailing spaces/tabs unless they are escaped with a backslash.
/// An escaped trailing whitespace character is kept, but the escaping
/// backslash is removed.
fn trim_trailing_whitespace(s: &str) -> String {
    let mut result = s.to_string();
    while let Some(b' ') | Some(b'\t') = result.as_bytes().last() {
        let len = result.len();
        if len >= 2 && result.as_bytes()[len - 2] == b'\\' {
            // Escaped whitespace: remove backslash and keep it.
            result.remove(len - 2);
            break;
        }
        result.pop();
    }
    result
}

/// Convert a path into a list of UTF-8 components.
fn path_components(path: &Path) -> Option<Vec<&str>> {
    path.components().map(|c| c.as_os_str().to_str()).collect()
}

/// Glob matcher for a single path component.
///
/// Supports `*`, `?`, `[abc]`, `[!abc]`, `[a-z]`, and `\` escaping.
fn glob_match(text: &str, pattern: &str) -> bool {
    let text: Vec<char> = text.chars().collect();
    let tokens = match parse_glob(pattern) {
        Some(t) => t,
        None => return false,
    };

    let mut dp = vec![vec![false; tokens.len() + 1]; text.len() + 1];
    dp[0][0] = true;

    for j in 1..=tokens.len() {
        dp[0][j] = dp[0][j - 1] && matches!(tokens[j - 1], GlobToken::Star);
    }

    for i in 1..=text.len() {
        for j in 1..=tokens.len() {
            dp[i][j] = match &tokens[j - 1] {
                GlobToken::Star => dp[i][j - 1] || dp[i - 1][j],
                GlobToken::Question => dp[i - 1][j - 1],
                GlobToken::Literal(c) => *c == text[i - 1] && dp[i - 1][j - 1],
                GlobToken::Class { negate, chars } => {
                    let c = text[i - 1];
                    let in_class = chars.contains(&c);
                    let matched = if *negate { !in_class } else { in_class };
                    matched && dp[i - 1][j - 1]
                }
            };
        }
    }

    dp[text.len()][tokens.len()]
}

#[derive(Debug, Clone)]
enum GlobToken {
    Star,
    Question,
    Literal(char),
    Class { negate: bool, chars: Vec<char> },
}

fn parse_glob(pattern: &str) -> Option<Vec<GlobToken>> {
    let chars: Vec<char> = pattern.chars().collect();
    let mut tokens = Vec::new();
    let mut i = 0;

    while i < chars.len() {
        match chars[i] {
            '\\' if i + 1 < chars.len() => {
                tokens.push(GlobToken::Literal(chars[i + 1]));
                i += 2;
            }
            '*' => {
                tokens.push(GlobToken::Star);
                i += 1;
            }
            '?' => {
                tokens.push(GlobToken::Question);
                i += 1;
            }
            '[' => {
                i += 1;
                let mut negate = false;
                if i < chars.len() && chars[i] == '!' {
                    negate = true;
                    i += 1;
                }

                // An empty class `[]` or `[!]` is invalid.
                if i >= chars.len() {
                    return None;
                }

                let mut class_chars = Vec::new();
                // A leading `]` inside a class is a literal `]`.
                if chars[i] == ']' {
                    class_chars.push(']');
                    i += 1;
                }

                while i < chars.len() && chars[i] != ']' {
                    // Range like `a-z`. The `-` must be between two characters
                    // and must not be immediately followed by the closing `]`.
                    if chars[i] == '-'
                        && !class_chars.is_empty()
                        && i + 1 < chars.len()
                        && chars[i + 1] != ']'
                    {
                        let start = *class_chars.last().unwrap();
                        let end = chars[i + 1];
                        if start <= end {
                            for c in start..=end {
                                if !class_chars.contains(&c) {
                                    class_chars.push(c);
                                }
                            }
                        }
                        i += 2;
                    } else {
                        class_chars.push(chars[i]);
                        i += 1;
                    }
                }

                if i >= chars.len() {
                    return None;
                }
                i += 1; // skip `]`

                tokens.push(GlobToken::Class {
                    negate,
                    chars: class_chars,
                });
            }
            c => {
                tokens.push(GlobToken::Literal(c));
                i += 1;
            }
        }
    }

    Some(tokens)
}

/// A `.gitignore` file parsed relative to a base directory.
///
/// Use [`Gitignore::from_path`] to read a `.gitignore` from disk, or construct
/// one from an in-memory string with [`Gitignore::from_contents`]. Paths passed
/// to [`Gitignore::is_ignored`] must be relative to `base`.
#[derive(Debug, Clone)]
pub struct Gitignore {
    base: PathBuf,
    rules: Vec<Rule>,
}

impl Gitignore {
    /// Read a `.gitignore` file from the given path.
    ///
    /// The parent directory of `path` becomes the base against which relative
    /// paths are resolved.
    ///
    /// # Errors
    ///
    /// Returns [`Error::Io`] if the file cannot be read.
    pub fn from_path(path: impl AsRef<Path>) -> Result<Self> {
        let path = path.as_ref();
        let base = path
            .parent()
            .map(Path::to_path_buf)
            .unwrap_or_else(|| PathBuf::from("."));
        let contents = std::fs::read_to_string(path).map_err(|e| Error::Io {
            path: path.to_path_buf(),
            source: e,
        })?;
        Ok(Self::from_contents(base, &contents))
    }

    /// Parse gitignore-style patterns from a string.
    #[must_use]
    pub fn from_contents(base: impl AsRef<Path>, contents: &str) -> Self {
        let base = base.as_ref().to_path_buf();
        let rules = contents.lines().filter_map(parse_line).collect();
        Self { base, rules }
    }

    /// Returns `true` if `relative_path` is ignored by this gitignore file.
    ///
    /// `relative_path` must be relative to the gitignore base. `is_dir`
    /// indicates whether the path refers to a directory.
    #[must_use]
    pub fn is_ignored(&self, relative_path: impl AsRef<Path>, is_dir: bool) -> bool {
        let path = relative_path.as_ref();
        let components = match path_components(path) {
            Some(c) => c,
            None => return false,
        };
        self.match_with_components(&components, is_dir).1
    }

    /// Returns `(matched_any_rule, ignored)` for a path already split into
    /// UTF-8 components.
    fn match_with_components(&self, components: &[&str], is_dir: bool) -> (bool, bool) {
        let mut matched = false;
        let mut ignored = false;
        for rule in &self.rules {
            if rule.is_match(components, is_dir) {
                matched = true;
                ignored = !rule.negate;
            }
        }
        (matched, ignored)
    }

    /// The base directory this gitignore applies to.
    #[must_use]
    pub fn base(&self) -> &Path {
        &self.base
    }
}

/// A collection of gitignore rules loaded from one or more `.gitignore` files.
///
/// Rules are applied in the order they are added, so later rules override
/// earlier ones. This matches git's behaviour where nested `.gitignore` files
/// take precedence over parent files and later lines in a file take precedence
/// over earlier lines.
#[derive(Debug, Default, Clone)]
pub struct IgnoreSet {
    gitignores: Vec<Gitignore>,
}

impl IgnoreSet {
    /// Create an empty ignore set.
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// Load `.gitignore` from the given directory, if it exists.
    ///
    /// # Errors
    ///
    /// Returns [`Error::Io`] if the file exists but cannot be read.
    pub fn load_gitignore(&mut self, dir: impl AsRef<Path>) -> Result<()> {
        let dir = dir.as_ref();
        let path = dir.join(".gitignore");
        if !path.is_file() {
            return Ok(());
        }
        self.gitignores.push(Gitignore::from_path(path)?);
        Ok(())
    }

    /// Parse gitignore-style patterns and add them scoped to `base`.
    #[cfg(test)]
    fn add_patterns(&mut self, base: impl AsRef<Path>, contents: &str) {
        self.gitignores
            .push(Gitignore::from_contents(base, contents));
    }

    /// Returns `true` if the given absolute path should be ignored.
    pub(crate) fn is_ignored(&self, path: &Path, is_dir: bool) -> bool {
        let mut ignored = false;
        for gitignore in &self.gitignores {
            let rel = match path.strip_prefix(&gitignore.base) {
                Ok(r) => r,
                Err(_) => continue,
            };
            let components = match path_components(rel) {
                Some(c) => c,
                None => continue,
            };
            let (matched, result) = gitignore.match_with_components(&components, is_dir);
            if matched {
                ignored = result;
            }
        }
        ignored
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    // ------------------------------------------------------------------
    // Glob component matcher
    // ------------------------------------------------------------------

    #[test]
    fn test_glob_match_literals() {
        assert!(glob_match("target", "target"));
        assert!(!glob_match("target", "src"));
    }

    #[test]
    fn test_glob_match_wildcards() {
        assert!(glob_match("target", "targ?t"));
        assert!(glob_match("target", "t*"));
        assert!(glob_match("target", "*et"));
        assert!(glob_match("foo.rs", "*.rs"));
        assert!(!glob_match("foo.rs", "*.py"));
        assert!(glob_match("abc", "a*c"));
        assert!(!glob_match("ab", "a*c"));
    }

    #[test]
    fn test_glob_match_escapes() {
        assert!(glob_match("foo*bar", "foo\\*bar"));
        assert!(!glob_match("fooxbar", "foo\\*bar"));
        assert!(glob_match("foo?bar", "foo\\?bar"));
        assert!(glob_match("foo[bar", "foo\\[bar"));
    }

    #[test]
    fn test_glob_match_char_class() {
        assert!(glob_match("a", "[abc]"));
        assert!(glob_match("b", "[abc]"));
        assert!(!glob_match("d", "[abc]"));

        assert!(!glob_match("a", "[!abc]"));
        assert!(glob_match("d", "[!abc]"));

        assert!(glob_match("m", "[a-z]"));
        assert!(!glob_match("M", "[a-z]"));
        assert!(glob_match("5", "[0-9]"));

        assert!(glob_match("]", "[]]"));
        assert!(!glob_match("a", "[]]"));
    }

    // ------------------------------------------------------------------
    // Gitignore single-file parsing and matching
    // ------------------------------------------------------------------

    #[test]
    fn test_gitignore_comments_and_blanks() {
        let gi =
            Gitignore::from_contents("/project", "\n# a comment\n\n*.log\n# another comment\n");
        assert!(gi.is_ignored("debug.log", false));
        assert!(!gi.is_ignored("debug.rs", false));
    }

    #[test]
    fn test_gitignore_negation() {
        let gi = Gitignore::from_contents("/project", "*.log\n!important.log\n");
        assert!(gi.is_ignored("debug.log", false));
        assert!(!gi.is_ignored("important.log", false));
    }

    #[test]
    fn test_gitignore_anchored_vs_unanchored() {
        let gi = Gitignore::from_contents("/project", "build\n/target\n");

        // Unanchored `build` matches anywhere.
        assert!(gi.is_ignored("build", true));
        assert!(gi.is_ignored("src/build", true));
        assert!(gi.is_ignored("build/output.txt", false));

        // Anchored `/target` matches only at the root.
        assert!(gi.is_ignored("target", true));
        assert!(gi.is_ignored("target/debug", true));
        assert!(!gi.is_ignored("src/target", true));
    }

    #[test]
    fn test_gitignore_directory_only() {
        let gi = Gitignore::from_contents("/project", "build/\n");

        assert!(gi.is_ignored("build", true));
        assert!(gi.is_ignored("build/output.txt", false));
        assert!(gi.is_ignored("src/build", true));

        // A file named `build` is not ignored.
        assert!(!gi.is_ignored("build", false));
    }

    #[test]
    fn test_gitignore_globstar() {
        let gi = Gitignore::from_contents("/project", "**/foo\n");
        assert!(gi.is_ignored("foo", true));
        assert!(gi.is_ignored("a/foo", false));
        assert!(gi.is_ignored("a/b/foo", false));
        assert!(!gi.is_ignored("a/foobar", false));

        let gi2 = Gitignore::from_contents("/project", "foo/**\n");
        assert!(gi2.is_ignored("foo", true));
        assert!(gi2.is_ignored("foo/bar", false));
        assert!(gi2.is_ignored("foo/bar/baz", false));
        assert!(!gi2.is_ignored("bar/foo", true));

        let gi3 = Gitignore::from_contents("/project", "**/foo/**\n");
        assert!(gi3.is_ignored("foo", true));
        assert!(gi3.is_ignored("a/foo", true));
        assert!(gi3.is_ignored("a/foo/bar", false));
        assert!(!gi3.is_ignored("foobar", true));
    }

    #[test]
    fn test_gitignore_char_classes() {
        let gi = Gitignore::from_contents("/project", "*.[oa]\n[!a-z].txt\n");
        assert!(gi.is_ignored("lib.o", false));
        assert!(gi.is_ignored("lib.a", false));
        assert!(!gi.is_ignored("lib.rs", false));

        assert!(gi.is_ignored("A.txt", false));
        assert!(!gi.is_ignored("a.txt", false));
    }

    #[test]
    fn test_gitignore_escaped_specials() {
        let gi = Gitignore::from_contents("/project", "\\#notcomment\n\\!notnegate\n");
        assert!(gi.is_ignored("#notcomment", false));
        assert!(!gi.is_ignored("notcomment", false));
        assert!(gi.is_ignored("!notnegate", false));
        assert!(!gi.is_ignored("notnegate", false));
    }

    #[test]
    fn test_gitignore_trailing_whitespace() {
        let gi = Gitignore::from_contents("/project", "foo\\ \nbar \n");
        assert!(gi.is_ignored("foo ", false));
        assert!(!gi.is_ignored("foo", false));
        assert!(gi.is_ignored("bar", false));
        assert!(!gi.is_ignored("bar ", false));
    }

    #[test]
    fn test_gitignore_middle_slash_anchors() {
        let gi = Gitignore::from_contents("/project", "src/*.rs\n");
        assert!(gi.is_ignored("src/main.rs", false));
        assert!(!gi.is_ignored("src/sub/main.rs", false));
        assert!(!gi.is_ignored("main.rs", false));
    }

    #[test]
    fn test_gitignore_prefix_directory_propagation() {
        let gi = Gitignore::from_contents("/project", "/target\n");
        assert!(gi.is_ignored("target", true));
        assert!(gi.is_ignored("target/debug/lib.rlib", false));
    }

    // ------------------------------------------------------------------
    // IgnoreSet combining multiple gitignore files
    // ------------------------------------------------------------------

    #[test]
    fn test_ignore_set_basic() {
        let mut ignores = IgnoreSet::new();
        ignores.add_patterns("/project", "*.log\n/target\n!important.log\n");

        let root = Path::new("/project");
        assert!(ignores.is_ignored(&root.join("debug.log"), false));
        assert!(ignores.is_ignored(&root.join("target"), true));
        assert!(ignores.is_ignored(&root.join("target").join("debug"), true));
        assert!(!ignores.is_ignored(&root.join("important.log"), false));
        assert!(!ignores.is_ignored(&root.join("src").join("main.rs"), false));
    }

    #[test]
    fn test_ignore_set_scoped_to_base() {
        let mut ignores = IgnoreSet::new();
        // A `.gitignore` inside `/project/sub` should not affect `/project`.
        ignores.add_patterns("/project/sub", "secret\n");

        let root = Path::new("/project");
        assert!(!ignores.is_ignored(&root.join("secret"), false));
        assert!(ignores.is_ignored(&root.join("sub").join("secret"), false));
    }

    #[test]
    fn test_ignore_set_nested_overrides_parent() {
        let mut ignores = IgnoreSet::new();
        ignores.add_patterns("/project", "*.log\n");
        ignores.add_patterns("/project/sub", "!keep.log\n");

        let root = Path::new("/project");
        assert!(ignores.is_ignored(&root.join("debug.log"), false));
        assert!(ignores.is_ignored(&root.join("sub").join("other.log"), false));
        assert!(!ignores.is_ignored(&root.join("sub").join("keep.log"), false));
    }

    #[test]
    fn test_gitignore_from_path_reads_file() {
        use std::fs;
        let tmp = tempfile::TempDir::new().unwrap();
        let gitignore_path = tmp.path().join(".gitignore");
        fs::write(&gitignore_path, "*.tmp\nbuild/\n").unwrap();

        let gi = Gitignore::from_path(&gitignore_path).unwrap();
        assert_eq!(gi.base(), tmp.path());
        assert!(gi.is_ignored("foo.tmp", false));
        assert!(gi.is_ignored("build", true));
        assert!(!gi.is_ignored("foo.rs", false));
    }

    #[test]
    fn test_gitignore_real_repo_scenario() {
        let gi = Gitignore::from_contents(
            "/project",
            r#"# Rust
/target
/Cargo.lock

# IDE
.idea/
.vscode/

# Logs
*.log
!important.log

# Nested build dirs
**/node_modules/
"#,
        );

        assert!(gi.is_ignored("target", true));
        assert!(gi.is_ignored("target/debug/lib.rlib", false));
        assert!(gi.is_ignored("Cargo.lock", false));
        assert!(gi.is_ignored(".idea", true));
        assert!(gi.is_ignored(".idea/workspace.xml", false));
        assert!(gi.is_ignored("debug.log", false));
        assert!(!gi.is_ignored("important.log", false));
        assert!(gi.is_ignored("node_modules", true));
        assert!(gi.is_ignored("frontend/node_modules", true));
        assert!(!gi.is_ignored("src/main.rs", false));
    }

    // ------------------------------------------------------------------
    // Additional parsing and edge cases
    // ------------------------------------------------------------------

    #[test]
    fn test_gitignore_empty_contents() {
        let gi = Gitignore::from_contents("/project", "");
        assert!(!gi.is_ignored("anything", false));
        assert!(!gi.is_ignored("anything", true));
    }

    #[test]
    fn test_gitignore_comments_and_blanks_only() {
        let gi = Gitignore::from_contents("/project", "# comment\n\n  \n# another\n");
        assert!(!gi.is_ignored("file", false));
    }

    #[test]
    fn test_gitignore_base_accessor() {
        let gi = Gitignore::from_contents("/project", "*.log\n");
        assert_eq!(gi.base(), Path::new("/project"));
    }

    #[test]
    fn test_gitignore_from_path_missing_file_errors() {
        let err = Gitignore::from_path("/does/not/exist/.gitignore").unwrap_err();
        assert!(matches!(err, Error::Io { .. }));
    }

    #[test]
    fn test_ignore_set_load_missing_file_is_ok() {
        let tmp = tempfile::TempDir::new().unwrap();
        let mut set = IgnoreSet::new();
        assert!(set.load_gitignore(tmp.path()).is_ok());
    }

    #[test]
    fn test_ignore_set_load_existing_file() {
        use std::fs;
        let tmp = tempfile::TempDir::new().unwrap();
        fs::write(tmp.path().join(".gitignore"), "*.tmp\n").unwrap();
        let mut set = IgnoreSet::new();
        set.load_gitignore(tmp.path()).unwrap();
        assert!(set.is_ignored(&tmp.path().join("a.tmp"), false));
    }

    #[test]
    fn test_glob_invalid_class_returns_false() {
        assert!(!glob_match("a", "[abc"));
        assert!(!glob_match("a", "[abc[!"));
    }

    #[test]
    fn test_glob_class_literal_dash() {
        assert!(glob_match("-", "[-]"));
        assert!(!glob_match("a", "[-]"));
        assert!(glob_match("a", "[-a]"));
        assert!(glob_match("-", "[-a]"));
    }

    #[test]
    fn test_glob_class_trailing_dash_is_literal() {
        // `[a-]` matches 'a' or '-' (dash at end of class is literal).
        assert!(glob_match("a", "[a-]"));
        assert!(glob_match("-", "[a-]"));
        assert!(!glob_match("b", "[a-]"));
    }

    #[test]
    fn test_glob_class_negated_literal_dash() {
        assert!(!glob_match("-", "[!-]"));
        assert!(glob_match("a", "[!-]"));
    }

    #[test]
    fn test_glob_escaped_specials_in_middle() {
        assert!(glob_match("foo#bar", "foo\\#bar"));
        assert!(glob_match("foo!bar", "foo\\!bar"));
        assert!(glob_match("foo bar", "foo\\ bar"));
    }

    #[test]
    fn test_glob_class_decreasing_range() {
        // A decreasing range is ignored, leaving only the start character.
        assert!(glob_match("z", "[z-a]"));
        assert!(!glob_match("a", "[z-a]"));
        assert!(!glob_match("-", "[z-a]"));
    }

    #[test]
    fn test_gitignore_double_negation_re_ignores() {
        let gi = Gitignore::from_contents("/project", "*.log\n!important.log\n*.log\n");
        assert!(gi.is_ignored("important.log", false));
    }

    #[test]
    fn test_gitignore_globstar_zero_components() {
        let gi = Gitignore::from_contents(
            "/project", "**/foo
",
        );
        assert!(gi.is_ignored("foo", false));
        assert!(gi.is_ignored("foo", true));
    }

    #[test]
    fn test_gitignore_globstar_middle() {
        let gi = Gitignore::from_contents(
            "/project", "a/**/b
",
        );
        assert!(gi.is_ignored("a/b", false));
        assert!(gi.is_ignored("a/x/b", false));
        assert!(gi.is_ignored("a/x/y/b", false));
        assert!(!gi.is_ignored("ab", false));
        assert!(!gi.is_ignored("b/a", false));
    }

    #[test]
    fn test_gitignore_globstar_suffix_not_unanchored() {
        let gi = Gitignore::from_contents(
            "/project", "foo/**
",
        );
        assert!(!gi.is_ignored("bar/foo", false));
    }

    #[test]
    fn test_gitignore_escaped_space_in_middle() {
        let gi = Gitignore::from_contents(
            "/project",
            "foo\\ bar
",
        );
        assert!(gi.is_ignored("foo bar", false));
        assert!(!gi.is_ignored("foobar", false));
    }

    #[test]
    fn test_gitignore_pattern_with_tabs() {
        let gi = Gitignore::from_contents(
            "/project",
            "foo\tbar
",
        );
        assert!(gi.is_ignored("foo\tbar", false));
    }

    #[test]
    fn test_gitignore_non_utf8_path_is_not_ignored() {
        let gi = Gitignore::from_contents(
            "/project", "*.log
",
        );
        // Invalid UTF-8 in a path component causes is_ignored to return false.
        use std::ffi::OsStr;
        use std::os::unix::ffi::OsStrExt;
        let bad = Path::new(OsStr::from_bytes(b"\xff\xff.log"));
        assert!(!gi.is_ignored(bad, false));
    }

    // ------------------------------------------------------------------
    // Property tests for glob matching
    // ------------------------------------------------------------------

    use quickcheck::{Arbitrary, Gen};

    /// A single path component without glob metacharacters.
    #[derive(Debug, Clone)]
    struct Literal(String);

    impl Arbitrary for Literal {
        fn arbitrary(g: &mut Gen) -> Self {
            let len = usize::arbitrary(g).rem_euclid(8);
            let alphabet: Vec<char> = "abcdefghijklmnopqrstuvwxyz0123456789_".chars().collect();
            let s: String = (0..len)
                .map(|_| {
                    let idx = usize::arbitrary(g).rem_euclid(alphabet.len());
                    alphabet[idx]
                })
                .collect();
            Self(s)
        }
    }

    quickcheck::quickcheck! {
        fn glob_literal_matches_itself(lit: Literal) -> bool {
            glob_match(&lit.0, &lit.0)
        }

        fn glob_star_matches_anything(lit: Literal) -> bool {
            glob_match(&lit.0, "*")
        }

        fn glob_question_matches_single_char(c: char) -> bool {
            let s = c.to_string();
            // Only true for non-surrogate, single-char strings; char is always valid.
            glob_match(&s, "?") && !glob_match("ab", "?")
        }

        fn glob_class_matches_its_members(c: char) -> bool {
            // Only test characters that are safe inside a character class.
            if !c.is_ascii_alphanumeric() {
                return true;
            }
            let s = c.to_string();
            let pat = format!("[{c}]");
            glob_match(&s, &pat)
        }
    }
}
