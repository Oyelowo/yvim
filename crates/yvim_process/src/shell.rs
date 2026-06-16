//! Shell command execution helpers.

use std::process::Stdio;
use std::time::Duration;

use tokio::io::{AsyncBufReadExt, BufReader};
use tokio::process::Command;

use crate::error::ProcessError;

/// The combined result of running a shell command.
#[derive(Debug, Clone)]
pub struct ShellOutput {
    /// Lines captured from stdout.
    pub stdout: Vec<String>,
    /// Lines captured from stderr.
    pub stderr: Vec<String>,
    /// The process exit status.
    pub status: std::process::ExitStatus,
}

/// Run a shell command via `sh -c` and capture stdout, stderr, and the
/// exit status.
///
/// # Errors
///
/// Returns an error if the shell cannot be spawned or if IO fails.
pub async fn run(command: &str) -> Result<ShellOutput, ProcessError> {
    let mut child = Command::new("sh")
        .arg("-c")
        .arg(command)
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()?;

    let stdout = child
        .stdout
        .take()
        .ok_or_else(|| ProcessError::Shell("no stdout".into()))?;
    let stderr = child
        .stderr
        .take()
        .ok_or_else(|| ProcessError::Shell("no stderr".into()))?;

    let stdout_task = tokio::spawn(async move {
        let mut lines = Vec::new();
        let mut reader = BufReader::new(stdout);
        let mut buf = String::new();
        while let Ok(n) = reader.read_line(&mut buf).await {
            if n == 0 {
                break;
            }
            lines.push(buf.trim_end().to_string());
            buf.clear();
        }
        lines
    });

    let stderr_task = tokio::spawn(async move {
        let mut lines = Vec::new();
        let mut reader = BufReader::new(stderr);
        let mut buf = String::new();
        while let Ok(n) = reader.read_line(&mut buf).await {
            if n == 0 {
                break;
            }
            lines.push(buf.trim_end().to_string());
            buf.clear();
        }
        lines
    });

    let status = child.wait().await?;
    let stdout_lines = stdout_task
        .await
        .map_err(|e| ProcessError::Shell(e.to_string()))?;
    let stderr_lines = stderr_task
        .await
        .map_err(|e| ProcessError::Shell(e.to_string()))?;

    Ok(ShellOutput {
        stdout: stdout_lines,
        stderr: stderr_lines,
        status,
    })
}

/// Run a shell command with a timeout.
///
/// If the timeout expires the child process is killed.
pub async fn run_with_timeout(
    command: &str,
    timeout: Duration,
) -> Result<ShellOutput, ProcessError> {
    match tokio::time::timeout(timeout, run(command)).await {
        Ok(result) => result,
        Err(_) => Err(ProcessError::Timeout),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn test_shell_echo() {
        let out = run("echo hello").await.unwrap();
        assert_eq!(out.stdout, vec!["hello"]);
        assert!(out.status.success());
    }

    #[tokio::test]
    async fn test_shell_stderr() {
        let out = run("echo error >&2").await.unwrap();
        assert_eq!(out.stderr, vec!["error"]);
        assert!(out.status.success());
    }

    #[tokio::test]
    async fn test_shell_failure() {
        let out = run("exit 1").await.unwrap();
        assert!(!out.status.success());
        assert_eq!(out.status.code(), Some(1));
    }

    #[tokio::test]
    async fn test_shell_timeout() {
        let err = run_with_timeout("sleep 10", Duration::from_millis(100))
            .await
            .unwrap_err();
        assert!(matches!(err, ProcessError::Timeout));
    }

    #[tokio::test]
    async fn test_shell_multiple_lines() {
        let out = run("printf 'line1\nline2\n'").await.unwrap();
        assert_eq!(out.stdout, vec!["line1", "line2"]);
    }

    #[tokio::test]
    async fn test_shell_empty_command() {
        let out = run("").await.unwrap();
        assert!(out.stdout.is_empty());
        assert!(out.stderr.is_empty());
        assert!(out.status.success());
    }

    #[tokio::test]
    async fn test_shell_both_streams() {
        let out = run("echo out && echo err >&2").await.unwrap();
        assert_eq!(out.stdout, vec!["out"]);
        assert_eq!(out.stderr, vec!["err"]);
        assert!(out.status.success());
    }

    #[tokio::test]
    async fn test_shell_timeout_success() {
        let out = run_with_timeout("echo fast", Duration::from_secs(5))
            .await
            .unwrap();
        assert_eq!(out.stdout, vec!["fast"]);
        assert!(out.status.success());
    }

    #[tokio::test]
    async fn test_shell_large_output() {
        let out = run("seq 1 100").await.unwrap();
        assert_eq!(out.stdout.len(), 100);
        assert_eq!(out.stdout.first().unwrap(), "1");
        assert_eq!(out.stdout.last().unwrap(), "100");
    }

    #[tokio::test]
    async fn test_shell_output_clone() {
        let out = run("echo clone").await.unwrap();
        let cloned = out.clone();
        assert_eq!(cloned.stdout, out.stdout);
        assert_eq!(cloned.stderr, out.stderr);
        assert_eq!(cloned.status, out.status);
    }

    #[tokio::test]
    async fn test_shell_failure_with_stderr() {
        let out = run("echo msg >&2; exit 7").await.unwrap();
        assert!(!out.status.success());
        assert_eq!(out.status.code(), Some(7));
        assert_eq!(out.stderr, vec!["msg"]);
    }
}
