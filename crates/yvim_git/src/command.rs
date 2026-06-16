use crate::Error;
use std::path::Path;

/// Run a git command asynchronously and return stdout on success.
#[tracing::instrument(level = "debug", skip(dir, args))]
pub async fn run_git(dir: &Path, args: &[&str]) -> Result<String, Error> {
    let output = tokio::process::Command::new("git")
        .current_dir(dir)
        .args(args)
        .output()
        .await?;
    if !output.status.success() {
        let stderr = String::from_utf8_lossy(&output.stderr);
        tracing::warn!(?args, %stderr, "git command failed");
        return Err(Error::GitCommand(stderr.to_string()));
    }
    Ok(String::from_utf8_lossy(&output.stdout).to_string())
}
