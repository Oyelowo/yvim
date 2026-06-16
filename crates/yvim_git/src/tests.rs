use super::*;
use std::fs;
use tempfile::TempDir;

async fn init_repo() -> (TempDir, Repo) {
    let dir = TempDir::new().unwrap();
    let path = dir.path();
    tokio::process::Command::new("git")
        .current_dir(path)
        .args(["init", "-b", "main"])
        .output()
        .await
        .unwrap();
    tokio::process::Command::new("git")
        .current_dir(path)
        .args(["config", "init.defaultBranch", "main"])
        .output()
        .await
        .unwrap();
    tokio::process::Command::new("git")
        .current_dir(path)
        .args(["config", "user.email", "test@example.com"])
        .output()
        .await
        .unwrap();
    tokio::process::Command::new("git")
        .current_dir(path)
        .args(["config", "user.name", "Test User"])
        .output()
        .await
        .unwrap();
    let repo = Repo::discover(path).await.unwrap();
    (dir, repo)
}

async fn commit_file(repo: &Repo, name: &str, content: &str, message: &str) {
    let path = repo.root.join(name);
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent).unwrap();
    }
    fs::write(&path, content).unwrap();
    run_git(&repo.root, &["add", name]).await;
    run_git(&repo.root, &["commit", "-m", message]).await;
}

async fn run_git(dir: &std::path::Path, args: &[&str]) -> String {
    let output = tokio::process::Command::new("git")
        .current_dir(dir)
        .args(args)
        .output()
        .await
        .unwrap();
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    String::from_utf8_lossy(&output.stdout).to_string()
}

#[tokio::test]
async fn test_discover_finds_git_dir() {
    let (_dir, repo) = init_repo().await;
    assert!(repo.git_dir.exists());
}

#[tokio::test]
async fn test_status_empty_repo() {
    let (_dir, repo) = init_repo().await;
    let status = repo.status().await.unwrap();
    assert!(status.is_empty());
}

#[tokio::test]
async fn test_status_untracked() {
    let (dir, repo) = init_repo().await;
    fs::write(dir.path().join("foo.txt"), "hello").unwrap();
    let status = repo.status().await.unwrap();
    assert_eq!(status.len(), 1);
    assert_eq!(status[0].status, Status::Untracked);
}

#[tokio::test]
async fn test_current_branch_main() {
    let (_dir, repo) = init_repo().await;
    let branch = repo.current_branch().await.unwrap();
    assert!(branch.is_none());
}

#[tokio::test]
async fn test_log_empty() {
    let (_dir, repo) = init_repo().await;
    let commits = repo.log(5).await.unwrap();
    assert!(commits.is_empty());
}

#[tokio::test]
async fn test_diff_no_changes() {
    let (dir, repo) = init_repo().await;
    let path = dir.path().join("tracked.txt");
    fs::write(&path, "line1\n").unwrap();
    tokio::process::Command::new("git")
        .current_dir(dir.path())
        .args(["add", "."])
        .output()
        .await
        .unwrap();
    let diff = repo.diff(&path).await.unwrap();
    assert!(diff.is_empty());
}

// Stash tests

#[tokio::test]
async fn test_stash_list_empty() {
    let (_dir, repo) = init_repo().await;
    let list = repo.stash_list().await.unwrap();
    assert!(list.is_empty());
}

#[tokio::test]
async fn test_stash_push_and_list() {
    let (_dir, repo) = init_repo().await;
    commit_file(&repo, "a.txt", "original", "initial").await;
    fs::write(repo.root.join("a.txt"), "modified").unwrap();
    repo.stash_push(Some("my stash"), false).await.unwrap();
    let list = repo.stash_list().await.unwrap();
    assert_eq!(list.len(), 1);
    assert_eq!(list[0].index, 0);
    assert_eq!(list[0].message, "On main: my stash");
}

#[tokio::test]
async fn test_stash_push_keep_index() {
    let (_dir, repo) = init_repo().await;
    commit_file(&repo, "a.txt", "original", "initial").await;
    fs::write(repo.root.join("a.txt"), "modified").unwrap();
    run_git(&repo.root, &["add", "a.txt"]).await;
    repo.stash_push(Some("keep index"), true).await.unwrap();
    let status = repo.status().await.unwrap();
    assert_eq!(status.len(), 1);
    assert_eq!(status[0].status, Status::Staged);
}

#[tokio::test]
async fn test_stash_pop_and_drop() {
    let (_dir, repo) = init_repo().await;
    commit_file(&repo, "a.txt", "original", "initial").await;
    fs::write(repo.root.join("a.txt"), "modified").unwrap();
    repo.stash_push(Some("pop me"), false).await.unwrap();
    repo.stash_pop(0).await.unwrap();
    let content = fs::read_to_string(repo.root.join("a.txt")).unwrap();
    assert_eq!(content, "modified");
    assert!(repo.stash_list().await.unwrap().is_empty());
}

#[tokio::test]
async fn test_stash_apply_does_not_remove() {
    let (_dir, repo) = init_repo().await;
    commit_file(&repo, "a.txt", "original", "initial").await;
    fs::write(repo.root.join("a.txt"), "modified").unwrap();
    repo.stash_push(Some("apply me"), false).await.unwrap();
    repo.stash_apply(0).await.unwrap();
    let content = fs::read_to_string(repo.root.join("a.txt")).unwrap();
    assert_eq!(content, "modified");
    assert_eq!(repo.stash_list().await.unwrap().len(), 1);
}

#[tokio::test]
async fn test_stash_drop() {
    let (_dir, repo) = init_repo().await;
    commit_file(&repo, "a.txt", "original", "initial").await;
    fs::write(repo.root.join("a.txt"), "modified").unwrap();
    repo.stash_push(Some("drop me"), false).await.unwrap();
    assert_eq!(repo.stash_list().await.unwrap().len(), 1);
    repo.stash_drop(0).await.unwrap();
    assert!(repo.stash_list().await.unwrap().is_empty());
}

// Branch tests

#[tokio::test]
async fn test_branch_list_current() {
    let (_dir, repo) = init_repo().await;
    commit_file(&repo, "a.txt", "x", "init").await;
    let branches = repo.branch_list(false).await.unwrap();
    assert_eq!(branches.len(), 1);
    assert_eq!(branches[0].name, "main");
    assert!(branches[0].is_current);
    assert!(!branches[0].is_remote);
}

#[tokio::test]
async fn test_branch_create_and_delete() {
    let (_dir, repo) = init_repo().await;
    commit_file(&repo, "a.txt", "x", "init").await;
    repo.branch_create("feature", None).await.unwrap();
    let branches = repo.branch_list(false).await.unwrap();
    assert_eq!(branches.len(), 2);
    repo.branch_delete("feature", false).await.unwrap();
    assert_eq!(repo.branch_list(false).await.unwrap().len(), 1);
}

#[tokio::test]
async fn test_branch_checkout() {
    let (_dir, repo) = init_repo().await;
    commit_file(&repo, "a.txt", "x", "init").await;
    repo.branch_create("feature", None).await.unwrap();
    repo.branch_checkout("feature").await.unwrap();
    let branch = repo.current_branch().await.unwrap().unwrap();
    assert_eq!(branch.name, "feature");
    assert!(branch.is_current);
}

#[tokio::test]
async fn test_branch_merge_fast_forward() {
    let (_dir, repo) = init_repo().await;
    commit_file(&repo, "a.txt", "x", "init").await;
    repo.branch_create("feature", None).await.unwrap();
    repo.branch_checkout("feature").await.unwrap();
    commit_file(&repo, "b.txt", "y", "feature commit").await;
    repo.branch_checkout("main").await.unwrap();
    repo.branch_merge("feature", None, true).await.unwrap();
    let log = repo.log(10).await.unwrap();
    assert!(log.iter().any(|c| c.message == "feature commit"));
}

#[tokio::test]
async fn test_branch_merge_with_message() {
    let (_dir, repo) = init_repo().await;
    commit_file(&repo, "a.txt", "x", "init").await;
    repo.branch_create("feature", None).await.unwrap();
    repo.branch_checkout("feature").await.unwrap();
    commit_file(&repo, "b.txt", "y", "feature commit").await;
    repo.branch_checkout("main").await.unwrap();
    commit_file(&repo, "c.txt", "z", "main commit").await;
    repo.branch_merge("feature", Some("merge feature"), false)
        .await
        .unwrap();
    let log = repo.log(10).await.unwrap();
    assert!(log.iter().any(|c| c.message == "merge feature"));
}

#[tokio::test]
async fn test_branch_delete_force() {
    let (_dir, repo) = init_repo().await;
    commit_file(&repo, "a.txt", "x", "init").await;
    repo.branch_create("feature", None).await.unwrap();
    repo.branch_checkout("feature").await.unwrap();
    commit_file(&repo, "b.txt", "y", "feature commit").await;
    repo.branch_checkout("main").await.unwrap();
    repo.branch_delete("feature", true).await.unwrap();
    assert!(
        !repo
            .branch_list(false)
            .await
            .unwrap()
            .iter()
            .any(|b| b.name == "feature")
    );
}

// Remote tests

async fn setup_remote_repo() -> (TempDir, std::path::PathBuf) {
    let dir = TempDir::new().unwrap();
    let path = dir.path().to_path_buf();
    run_git(&path, &["init", "--bare"]).await;
    (dir, path)
}

#[tokio::test]
async fn test_remote_list_empty() {
    let (_dir, repo) = init_repo().await;
    let remotes = repo.remote_list().await.unwrap();
    assert!(remotes.is_empty());
}

#[tokio::test]
async fn test_remote_add_and_remove() {
    let (_dir, repo) = init_repo().await;
    repo.remote_add("origin", "https://example.com/repo.git")
        .await
        .unwrap();
    let remotes = repo.remote_list().await.unwrap();
    assert_eq!(remotes.len(), 1);
    assert_eq!(remotes[0].name, "origin");
    assert_eq!(
        remotes[0].fetch_url.as_deref(),
        Some("https://example.com/repo.git")
    );
    repo.remote_remove("origin").await.unwrap();
    assert!(repo.remote_list().await.unwrap().is_empty());
}

#[tokio::test]
async fn test_remote_fetch() {
    let (_remote_dir, remote_path) = setup_remote_repo().await;
    let (local_dir, _local_repo) = init_repo().await;
    let local_path = local_dir.path();
    commit_file_by_path(local_path, "a.txt", "x", "init").await;
    run_git(local_path, &["push", remote_path.to_str().unwrap(), "main"]).await;

    let clone_dir = TempDir::new().unwrap();
    let clone_path = clone_dir.path();
    run_git(clone_path, &["clone", remote_path.to_str().unwrap(), "."]).await;
    let repo = Repo::discover(clone_path).await.unwrap();
    repo.remote_fetch(None).await.unwrap();
}

#[tokio::test]
async fn test_remote_push_and_pull() {
    let (_remote_dir, remote_path) = setup_remote_repo().await;

    // Create a local repo with an initial commit and push to the bare remote.
    let (_local_dir, local_repo) = init_repo().await;
    commit_file(&local_repo, "a.txt", "x", "init").await;
    local_repo
        .remote_add("origin", remote_path.to_str().unwrap())
        .await
        .unwrap();
    local_repo
        .remote_push(Some("origin"), Some("main"), false)
        .await
        .unwrap();

    // Clone a second repo from the bare remote, explicitly tracking main.
    let clone_dir = TempDir::new().unwrap();
    let clone_path = clone_dir.path();
    run_git(
        clone_path,
        &["clone", "-b", "main", remote_path.to_str().unwrap(), "."],
    )
    .await;
    let clone_repo = Repo::discover(clone_path).await.unwrap();

    commit_file(&local_repo, "b.txt", "y", "second").await;
    local_repo
        .remote_push(Some("origin"), Some("main"), false)
        .await
        .unwrap();

    clone_repo.remote_pull(None, None).await.unwrap();
    let log = clone_repo.log(10).await.unwrap();
    assert!(log.iter().any(|c| c.message == "second"));
}

async fn commit_file_by_path(path: &std::path::Path, name: &str, content: &str, message: &str) {
    fs::write(path.join(name), content).unwrap();
    run_git(path, &["add", name]).await;
    run_git(path, &["commit", "-m", message]).await;
}

// Additional edge-case and error-path tests.

#[tokio::test]
async fn test_discover_not_a_repo() {
    let _dir = TempDir::new().unwrap();
    let err = Repo::discover(_dir.path()).await.unwrap_err();
    assert!(matches!(err, Error::NotARepo));
}

#[tokio::test]
async fn test_discover_from_file_and_subdir() {
    let (_dir, repo) = init_repo().await;
    commit_file(&repo, "sub/file.txt", "hello", "init").await;

    let file_path = repo.root.join("sub/file.txt");
    let discovered = Repo::discover(&file_path).await.unwrap();
    assert_eq!(discovered.root, repo.root);

    let sub_path = repo.root.join("sub");
    let discovered = Repo::discover(&sub_path).await.unwrap();
    assert_eq!(discovered.root, repo.root);

    let nonexistent = repo.root.join("deleted.txt");
    let discovered = Repo::discover(&nonexistent).await.unwrap();
    assert_eq!(discovered.root, repo.root);
}

#[tokio::test]
async fn test_config_get_and_set() {
    let (_dir, repo) = init_repo().await;
    assert_eq!(repo.config("missing.key").await.unwrap(), None);

    run_git(&repo.root, &["config", "yvim.test", "value"]).await;
    assert_eq!(
        repo.config("yvim.test").await.unwrap().as_deref(),
        Some("value")
    );
}

#[tokio::test]
async fn test_status_scenarios() {
    let (_dir, repo) = init_repo().await;
    commit_file(&repo, "tracked.txt", "original", "init").await;

    fs::write(repo.root.join("untracked.txt"), "new").unwrap();
    fs::write(repo.root.join("tracked.txt"), "modified").unwrap();
    fs::remove_file(repo.root.join("tracked.txt")).unwrap();
    fs::write(repo.root.join("staged.txt"), "staged").unwrap();
    run_git(&repo.root, &["add", "staged.txt"]).await;

    fs::write(repo.root.join(".gitignore"), "ignored.txt\n").unwrap();
    fs::write(repo.root.join("ignored.txt"), "ignored").unwrap();

    let status = repo.status().await.unwrap();
    let by_path: std::collections::HashMap<_, _> =
        status.iter().map(|s| (s.path.clone(), s.status)).collect();

    assert_eq!(
        by_path.get(&std::path::PathBuf::from("untracked.txt")),
        Some(&Status::Untracked)
    );
    assert_eq!(
        by_path.get(&std::path::PathBuf::from("staged.txt")),
        Some(&Status::Staged)
    );
    assert_eq!(
        by_path.get(&std::path::PathBuf::from("tracked.txt")),
        Some(&Status::Deleted)
    );
    // `Repo::status()` uses `--porcelain -uall` and does not request ignored
    // files, so ignored entries are omitted from the result.
    assert!(!by_path.contains_key(&std::path::PathBuf::from("ignored.txt")));
}

#[tokio::test]
async fn test_status_ignored_not_reported() {
    let (_dir, repo) = init_repo().await;
    fs::write(repo.root.join(".gitignore"), "ignored.txt\n").unwrap();
    fs::write(repo.root.join("ignored.txt"), "ignored").unwrap();

    let status = repo.status().await.unwrap();
    assert!(
        status
            .iter()
            .all(|s| s.path != std::path::PathBuf::from("ignored.txt"))
    );
}

#[tokio::test]
async fn test_status_renamed() {
    let (_dir, repo) = init_repo().await;
    commit_file(&repo, "old.txt", "content", "init").await;
    run_git(&repo.root, &["mv", "old.txt", "new.txt"]).await;

    let status = repo.status().await.unwrap();
    assert_eq!(status.len(), 1);
    assert_eq!(status[0].path, std::path::PathBuf::from("new.txt"));
    assert_eq!(status[0].status, Status::Renamed);
}

#[tokio::test]
async fn test_log_order_and_fields() {
    let (_dir, repo) = init_repo().await;
    commit_file(&repo, "a.txt", "a", "first").await;
    commit_file(&repo, "b.txt", "b", "second").await;

    let log = repo.log(10).await.unwrap();
    assert_eq!(log.len(), 2);
    assert_eq!(log[0].message, "second");
    assert_eq!(log[1].message, "first");
    assert!(!log[0].hash.is_empty());
    assert_eq!(log[0].author, "Test User");
    assert!(log[0].timestamp <= chrono::Utc::now());
}

#[tokio::test]
async fn test_blame_line() {
    let (_dir, repo) = init_repo().await;
    commit_file(&repo, "file.txt", "line1\nline2\nline3\n", "init").await;

    let blame = repo
        .blame(std::path::Path::new("file.txt"), 2)
        .await
        .unwrap();
    assert!(blame.is_some());
    let blame = blame.unwrap();
    assert!(!blame.hash.is_empty());
    assert_eq!(blame.author, "Test User");
    assert!(blame.timestamp.is_some());
}

#[tokio::test]
async fn test_diff_modifications() {
    let (_dir, repo) = init_repo().await;
    commit_file(&repo, "file.txt", "line1\nline2\n", "init").await;
    fs::write(repo.root.join("file.txt"), "line1\nmodified\nline3\n").unwrap();

    let diff = repo.diff(std::path::Path::new("file.txt")).await.unwrap();
    assert!(!diff.is_empty());
    let hunk = &diff[0];
    assert!(hunk.old_start > 0);
    assert!(hunk.new_start > 0);
    assert!(!hunk.lines.is_empty());
}

#[tokio::test]
async fn test_current_branch_detached_head() {
    let (_dir, repo) = init_repo().await;
    commit_file(&repo, "a.txt", "x", "init").await;
    let hash = run_git(&repo.root, &["rev-parse", "HEAD"])
        .await
        .trim()
        .to_string();
    run_git(&repo.root, &["checkout", &hash]).await;

    let branch = repo.current_branch().await.unwrap();
    assert!(branch.is_none());
}

#[tokio::test]
async fn test_branch_checkout_nonexistent() {
    let (_dir, repo) = init_repo().await;
    commit_file(&repo, "a.txt", "x", "init").await;
    let err = repo.branch_checkout("does-not-exist").await.unwrap_err();
    assert!(matches!(err, Error::GitCommand(_)));
}

#[tokio::test]
async fn test_branch_delete_current() {
    let (_dir, repo) = init_repo().await;
    commit_file(&repo, "a.txt", "x", "init").await;
    let err = repo.branch_delete("main", false).await.unwrap_err();
    assert!(matches!(err, Error::GitCommand(_)));
}

#[tokio::test]
async fn test_branch_create_from_start_point() {
    let (_dir, repo) = init_repo().await;
    commit_file(&repo, "a.txt", "x", "first").await;
    let first = run_git(&repo.root, &["rev-parse", "HEAD"])
        .await
        .trim()
        .to_string();
    commit_file(&repo, "b.txt", "y", "second").await;

    repo.branch_create("from-first", Some(&first))
        .await
        .unwrap();
    run_git(&repo.root, &["checkout", "from-first"]).await;
    let log = repo.log(10).await.unwrap();
    assert!(!log.iter().any(|c| c.message == "second"));
    assert!(log.iter().any(|c| c.message == "first"));
}

#[tokio::test]
async fn test_branch_merge_ff_only_failure() {
    let (_dir, repo) = init_repo().await;
    commit_file(&repo, "a.txt", "x", "init").await;

    repo.branch_create("feature", None).await.unwrap();
    repo.branch_checkout("feature").await.unwrap();
    commit_file(&repo, "feature.txt", "y", "feature commit").await;

    repo.branch_checkout("main").await.unwrap();
    commit_file(&repo, "main.txt", "z", "main commit").await;

    let err = repo.branch_merge("feature", None, true).await.unwrap_err();
    assert!(matches!(err, Error::GitCommand(_)));
}

#[tokio::test]
async fn test_stash_pop_invalid_index() {
    let (_dir, repo) = init_repo().await;
    commit_file(&repo, "a.txt", "x", "init").await;
    let err = repo.stash_pop(99).await.unwrap_err();
    assert!(matches!(err, Error::GitCommand(_)));
}

#[tokio::test]
async fn test_stash_push_without_message() {
    let (_dir, repo) = init_repo().await;
    commit_file(&repo, "a.txt", "original", "init").await;
    fs::write(repo.root.join("a.txt"), "modified").unwrap();
    repo.stash_push(None, false).await.unwrap();
    let list = repo.stash_list().await.unwrap();
    assert_eq!(list.len(), 1);
    // Git's default message is "WIP on <branch>: ..." when no message is given.
    assert!(list[0].message.contains("main"));
    assert!(!list[0].message.is_empty());
}

#[tokio::test]
async fn test_stash_apply_invalid_index() {
    let (_dir, repo) = init_repo().await;
    commit_file(&repo, "a.txt", "x", "init").await;
    let err = repo.stash_apply(99).await.unwrap_err();
    assert!(matches!(err, Error::GitCommand(_)));
}

#[tokio::test]
async fn test_stash_drop_invalid_index() {
    let (_dir, repo) = init_repo().await;
    commit_file(&repo, "a.txt", "x", "init").await;
    let err = repo.stash_drop(99).await.unwrap_err();
    assert!(matches!(err, Error::GitCommand(_)));
}

#[tokio::test]
async fn test_remote_fetch_nonexistent() {
    let (_dir, repo) = init_repo().await;
    commit_file(&repo, "a.txt", "x", "init").await;
    let err = repo.remote_fetch(Some("no-such-remote")).await.unwrap_err();
    assert!(matches!(err, Error::GitCommand(_)));
}

#[tokio::test]
async fn test_remote_push_nonexistent() {
    let (_dir, repo) = init_repo().await;
    commit_file(&repo, "a.txt", "x", "init").await;
    let err = repo
        .remote_push(Some("no-such-remote"), Some("main"), false)
        .await
        .unwrap_err();
    assert!(matches!(err, Error::GitCommand(_)));
}

#[tokio::test]
async fn test_remote_remove_nonexistent() {
    let (_dir, repo) = init_repo().await;
    let err = repo.remote_remove("no-such-remote").await.unwrap_err();
    assert!(matches!(err, Error::GitCommand(_)));
}
