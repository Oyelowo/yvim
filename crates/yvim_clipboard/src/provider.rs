//! Clipboard provider trait and helpers.

use std::io;
use std::process::{Command, Stdio};

/// A clipboard provider abstraction.
///
/// Implementors handle the actual system clipboard interaction for a specific
/// platform or command set.
pub trait ClipboardProvider: Send + Sync + std::fmt::Debug {
    /// Human-readable provider name.
    fn name(&self) -> &'static str;

    /// Whether this provider's underlying commands are available on the system.
    fn available(&self) -> bool;

    /// Read text from the clipboard.
    fn get_text(&self) -> Option<String>;

    /// Write text to the clipboard.
    fn set_text(&self, text: &str) -> io::Result<()>;
}

/// Run a "paste" command and return its stdout as UTF-8 text.
pub(crate) fn run_paste_command(mut cmd: Command) -> Option<String> {
    let output = cmd
        .stdout(Stdio::piped())
        .stderr(Stdio::null())
        .output()
        .ok()?;

    if output.status.success() {
        String::from_utf8(output.stdout).ok()
    } else {
        None
    }
}

/// Run a "copy" command, feeding `text` into its stdin.
pub(crate) fn run_copy_command(mut cmd: Command, text: &str) -> io::Result<()> {
    let mut child = cmd
        .stdin(Stdio::piped())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .spawn()?;

    if let Some(stdin) = child.stdin.as_mut() {
        use std::io::Write;
        stdin.write_all(text.as_bytes())?;
    }

    let status = child.wait()?;
    if status.success() {
        Ok(())
    } else {
        Err(io::Error::other(format!(
            "{} exited with non-zero status",
            cmd.get_program().to_string_lossy()
        )))
    }
}

/// Check whether a command can be spawned.
pub(crate) fn command_exists(name: &str, args: &[&str]) -> bool {
    Command::new(name)
        .args(args)
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .status()
        .is_ok()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn run_paste_command_missing_command_returns_none() {
        let cmd = Command::new("nonexistent_command_abc123");
        assert_eq!(run_paste_command(cmd), None);
    }

    #[test]
    #[cfg(unix)]
    fn run_paste_command_nonzero_exit_returns_none() {
        let cmd = Command::new("false");
        assert_eq!(run_paste_command(cmd), None);
    }

    #[test]
    #[cfg(unix)]
    fn run_paste_command_invalid_utf8_returns_none() {
        let mut cmd = Command::new("bash");
        cmd.args(["-c", "printf '\\xff'"]);
        assert_eq!(run_paste_command(cmd), None);
    }

    #[test]
    #[cfg(unix)]
    fn run_paste_command_valid_output_returns_some() {
        let mut cmd = Command::new("echo");
        cmd.arg("hello world");
        assert_eq!(run_paste_command(cmd), Some("hello world\n".to_string()));
    }

    #[test]
    fn run_copy_command_missing_command_returns_error() {
        let cmd = Command::new("nonexistent_command_abc123");
        assert!(run_copy_command(cmd, "hello").is_err());
    }

    #[test]
    #[cfg(unix)]
    fn run_copy_command_nonzero_exit_returns_error() {
        let cmd = Command::new("false");
        assert!(run_copy_command(cmd, "hello").is_err());
    }

    #[test]
    #[cfg(unix)]
    fn run_copy_command_accepts_empty_text() {
        let mut cmd = Command::new("cat");
        cmd.arg("/dev/null");
        assert!(run_copy_command(cmd, "").is_ok());
    }

    #[test]
    #[cfg(unix)]
    fn run_copy_command_accepts_multiline_text() {
        let mut cmd = Command::new("cat");
        cmd.arg("/dev/null");
        assert!(run_copy_command(cmd, "line1\nline2\nline3").is_ok());
    }

    #[test]
    fn command_exists_missing_command_returns_false() {
        assert!(!command_exists("nonexistent_command_abc123", &[]));
    }

    #[test]
    #[cfg(unix)]
    fn command_exists_true_returns_true() {
        assert!(command_exists("true", &[]));
    }

    #[test]
    #[cfg(unix)]
    fn command_exists_false_command_returns_true() {
        // Existence check only; exit code is ignored.
        assert!(command_exists("false", &[]));
    }
}
