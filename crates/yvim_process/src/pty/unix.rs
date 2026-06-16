//! Unix PTY implementation using `posix_openpt` + `fork` + `execvp`.
//!
//! # Safety notes
//!
//! This module uses `unsafe` for libc calls. The invariants are:
//!
//! - The master fd is owned by [`UnixPty`] and is only closed in [`Drop`].
//! - After `fork`, the child process only calls async-signal-safe functions
//!   until it calls `execvp`; if `execvp` fails it calls `_exit` immediately.
//! - Output is read by a dedicated thread that waits on `poll` so that it can
//!   be shut down cleanly without blocking [`Drop`].

use std::ffi::{CStr, CString};
use std::os::unix::io::RawFd;
use std::os::unix::process::ExitStatusExt;
use std::process::ExitStatus;
use std::sync::mpsc;
use std::thread;
use std::time::Duration;

use crate::ProcessError;
use crate::pty::PtyHandle;

/// Time to wait for the reader thread to acknowledge a shutdown request.
const SHUTDOWN_TIMEOUT: Duration = Duration::from_millis(500);

/// Unix-specific pseudo-terminal handle.
pub struct UnixPty {
    master: RawFd,
    slave: RawFd,
    child_pid: libc::pid_t,
    reader_rx: mpsc::Receiver<Vec<u8>>,
    shutdown_write: RawFd,
    ack_rx: mpsc::Receiver<()>,
}

impl UnixPty {
    /// Spawn `cmd` inside a new PTY with the given terminal size.
    ///
    /// `cwd`, if provided, is changed to in the child process before `execvp`.
    ///
    /// # Errors
    ///
    /// Returns [`ProcessError::Pty`] if any PTY or spawn step fails.
    pub fn spawn(
        cmd: impl Into<String>,
        args: Vec<String>,
        cwd: Option<std::path::PathBuf>,
        cols: u16,
        rows: u16,
    ) -> Result<Self, ProcessError> {
        let master = unsafe { open_master_pty()? };
        let slave_name = unsafe { slave_path(master)? };

        // Build argv and cwd before forking so that the child does not allocate
        // after fork while other threads may hold locks.
        let cmd_c = CString::new(cmd.into()).map_err(|e| ProcessError::Pty(e.to_string()))?;
        let arg_cstrings: Vec<CString> = args
            .into_iter()
            .map(|a| CString::new(a).map_err(|e| ProcessError::Pty(e.to_string())))
            .collect::<Result<Vec<_>, _>>()?;
        let mut argv: Vec<*const libc::c_char> = std::iter::once(cmd_c.as_ptr())
            .chain(arg_cstrings.iter().map(|c| c.as_ptr()))
            .collect();
        argv.push(std::ptr::null());

        let cwd_c = cwd
            .map(|p| CString::new(p.as_os_str().as_encoded_bytes().to_vec()))
            .transpose()
            .map_err(|e| ProcessError::Pty(e.to_string()))?;

        let pid = unsafe { libc::fork() };
        if pid < 0 {
            unsafe { libc::close(master) };
            return Err(ProcessError::Io(std::io::Error::last_os_error()));
        }

        if pid == 0 {
            // Child process: only async-signal-safe calls until execvp.
            unsafe {
                if libc::setsid() < 0 {
                    libc::_exit(1);
                }

                let slave = libc::open(slave_name.as_ptr(), libc::O_RDWR);
                if slave < 0 {
                    libc::_exit(1);
                }

                for fd in [libc::STDIN_FILENO, libc::STDOUT_FILENO, libc::STDERR_FILENO] {
                    if libc::dup2(slave, fd) < 0 {
                        libc::_exit(1);
                    }
                }
                if slave > libc::STDERR_FILENO {
                    libc::close(slave);
                }
                libc::close(master);

                if let Some(cwd_c) = cwd_c.as_ref() {
                    let _ = libc::chdir(cwd_c.as_ptr());
                }

                libc::execvp(cmd_c.as_ptr(), argv.as_ptr());
                libc::_exit(127);
            }
        }

        // Parent process: keep a slave fd open so the master read never sees
        // EIO before the child has opened its own slave.
        let slave = unsafe { libc::open(slave_name.as_ptr(), libc::O_RDWR) };
        if slave < 0 {
            unsafe { libc::close(master) };
            unsafe { libc::kill(pid, libc::SIGKILL) };
            return Err(ProcessError::Io(std::io::Error::last_os_error()));
        }

        // Set initial window size before the child starts.
        let _ = set_winsize(slave, cols, rows);

        let (reader_tx, reader_rx) = mpsc::channel::<Vec<u8>>();
        let (shutdown_read, shutdown_write) = unsafe { pipe()? };
        let (ack_tx, ack_rx) = mpsc::channel::<()>();

        spawn_reader_thread(master, reader_tx, shutdown_read, ack_tx);

        Ok(Self {
            master,
            slave,
            child_pid: pid,
            reader_rx,
            shutdown_write,
            ack_rx,
        })
    }
}

impl PtyHandle for UnixPty {
    fn write(&self, data: &[u8]) -> Result<(), ProcessError> {
        if self.master < 0 {
            return Err(ProcessError::Pty("PTY master is closed".to_string()));
        }
        let mut written = 0;
        while written < data.len() {
            let n = unsafe {
                libc::write(
                    self.master,
                    data[written..].as_ptr() as *const libc::c_void,
                    data.len() - written,
                )
            };
            if n <= 0 {
                return Err(ProcessError::Io(std::io::Error::last_os_error()));
            }
            written += n as usize;
        }
        Ok(())
    }

    fn read_available(&mut self) -> Vec<u8> {
        let mut out = Vec::new();
        while let Ok(chunk) = self.reader_rx.try_recv() {
            out.extend_from_slice(&chunk);
        }
        out
    }

    fn resize(&self, cols: u16, rows: u16) -> Result<(), ProcessError> {
        set_winsize(self.slave, cols, rows)
    }

    fn try_wait(&mut self) -> Result<Option<ExitStatus>, ProcessError> {
        let mut status: libc::c_int = 0;
        let result = unsafe { libc::waitpid(self.child_pid, &mut status, libc::WNOHANG) };
        if result < 0 {
            return Err(ProcessError::Io(std::io::Error::last_os_error()));
        }
        if result == 0 {
            Ok(None)
        } else {
            self.close_slave();
            Ok(Some(ExitStatus::from_raw(status)))
        }
    }

    fn kill(&mut self) -> Result<(), ProcessError> {
        let result = unsafe { libc::kill(self.child_pid, libc::SIGKILL) };
        if result < 0 {
            let err = std::io::Error::last_os_error();
            if err.kind() != std::io::ErrorKind::InvalidInput {
                return Err(ProcessError::Io(err));
            }
        }
        // Reap the child so it does not become a zombie.
        let _ = self.try_wait();
        self.close_slave();
        Ok(())
    }
}

impl UnixPty {
    fn close_slave(&mut self) {
        if self.slave >= 0 {
            unsafe { libc::close(self.slave) };
            self.slave = -1;
        }
    }

    fn shutdown_reader(&mut self) {
        if self.shutdown_write >= 0 {
            unsafe {
                let _ = libc::write(self.shutdown_write, [0u8].as_ptr() as *const _, 1);
            }
            let _ = self.ack_rx.recv_timeout(SHUTDOWN_TIMEOUT);
            unsafe { libc::close(self.shutdown_write) };
            self.shutdown_write = -1;
        }
    }
}

impl Drop for UnixPty {
    fn drop(&mut self) {
        self.shutdown_reader();
        if self.master >= 0 {
            unsafe { libc::close(self.master) };
            self.master = -1;
        }
        self.close_slave();
        let _ = self.kill();
    }
}

unsafe fn open_master_pty() -> Result<RawFd, ProcessError> {
    let fd = unsafe { libc::posix_openpt(libc::O_RDWR | libc::O_NOCTTY) };
    if fd < 0 {
        return Err(ProcessError::Io(std::io::Error::last_os_error()));
    }
    if unsafe { libc::grantpt(fd) } < 0 {
        let err = std::io::Error::last_os_error();
        unsafe { libc::close(fd) };
        return Err(ProcessError::Io(err));
    }
    if unsafe { libc::unlockpt(fd) } < 0 {
        let err = std::io::Error::last_os_error();
        unsafe { libc::close(fd) };
        return Err(ProcessError::Io(err));
    }
    Ok(fd)
}

unsafe fn slave_path(master: RawFd) -> Result<CString, ProcessError> {
    let ptr = unsafe { libc::ptsname(master) };
    if ptr.is_null() {
        return Err(ProcessError::Pty("ptsname returned null".to_string()));
    }
    unsafe { CStr::from_ptr(ptr) }
        .to_owned()
        .into_string()
        .map(CString::new)
        .map_err(|e| ProcessError::Pty(e.to_string()))?
        .map_err(|e| ProcessError::Pty(e.to_string()))
}

unsafe fn pipe() -> Result<(RawFd, RawFd), ProcessError> {
    let mut fds = [0; 2];
    if unsafe { libc::pipe(fds.as_mut_ptr()) } < 0 {
        Err(ProcessError::Io(std::io::Error::last_os_error()))
    } else {
        Ok((fds[0], fds[1]))
    }
}

fn set_winsize(slave: RawFd, cols: u16, rows: u16) -> Result<(), ProcessError> {
    if slave < 0 {
        return Ok(());
    }
    let ws = libc::winsize {
        ws_row: rows,
        ws_col: cols,
        ws_xpixel: 0,
        ws_ypixel: 0,
    };
    let result = unsafe { libc::ioctl(slave, libc::TIOCSWINSZ, &ws as *const _) };
    if result < 0 {
        Err(ProcessError::Io(std::io::Error::last_os_error()))
    } else {
        Ok(())
    }
}

fn spawn_reader_thread(
    master: RawFd,
    tx: mpsc::Sender<Vec<u8>>,
    shutdown_read: RawFd,
    ack_tx: mpsc::Sender<()>,
) {
    thread::spawn(move || {
        let mut buf = [0u8; 4096];
        let mut fds = [
            libc::pollfd {
                fd: master,
                events: libc::POLLIN,
                revents: 0,
            },
            libc::pollfd {
                fd: shutdown_read,
                events: libc::POLLIN,
                revents: 0,
            },
        ];

        loop {
            fds[0].revents = 0;
            fds[1].revents = 0;
            let n = unsafe { libc::poll(fds.as_mut_ptr(), fds.len() as _, -1) };
            if n < 0 {
                break;
            }

            if fds[1].revents != 0 {
                // Shutdown requested.
                let mut drain = [0u8; 8];
                let _ =
                    unsafe { libc::read(shutdown_read, drain.as_mut_ptr() as *mut _, drain.len()) };
                break;
            }

            if fds[0].revents & libc::POLLIN == 0 {
                continue;
            }

            let nread =
                unsafe { libc::read(master, buf.as_mut_ptr() as *mut libc::c_void, buf.len()) };
            if nread <= 0 {
                break;
            }
            if tx.send(buf[..nread as usize].to_vec()).is_err() {
                break;
            }
        }

        unsafe { libc::close(shutdown_read) };
        let _ = ack_tx.send(());
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_pty_spawn_cat_roundtrip() {
        let mut pty = UnixPty::spawn("/bin/cat", Vec::new(), None, 80, 24).unwrap();
        std::thread::sleep(std::time::Duration::from_millis(100));

        pty.write(b"hello pty\n").unwrap();
        std::thread::sleep(std::time::Duration::from_millis(200));

        let out = pty.read_available();
        let text = String::from_utf8_lossy(&out);
        assert!(text.contains("hello pty"), "expected echo, got: {text:?}");

        pty.kill().unwrap();
    }

    #[test]
    fn test_pty_resize() {
        let mut pty = UnixPty::spawn("cat", Vec::new(), None, 80, 24).unwrap();
        pty.resize(100, 30).expect("resize should succeed");
        pty.kill().unwrap();
    }

    #[test]
    fn test_pty_shell_exits() {
        let mut pty = UnixPty::spawn(
            "/bin/sh",
            vec!["-c".to_string(), "exit 42".to_string()],
            None,
            80,
            24,
        )
        .unwrap();
        let deadline = std::time::Instant::now() + std::time::Duration::from_secs(5);
        let status = loop {
            match pty.try_wait().unwrap() {
                Some(s) => break s,
                None if std::time::Instant::now() >= deadline => panic!("shell did not exit"),
                None => std::thread::sleep(std::time::Duration::from_millis(20)),
            }
        };
        assert_eq!(status.code(), Some(42));
    }
}
