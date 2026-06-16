//! Individual process wrapper with stdout, stderr, and stdin channels.

use tokio::process::Child;
use tokio::sync::mpsc;

use yvim_core::ProcessId;

pub(crate) mod lifecycle;
pub(crate) mod spawn;
pub(crate) mod stdio;
pub(crate) mod tests;

/// A wrapper around a running child process.
///
/// When created via [`ProcessManager`](crate::manager::ProcessManager), stdout
/// and stderr are continuously read into unbounded channels to prevent
/// pipe-buffer deadlocks.  An optional stdin channel is available when the
/// process is spawned with stdin piped.
pub struct Process {
    pub(crate) id: ProcessId,
    pub(crate) cmd: String,
    pub(crate) args: Vec<String>,
    pub(crate) child: Option<Child>,
    pub(crate) stdout_rx: Option<mpsc::UnboundedReceiver<String>>,
    pub(crate) stderr_rx: Option<mpsc::UnboundedReceiver<String>>,
    pub(crate) stdin_tx: Option<mpsc::UnboundedSender<Vec<u8>>>,
    pub(crate) capture_stdin: bool,
    pub(crate) stdin_task: Option<tokio::task::JoinHandle<()>>,
    pub(crate) last_status: Option<std::process::ExitStatus>,
}

impl Process {
    /// Process identifier.
    #[must_use]
    pub fn id(&self) -> ProcessId {
        self.id
    }

    /// The command that was executed.
    #[must_use]
    pub fn cmd(&self) -> &str {
        &self.cmd
    }

    /// The arguments passed to the command.
    #[must_use]
    pub fn args(&self) -> &[String] {
        &self.args
    }
}
