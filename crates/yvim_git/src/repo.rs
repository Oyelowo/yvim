use crate::command::run_git;
use crate::{Branch, Commit, DiffHunk, Error, Remote, Stash, Status};
use chrono::{DateTime, Utc};
use std::path::{Path, PathBuf};

/// A discovered git repository.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Repo {
    /// Absolute path to the repository root.
    pub root: PathBuf,
    /// Path to the `.git` directory.
    pub git_dir: PathBuf,
}

/// Status of a single file in the working tree.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FileStatus {
    /// Path relative to repo root.
    pub path: PathBuf,
    /// Git status.
    pub status: Status,
}

/// Information about a blamed line.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct BlameLine {
    /// Commit hash.
    pub hash: String,
    /// Author name.
    pub author: String,
    /// Commit timestamp.
    pub timestamp: Option<DateTime<Utc>>,
}

impl Repo {
    /// Discover a git repository starting from `start`.
    ///
    /// `start` may be a file or directory inside the repo.
    pub async fn discover(start: impl AsRef<Path>) -> Result<Self, Error> {
        let path = start.as_ref();
        let dir = if path.is_file() {
            path.parent().unwrap_or(path)
        } else if path.is_dir() {
            path
        } else {
            // The path may not exist (e.g. a deleted file). Discover from its
            // parent directory instead.
            path.parent().unwrap_or(path)
        };
        let output = match run_git(dir, &["rev-parse", "--show-toplevel"]).await {
            Ok(o) => o,
            Err(Error::GitCommand(_)) => return Err(Error::NotARepo),
            Err(e) => return Err(e),
        };
        let root = PathBuf::from(output.trim());
        let git_dir = root.join(".git");
        if !git_dir.exists() {
            return Err(Error::NotARepo);
        }
        tracing::info!(?root, "discovered git repository");
        Ok(Self { root, git_dir })
    }

    /// Read a repository configuration value.
    pub async fn config(&self, key: &str) -> Result<Option<String>, Error> {
        match run_git(&self.root, &["config", key]).await {
            Ok(out) => Ok(Some(out.trim().to_string())),
            Err(Error::GitCommand(_)) => Ok(None),
            Err(e) => Err(e),
        }
    }

    /// Get the working-tree status of all files.
    pub async fn status(&self) -> Result<Vec<FileStatus>, Error> {
        let out = run_git(&self.root, &["status", "--porcelain", "-uall"]).await?;
        let mut result = Vec::new();
        for line in out.lines() {
            if line.len() < 3 {
                continue;
            }
            let code = &line[..2];
            let raw_path = &line[3..];
            let (path, status) = parse_status_line(code, raw_path);
            result.push(FileStatus { path, status });
        }
        tracing::debug!(count = result.len(), "parsed git status");
        Ok(result)
    }

    /// Get the current branch information.
    pub async fn current_branch(&self) -> Result<Option<Branch>, Error> {
        let name = match run_git(&self.root, &["rev-parse", "--abbrev-ref", "HEAD"]).await {
            Ok(n) => n.trim().to_string(),
            Err(Error::GitCommand(_)) => return Ok(None),
            Err(e) => return Err(e),
        };
        if name == "HEAD" {
            return Ok(None);
        }
        let upstream = run_git(&self.root, &["rev-parse", "--abbrev-ref", "@{upstream}"])
            .await
            .ok()
            .map(|s| s.trim().to_string());
        let (ahead, behind) = match run_git(
            &self.root,
            &["rev-list", "--left-right", "--count", "HEAD...@{upstream}"],
        )
        .await
        {
            Ok(count) => parse_ahead_behind(&count),
            Err(_) => (0, 0),
        };
        let remote = upstream
            .as_ref()
            .and_then(|u| u.split('/').next().map(String::from));
        Ok(Some(Branch {
            name,
            remote,
            upstream,
            ahead,
            behind,
            is_current: true,
            is_remote: false,
        }))
    }

    /// Get the last `n` commits.
    pub async fn log(&self, n: usize) -> Result<Vec<Commit>, Error> {
        let out = match run_git(
            &self.root,
            &[
                "log",
                "--format=%H%n%an%n%ad%n%s%n--COMMIT--",
                "-n",
                &n.to_string(),
                "--date=iso-strict",
            ],
        )
        .await
        {
            Ok(o) => o,
            Err(Error::GitCommand(_)) => return Ok(Vec::new()),
            Err(e) => return Err(e),
        };
        let mut commits = Vec::new();
        for block in out.split("\n--COMMIT--") {
            let lines: Vec<&str> = block.trim().lines().collect();
            if lines.len() < 4 {
                continue;
            }
            let hash = lines[0].to_string();
            let author = lines[1].to_string();
            let timestamp = parse_timestamp(lines[2])?;
            let message = lines[3].to_string();
            commits.push(Commit {
                hash,
                author,
                message,
                timestamp,
            });
        }
        Ok(commits)
    }

    /// Blame a specific line in `path`.
    pub async fn blame(&self, path: &Path, line: usize) -> Result<Option<BlameLine>, Error> {
        let spec = format!("{}, {}", line, line);
        let out = run_git(
            &self.root,
            &[
                "blame",
                "-L",
                &spec,
                "--porcelain",
                "--",
                &path.to_string_lossy(),
            ],
        )
        .await?;
        let first = out.lines().next();
        let hash = first.map(|s| s.split_whitespace().next().unwrap_or("").to_string());
        let hash = match hash {
            Some(h) if !h.is_empty() => h,
            _ => return Ok(None),
        };
        let mut author = String::new();
        let mut timestamp = None;
        for l in out.lines().skip(1) {
            if let Some(v) = l.strip_prefix("author ") {
                author = v.to_string();
            } else if let Some(v) = l.strip_prefix("author-time ") {
                timestamp = v
                    .parse::<i64>()
                    .ok()
                    .and_then(|s| DateTime::from_timestamp(s, 0));
            }
            if !author.is_empty() && timestamp.is_some() {
                break;
            }
        }
        Ok(Some(BlameLine {
            hash,
            author,
            timestamp,
        }))
    }

    /// Get the unified diff for `path` (HEAD vs working tree).
    pub async fn diff(&self, path: &Path) -> Result<Vec<DiffHunk>, Error> {
        let out = run_git(&self.root, &["diff", "-U0", "--", &path.to_string_lossy()]).await?;
        Ok(parse_diff(&out))
    }

    // Stash operations

    /// List all stash entries.
    pub async fn stash_list(&self) -> Result<Vec<Stash>, Error> {
        let out = match run_git(
            &self.root,
            &[
                "stash",
                "list",
                "--format=%gd%x00%H%x00%gs%x00%ci%x00--YVIM_STASH--",
            ],
        )
        .await
        {
            Ok(o) => o,
            Err(Error::GitCommand(_)) => return Ok(Vec::new()),
            Err(e) => return Err(e),
        };
        Ok(parse_stash_list(&out))
    }

    /// Push local modifications onto the stash.
    ///
    /// If `message` is provided it is used as the stash message.
    /// If `keep_index` is true, staged changes are left in the index.
    pub async fn stash_push(&self, message: Option<&str>, keep_index: bool) -> Result<(), Error> {
        let mut args = vec!["stash", "push"];
        if let Some(msg) = message {
            args.push("-m");
            args.push(msg);
        }
        if keep_index {
            args.push("--keep-index");
        }
        run_git(&self.root, &args).await?;
        Ok(())
    }

    /// Pop a stash entry by index.
    pub async fn stash_pop(&self, index: usize) -> Result<(), Error> {
        let spec = format!("stash@{{{}}}", index);
        run_git(&self.root, &["stash", "pop", &spec]).await?;
        Ok(())
    }

    /// Apply a stash entry by index without removing it.
    pub async fn stash_apply(&self, index: usize) -> Result<(), Error> {
        let spec = format!("stash@{{{}}}", index);
        run_git(&self.root, &["stash", "apply", &spec]).await?;
        Ok(())
    }

    /// Drop a stash entry by index.
    pub async fn stash_drop(&self, index: usize) -> Result<(), Error> {
        let spec = format!("stash@{{{}}}", index);
        run_git(&self.root, &["stash", "drop", &spec]).await?;
        Ok(())
    }

    // Branch operations

    /// List branches.
    ///
    /// If `all` is true, include remote-tracking branches.
    pub async fn branch_list(&self, all: bool) -> Result<Vec<Branch>, Error> {
        let mut args = vec!["branch"];
        if all {
            args.push("-a");
        }
        args.push("--format=%(HEAD)%00%(refname:short)%00%(upstream:short)%00%(upstream:track,nobracket)%00--YVIM_BRANCH--");
        let out = run_git(&self.root, &args).await?;
        Ok(parse_branch_list(&out, all))
    }

    /// Create a new branch.
    ///
    /// If `start_point` is provided the branch is created from that commit,
    /// otherwise from the current HEAD.
    pub async fn branch_create(&self, name: &str, start_point: Option<&str>) -> Result<(), Error> {
        let mut args = vec!["branch", name];
        if let Some(sp) = start_point {
            args.push(sp);
        }
        run_git(&self.root, &args).await?;
        Ok(())
    }

    /// Delete a branch.
    ///
    /// Set `force` to true to delete branches that are not fully merged.
    pub async fn branch_delete(&self, name: &str, force: bool) -> Result<(), Error> {
        let flag = if force { "-D" } else { "-d" };
        run_git(&self.root, &["branch", flag, name]).await?;
        Ok(())
    }

    /// Check out a branch.
    pub async fn branch_checkout(&self, name: &str) -> Result<(), Error> {
        run_git(&self.root, &["checkout", name]).await?;
        Ok(())
    }

    /// Merge a branch into the current branch.
    ///
    /// If `fast_forward_only` is true the merge is aborted unless it can
    /// fast-forward. If `message` is provided it is used as the merge commit
    /// message.
    pub async fn branch_merge(
        &self,
        branch: &str,
        message: Option<&str>,
        fast_forward_only: bool,
    ) -> Result<(), Error> {
        let mut args = vec!["merge"];
        if fast_forward_only {
            args.push("--ff-only");
        }
        if let Some(msg) = message {
            args.push("-m");
            args.push(msg);
        }
        args.push(branch);
        run_git(&self.root, &args).await?;
        Ok(())
    }

    // Remote operations

    /// List configured remotes.
    pub async fn remote_list(&self) -> Result<Vec<Remote>, Error> {
        let out = match run_git(&self.root, &["remote", "-v"]).await {
            Ok(o) => o,
            Err(Error::GitCommand(_)) => return Ok(Vec::new()),
            Err(e) => return Err(e),
        };
        Ok(parse_remote_list(&out))
    }

    /// Add a remote.
    pub async fn remote_add(&self, name: &str, url: &str) -> Result<(), Error> {
        run_git(&self.root, &["remote", "add", name, url]).await?;
        Ok(())
    }

    /// Remove a remote.
    pub async fn remote_remove(&self, name: &str) -> Result<(), Error> {
        run_git(&self.root, &["remote", "remove", name]).await?;
        Ok(())
    }

    /// Fetch from remotes.
    ///
    /// If `name` is `None`, fetch from all remotes.
    pub async fn remote_fetch(&self, name: Option<&str>) -> Result<(), Error> {
        let mut args = vec!["fetch"];
        if let Some(n) = name {
            args.push(n);
        }
        run_git(&self.root, &args).await?;
        Ok(())
    }

    /// Pull from a remote.
    ///
    /// If both `name` and `branch` are `None`, run `git pull` with no
    /// arguments.
    pub async fn remote_pull(&self, name: Option<&str>, branch: Option<&str>) -> Result<(), Error> {
        let mut args = vec!["pull"];
        if let Some(n) = name {
            args.push(n);
            if let Some(b) = branch {
                args.push(b);
            }
        }
        run_git(&self.root, &args).await?;
        Ok(())
    }

    /// Push to a remote.
    ///
    /// If both `name` and `branch` are `None`, run `git push` with no
    /// arguments. If `force` is true, add `--force`.
    pub async fn remote_push(
        &self,
        name: Option<&str>,
        branch: Option<&str>,
        force: bool,
    ) -> Result<(), Error> {
        let mut args = vec!["push"];
        if force {
            args.push("--force");
        }
        if let Some(n) = name {
            args.push(n);
            if let Some(b) = branch {
                args.push(b);
            }
        }
        run_git(&self.root, &args).await?;
        Ok(())
    }
}

fn parse_status_line(code: &str, raw_path: &str) -> (PathBuf, Status) {
    let status = parse_status_code(code);

    // Renames/copies in porcelain output look like "R  old -> new"; extract the
    // new path so downstream consumers get a usable working-tree path.
    let path = if code.starts_with('R') || code.starts_with('C') {
        raw_path
            .rsplit_once(" -> ")
            .map(|(_, new)| new)
            .unwrap_or(raw_path)
            .to_string()
    } else {
        raw_path.to_string()
    };

    (PathBuf::from(path), status)
}

fn parse_status_code(code: &str) -> Status {
    let staged = code.chars().next().unwrap_or(' ');
    let unstaged = code.chars().nth(1).unwrap_or(' ');
    match (staged, unstaged) {
        ('?', '?') => Status::Untracked,
        ('!', '!') => Status::Ignored,
        ('D', ' ') => Status::Deleted,
        (' ', 'D') => Status::Deleted,
        ('R', _) => Status::Renamed,
        (_, 'R') => Status::Renamed,
        ('A', _) => Status::Staged,
        ('M', ' ') => Status::Staged,
        ('M', 'M') => Status::Modified, // both staged and unstaged; report as modified
        (' ', 'M') => Status::Modified,
        _ => Status::Modified,
    }
}

fn parse_ahead_behind(s: &str) -> (usize, usize) {
    let mut parts = s.split_whitespace();
    let ahead = parts.next().and_then(|p| p.parse().ok()).unwrap_or(0);
    let behind = parts.next().and_then(|p| p.parse().ok()).unwrap_or(0);
    (ahead, behind)
}

fn parse_timestamp(s: &str) -> Result<DateTime<Utc>, Error> {
    s.trim()
        .parse::<DateTime<Utc>>()
        .map_err(|e| Error::InvalidOutput(format!("bad timestamp: {}", e)))
}

fn parse_diff(out: &str) -> Vec<DiffHunk> {
    let mut hunks = Vec::new();
    let mut current: Option<DiffHunk> = None;
    for line in out.lines() {
        if line.starts_with("@@") {
            if let Some(h) = current.take() {
                hunks.push(h);
            }
            if let Some(h) = parse_hunk_header(line) {
                current = Some(h);
            }
        } else if let Some(ref mut h) = current {
            h.lines.push(line.to_string());
        }
    }
    if let Some(h) = current {
        hunks.push(h);
    }
    hunks
}

fn parse_hunk_header(line: &str) -> Option<DiffHunk> {
    let rest = line.strip_prefix("@@ -")?;
    let (old_part, rest) = rest.split_once(" +")?;
    let (new_part, _) = rest.split_once(" @@")?;
    let (old_start, old_len) = parse_range(old_part);
    let (new_start, new_len) = parse_range(new_part);
    Some(DiffHunk {
        old_start,
        old_len,
        new_start,
        new_len,
        lines: Vec::new(),
    })
}

fn parse_range(s: &str) -> (usize, usize) {
    let mut parts = s.split(',');
    let start = parts.next().and_then(|p| p.parse().ok()).unwrap_or(0);
    if start == 0 {
        // Git uses "0,0" for empty ranges in new/deleted files.
        return (0, 0);
    }
    let len = parts.next().and_then(|p| p.parse().ok()).unwrap_or(1);
    (start, len)
}

fn parse_stash_list(out: &str) -> Vec<Stash> {
    let mut stashes = Vec::new();
    for block in out.split("--YVIM_STASH--") {
        let block = block.trim();
        if block.is_empty() {
            continue;
        }
        let parts: Vec<&str> = block.split('\0').collect();
        if parts.len() < 3 {
            continue;
        }
        let name = parts[0].to_string();
        let index = name
            .trim_start_matches("stash@{")
            .trim_end_matches('}')
            .parse()
            .unwrap_or(0);
        let hash = parts[1].to_string();
        let message = parts.get(2).unwrap_or(&"").to_string();
        let timestamp = parts
            .get(3)
            .and_then(|s| s.trim().parse::<DateTime<Utc>>().ok());
        stashes.push(Stash {
            name,
            index,
            hash,
            message,
            timestamp,
        });
    }
    stashes
}

fn parse_branch_list(out: &str, all: bool) -> Vec<Branch> {
    let mut branches = Vec::new();
    for block in out.split("--YVIM_BRANCH--") {
        let block = block.trim();
        if block.is_empty() {
            continue;
        }
        let parts: Vec<&str> = block.split('\0').collect();
        if parts.len() < 4 {
            continue;
        }
        let head_marker = parts[0];
        let name = parts[1].to_string();
        let upstream = parts[2];
        let track = parts[3];
        let is_current = head_marker.trim() == "*";
        let is_remote = all && name.starts_with("remotes/");
        let display_name = if is_remote {
            name.strip_prefix("remotes/").unwrap_or(&name).to_string()
        } else {
            name.clone()
        };
        let (remote, upstream_branch) = if upstream.is_empty() {
            (None, None)
        } else {
            (
                upstream.split('/').next().map(String::from),
                Some(upstream.to_string()),
            )
        };
        let (ahead, behind) = parse_track(track);
        branches.push(Branch {
            name: display_name,
            remote,
            upstream: upstream_branch,
            ahead,
            behind,
            is_current,
            is_remote,
        });
    }
    branches
}

fn parse_track(s: &str) -> (usize, usize) {
    let mut ahead = 0;
    let mut behind = 0;
    for part in s.split(',') {
        let part = part.trim();
        if let Some(n) = part.strip_prefix("ahead ") {
            ahead = n.parse().unwrap_or(0);
        } else if let Some(n) = part.strip_prefix("behind ") {
            behind = n.parse().unwrap_or(0);
        }
    }
    (ahead, behind)
}

fn parse_remote_list(out: &str) -> Vec<Remote> {
    let mut by_name: std::collections::HashMap<String, Remote> = std::collections::HashMap::new();
    for line in out.lines() {
        let mut parts = line.split_whitespace();
        let name = match parts.next() {
            Some(n) => n.to_string(),
            None => continue,
        };
        let url = match parts.next() {
            Some(u) => u.to_string(),
            None => continue,
        };
        let kind = match parts.next() {
            Some(k) => k.trim_start_matches('(').trim_end_matches(')').to_string(),
            None => continue,
        };
        let entry = by_name.entry(name.clone()).or_insert_with(|| Remote {
            name,
            fetch_url: None,
            push_url: None,
        });
        if kind == "fetch" {
            entry.fetch_url = Some(url);
        } else if kind == "push" {
            entry.push_url = Some(url);
        }
    }
    let mut remotes: Vec<Remote> = by_name.into_values().collect();
    remotes.sort_by(|a, b| a.name.cmp(&b.name));
    remotes
}

#[cfg(test)]
mod tests {
    use super::*;
    use quickcheck::{TestResult, quickcheck};

    #[test]
    fn test_parse_status_code_untracked() {
        assert_eq!(parse_status_code("??"), Status::Untracked);
    }

    #[test]
    fn test_parse_status_code_staged_and_modified() {
        // "MM" means staged modifications and unstaged modifications.
        assert_eq!(parse_status_code("MM"), Status::Modified);
    }

    #[test]
    fn test_parse_status_code_variants() {
        assert_eq!(parse_status_code("A "), Status::Staged);
        assert_eq!(parse_status_code("M "), Status::Staged);
        assert_eq!(parse_status_code(" D"), Status::Deleted);
        assert_eq!(parse_status_code("D "), Status::Deleted);
        assert_eq!(parse_status_code("R "), Status::Renamed);
        assert_eq!(parse_status_code(" M"), Status::Modified);
        assert_eq!(parse_status_code("!!"), Status::Ignored);
    }

    #[test]
    fn test_parse_status_code_copy_treated_as_modified() {
        // Git porcelain can report copies as "C ". The public `Status` enum
        // does not have a `Copied` variant, so the current behaviour maps it to
        // `Modified` while still extracting the destination path.
        assert_eq!(parse_status_code("C "), Status::Modified);
    }

    #[test]
    fn test_parse_status_line_rename() {
        let (path, status) = parse_status_line("R ", "old_name.rs -> new_name.rs");
        assert_eq!(path, PathBuf::from("new_name.rs"));
        assert_eq!(status, Status::Renamed);
    }

    #[test]
    fn test_parse_status_line_copy() {
        let (path, status) = parse_status_line("C ", "old_name.rs -> copied_name.rs");
        assert_eq!(path, PathBuf::from("copied_name.rs"));
        assert_eq!(status, Status::Modified);
    }

    #[test]
    fn test_parse_status_line_without_rename() {
        let (path, status) = parse_status_line(" M", "foo.txt");
        assert_eq!(path, PathBuf::from("foo.txt"));
        assert_eq!(status, Status::Modified);
    }

    #[test]
    fn test_parse_range_empty() {
        assert_eq!(parse_range("0,0"), (0, 0));
    }

    #[test]
    fn test_parse_range_no_comma() {
        assert_eq!(parse_range("1"), (1, 1));
    }

    #[test]
    fn test_parse_range_invalid_defaults() {
        // When the start cannot be parsed it defaults to 0, and the special
        // case for start == 0 forces the length to 0.
        assert_eq!(parse_range(""), (0, 0));
        assert_eq!(parse_range("abc"), (0, 0));
        // Parsed start with an unparseable length falls back to a single line.
        assert_eq!(parse_range("1,xyz"), (1, 1));
    }

    #[test]
    fn test_parse_diff_hunk_header() {
        let header = "@@ -5,3 +7,4 @@ pub fn example() {";
        let hunk = parse_hunk_header(header).unwrap();
        assert_eq!(hunk.old_start, 5);
        assert_eq!(hunk.old_len, 3);
        assert_eq!(hunk.new_start, 7);
        assert_eq!(hunk.new_len, 4);
    }

    #[test]
    fn test_parse_hunk_header_no_old_count() {
        let header = "@@ -1 +2 @@ start";
        let hunk = parse_hunk_header(header).unwrap();
        assert_eq!(hunk.old_start, 1);
        assert_eq!(hunk.old_len, 1);
        assert_eq!(hunk.new_start, 2);
        assert_eq!(hunk.new_len, 1);
    }

    #[test]
    fn test_parse_diff_multiple_hunks() {
        let out = "@@ -1,2 +1,2 @@\n-old1\n+new1\n@@ -10,3 +10,1 @@\n-context\n-removed\n";
        let hunks = parse_diff(out);
        assert_eq!(hunks.len(), 2);
        assert_eq!(hunks[0].lines.len(), 2);
        assert_eq!(hunks[1].lines.len(), 2);
    }

    #[test]
    fn test_parse_diff_no_hunks() {
        assert!(parse_diff("").is_empty());
        assert!(parse_diff("some random text\nwithout headers").is_empty());
    }

    #[test]
    fn test_parse_stash_list() {
        let out = "stash@{0}\0abc123\0On main: stash one\02024-01-01T00:00:00+00:00\0--YVIM_STASH--\nstash@{1}\0def456\0On main: stash two\0\0--YVIM_STASH--";
        let list = parse_stash_list(out);
        assert_eq!(list.len(), 2);
        assert_eq!(list[0].index, 0);
        assert_eq!(list[0].hash, "abc123");
        assert_eq!(list[0].message, "On main: stash one");
        assert!(list[0].timestamp.is_some());
        assert_eq!(list[1].index, 1);
        assert_eq!(list[1].message, "On main: stash two");
        assert!(list[1].timestamp.is_none());
    }

    #[test]
    fn test_parse_stash_list_empty_and_malformed() {
        assert!(parse_stash_list("").is_empty());
        assert!(parse_stash_list("--YVIM_STASH--").is_empty());
        assert!(parse_stash_list("not enough\0fields--YVIM_STASH--").is_empty());
    }

    #[test]
    fn test_parse_branch_list() {
        let out = "*\0main\0origin/main\0ahead 2, behind 1\0--YVIM_BRANCH--\n \0feature\0\0\0--YVIM_BRANCH--";
        let branches = parse_branch_list(out, false);
        assert_eq!(branches.len(), 2);
        assert!(branches[0].is_current);
        assert_eq!(branches[0].name, "main");
        assert_eq!(branches[0].ahead, 2);
        assert_eq!(branches[0].behind, 1);
        assert!(!branches[1].is_current);
        assert_eq!(branches[1].name, "feature");
    }

    #[test]
    fn test_parse_branch_list_remote() {
        let out = " \0main\0origin/main\0\0--YVIM_BRANCH--\n \0remotes/origin/feature\0\0\0--YVIM_BRANCH--";
        let branches = parse_branch_list(out, true);
        assert_eq!(branches.len(), 2);
        let remote = branches
            .iter()
            .find(|b| b.name == "origin/feature")
            .unwrap();
        assert!(remote.is_remote);
        assert!(!remote.is_current);
    }

    #[test]
    fn test_parse_remote_list() {
        let out = "origin\thttps://example.com/repo.git (fetch)\norigin\thttps://example.com/repo.git (push)\nupstream\thttps://example.com/up.git (fetch)";
        let remotes = parse_remote_list(out);
        assert_eq!(remotes.len(), 2);
        let origin = remotes.iter().find(|r| r.name == "origin").unwrap();
        assert_eq!(
            origin.fetch_url.as_deref(),
            Some("https://example.com/repo.git")
        );
        assert_eq!(
            origin.push_url.as_deref(),
            Some("https://example.com/repo.git")
        );
        let upstream = remotes.iter().find(|r| r.name == "upstream").unwrap();
        assert_eq!(
            upstream.fetch_url.as_deref(),
            Some("https://example.com/up.git")
        );
        assert!(upstream.push_url.is_none());
    }

    #[test]
    fn test_parse_remote_list_push_only() {
        let out = "origin\thttps://example.com/repo.git (push)";
        let remotes = parse_remote_list(out);
        assert_eq!(
            remotes[0].push_url.as_deref(),
            Some("https://example.com/repo.git")
        );
        assert!(remotes[0].fetch_url.is_none());
    }

    #[test]
    fn test_parse_remote_list_partial_lines_ignored() {
        let out = "origin\norigin\thttps://example.com/repo.git";
        assert!(parse_remote_list(out).is_empty());
    }

    #[test]
    fn test_parse_ahead_behind() {
        assert_eq!(parse_ahead_behind("3\t5"), (3, 5));
        assert_eq!(parse_ahead_behind("0 0"), (0, 0));
        assert_eq!(parse_ahead_behind("garbage"), (0, 0));
    }

    #[test]
    fn test_parse_track_variants() {
        assert_eq!(parse_track("ahead 3"), (3, 0));
        assert_eq!(parse_track("behind 2"), (0, 2));
        assert_eq!(parse_track("ahead 3, behind 2"), (3, 2));
        assert_eq!(parse_track(""), (0, 0));
    }

    #[test]
    fn test_parse_timestamp_error() {
        assert!(parse_timestamp("not-a-date").is_err());
    }

    quickcheck! {
        fn prop_parse_range_roundtrip(start: u8, len: u8) -> bool {
            let s = format!("{},{}", start, len);
            let got = parse_range(&s);
            if start == 0 {
                got == (0, 0)
            } else {
                got == (start as usize, len as usize)
            }
        }
    }

    quickcheck! {
        fn prop_parse_ahead_behind(a: u8, b: u8) -> bool {
            let s = format!("{}\t{}", a, b);
            parse_ahead_behind(&s) == (a as usize, b as usize)
        }
    }

    quickcheck! {
        fn prop_parse_track(ahead: u8, behind: u8) -> bool {
            let mut parts = Vec::new();
            if ahead > 0 {
                parts.push(format!("ahead {}", ahead));
            }
            if behind > 0 {
                parts.push(format!("behind {}", behind));
            }
            let s = parts.join(", ");
            parse_track(&s) == (ahead as usize, behind as usize)
        }
    }

    quickcheck! {
        fn prop_parse_hunk_header_roundtrip(
            old_start: u16,
            old_len: u16,
            new_start: u16,
            new_len: u16
        ) -> bool {
            let header = format!(
                "@@ -{},{} +{},{} @@ context",
                old_start, old_len, new_start, new_len
            );
            let hunk = parse_hunk_header(&header).unwrap();
            let expected_old = if old_start == 0 {
                (0, 0)
            } else {
                (old_start as usize, old_len as usize)
            };
            let expected_new = if new_start == 0 {
                (0, 0)
            } else {
                (new_start as usize, new_len as usize)
            };
            (hunk.old_start, hunk.old_len) == expected_old
                && (hunk.new_start, hunk.new_len) == expected_new
        }
    }

    quickcheck! {
        fn prop_parse_status_code_never_panics(a: u8, b: u8) -> TestResult {
            const CODES: &[char] = &[' ', 'M', 'A', 'D', 'R', 'C', '?', '!'];
            let a = CODES[a as usize % CODES.len()];
            let b = CODES[b as usize % CODES.len()];
            let code = format!("{}{}", a, b);
            let _ = parse_status_code(&code);
            TestResult::passed()
        }
    }

    quickcheck! {
        fn prop_parse_remote_list_merges_and_sorts(entries: Vec<(char, char, bool)>) -> TestResult {
            let mut lines = Vec::new();
            let mut seen = std::collections::HashSet::new();
            for (name, url, is_fetch) in &entries {
                let name = name.to_ascii_lowercase().to_string();
                let url = url.to_ascii_lowercase().to_string();
                if name.is_empty() || url.is_empty() {
                    continue;
                }
                seen.insert(name.clone());
                let kind = if *is_fetch { "fetch" } else { "push" };
                lines.push(format!("{}\t{} ({})", name, url, kind));
            }
            let out = lines.join("\n");
            let remotes = parse_remote_list(&out);

            for i in 1..remotes.len() {
                if remotes[i - 1].name > remotes[i].name {
                    return TestResult::failed();
                }
            }

            for remote in &remotes {
                if !seen.contains(&remote.name) {
                    return TestResult::failed();
                }
            }

            TestResult::passed()
        }
    }

    quickcheck! {
        fn prop_parse_stash_list_roundtrip(
            stashes: Vec<(u8, String, String, Option<u32>)>
        ) -> TestResult {
            let mut out = String::new();
            let mut expected = Vec::new();
            for (idx, hash, message, ts) in stashes {
                let hash = hash.replace(['\0', '\n'], "");
                let message = message.replace(['\0', '\n'], "");
                let ts_str = ts
                    .and_then(|s| chrono::DateTime::from_timestamp(s as i64, 0))
                    .map(|d| d.to_string());
                out.push_str(&format!(
                    "stash@{{{}}}\0{}\0{}\0{}\0--YVIM_STASH--\n",
                    idx,
                    hash,
                    message,
                    ts_str.as_deref().unwrap_or("")
                ));
                expected.push((idx as usize, hash, message, ts_str));
            }

            let parsed = parse_stash_list(&out);
            if parsed.len() != expected.len() {
                return TestResult::failed();
            }
            for (got, exp) in parsed.iter().zip(&expected) {
                if got.index != exp.0 || got.hash != exp.1 || got.message != exp.2 {
                    return TestResult::failed();
                }
                let exp_ts = exp
                    .3
                    .as_ref()
                    .and_then(|s| s.parse::<chrono::DateTime<chrono::Utc>>().ok());
                if got.timestamp != exp_ts {
                    return TestResult::failed();
                }
            }
            TestResult::passed()
        }
    }
}
