//! Windows ConPTY pseudo-terminal implementation.
//!
//! # Safety notes
//!
//! This module uses `unsafe` for the Win32 Console API. The invariants are:
//!
//! - All `HANDLE` values are owned by [`WindowsPty`] and are only closed in
//!   [`Drop`] (or in `kill`/`try_wait` for the process handle).
//! - The ConPTY handle (`HPCON`) is closed with `ClosePseudoConsole` exactly
//!   once.
//! - The reader thread receives handle values converted to `usize` and
//!   reconstructs `HANDLE`s inside the new thread, avoiding the need to move
//!   the non-`Send` `windows` crate newtype across threads.
//! - Handles are nulled out with `INVALID_HANDLE_VALUE` after closing so they
//!   are never double-closed.

use std::ffi::OsString;
use std::os::windows::ffi::OsStrExt;
use std::os::windows::process::ExitStatusExt;
use std::path::PathBuf;
use std::process::ExitStatus;
use std::sync::mpsc;
use std::thread;

use windows::Win32::Foundation::{
    BOOL, CloseHandle, HANDLE, INVALID_HANDLE_VALUE, WAIT_OBJECT_0, WAIT_TIMEOUT,
};
use windows::Win32::Security::SECURITY_ATTRIBUTES;
use windows::Win32::Storage::FileSystem::{ReadFile, WriteFile};
use windows::Win32::System::Console::{
    COORD, ClosePseudoConsole, CreatePseudoConsole, HPCON, ResizePseudoConsole,
};
use windows::Win32::System::Pipes::CreatePipe;
use windows::Win32::System::Threading::{
    CreateEventW, CreateProcessW, DeleteProcThreadAttributeList, EXTENDED_STARTUPINFO_PRESENT,
    GetExitCodeProcess, InitializeProcThreadAttributeList, LPPROC_THREAD_ATTRIBUTE_LIST,
    PROC_THREAD_ATTRIBUTE_PSEUDOCONSOLE, PROCESS_INFORMATION, STARTUPINFOEXW, SetEvent,
    TerminateProcess, UpdateProcThreadAttribute, WaitForSingleObject,
};

use crate::ProcessError;
use crate::pty::PtyHandle;

/// Windows ConPTY-backed pseudo-terminal handle.
pub struct WindowsPty {
    hpc: HPCON,
    process: HANDLE,
    #[allow(dead_code)]
    process_id: u32,
    stdin_write: HANDLE,
    stdout_read: HANDLE,
    reader_rx: mpsc::Receiver<Vec<u8>>,
    shutdown_event: HANDLE,
    reader_handle: Option<thread::JoinHandle<()>>,
}

/// Win32 handles are safe to send between threads (they are kernel objects),
/// so we assert `Send` for the whole type.
unsafe impl Send for WindowsPty {}

impl WindowsPty {
    /// Spawn `cmd` inside a new ConPTY pseudo-terminal with the given size.
    ///
    /// `cwd`, if provided, is set as the child process's current directory.
    ///
    /// # Errors
    ///
    /// Returns [`ProcessError::Pty`] if any ConPTY or spawn step fails, or
    /// [`ProcessError::Io`] for an underlying Win32 error.
    pub fn spawn(
        cmd: impl Into<String>,
        args: Vec<String>,
        cwd: Option<PathBuf>,
        cols: u16,
        rows: u16,
    ) -> Result<Self, ProcessError> {
        // Build a wide, null-terminated command line. This is a first-pass
        // implementation; proper quoting is left for future work.
        let cmd = cmd.into();
        let mut command_line = cmd;
        if !args.is_empty() {
            command_line.push(' ');
            command_line.push_str(&args.join(" "));
        }
        let mut command_wide: Vec<u16> = command_line.encode_utf16().collect();
        command_wide.push(0);

        // Build an optional wide, null-terminated current directory.
        let cwd_wide: Option<Vec<u16>> = cwd.map(|p| {
            let mut wide: Vec<u16> = OsString::from(p).encode_wide().collect();
            wide.push(0);
            wide
        });

        // Anonymous pipes for communication with the pseudo console.
        // The read end of the input pipe and the write end of the output pipe
        // are consumed by CreatePseudoConsole; the opposite ends are owned by
        // us.
        let sa = SECURITY_ATTRIBUTES {
            nLength: std::mem::size_of::<SECURITY_ATTRIBUTES>() as u32,
            bInheritHandle: true.into(),
            lpSecurityDescriptor: std::ptr::null_mut(),
        };

        let mut stdin_read = INVALID_HANDLE_VALUE;
        let mut stdin_write = INVALID_HANDLE_VALUE;
        let mut stdout_read = INVALID_HANDLE_VALUE;
        let mut stdout_write = INVALID_HANDLE_VALUE;

        unsafe {
            CreatePipe(&mut stdin_read, &mut stdin_write, Some(&sa), 0)
                .map_err(|_| ProcessError::Io(std::io::Error::last_os_error()))?;
            CreatePipe(&mut stdout_read, &mut stdout_write, Some(&sa), 0)
                .map_err(|_| ProcessError::Io(std::io::Error::last_os_error()))?;
        }

        // Create the pseudo console. The dimensions use the standard COORD
        // convention: X = columns, Y = rows.
        let size = COORD {
            X: cols as i16,
            Y: rows as i16,
        };
        let hpc = unsafe { CreatePseudoConsole(size, stdin_read, stdout_write, 0) }
            .map_err(|_| ProcessError::Io(std::io::Error::last_os_error()))?;

        // CreatePseudoConsole duplicates the handles it needs, so the caller
        // can close the originals immediately.
        unsafe {
            let _ = CloseHandle(stdin_read);
            let _ = CloseHandle(stdout_write);
        }

        // Build the thread attribute list that tells CreateProcessW to attach
        // the child to the ConPTY.
        let mut si: STARTUPINFOEXW = unsafe { std::mem::zeroed() };
        si.StartupInfo.cb = std::mem::size_of::<STARTUPINFOEXW>() as u32;

        let mut attr_size: usize = 0;
        unsafe {
            // First call computes the required buffer size.
            let _ = InitializeProcThreadAttributeList(
                LPPROC_THREAD_ATTRIBUTE_LIST(std::ptr::null_mut()),
                1,
                0,
                &mut attr_size,
            );
        }
        let mut attr_buf = vec![0u8; attr_size];
        let attr_list =
            LPPROC_THREAD_ATTRIBUTE_LIST(attr_buf.as_mut_ptr().cast::<std::ffi::c_void>());

        let init_result = unsafe {
            InitializeProcThreadAttributeList(attr_list, 1, 0, &mut attr_size)
                .map_err(|_| ProcessError::Io(std::io::Error::last_os_error()))
        };
        if let Err(e) = init_result {
            unsafe {
                let _ = CloseHandle(stdin_write);
                let _ = CloseHandle(stdout_read);
                ClosePseudoConsole(hpc);
            }
            return Err(e);
        }

        let update_result = unsafe {
            UpdateProcThreadAttribute(
                attr_list,
                0,
                PROC_THREAD_ATTRIBUTE_PSEUDOCONSOLE as usize,
                Some(&hpc as *const HPCON as *const std::ffi::c_void),
                std::mem::size_of::<HPCON>(),
                None,
                None,
            )
            .map_err(|_| ProcessError::Io(std::io::Error::last_os_error()))
        };
        if let Err(e) = update_result {
            unsafe {
                DeleteProcThreadAttributeList(attr_list);
                let _ = CloseHandle(stdin_write);
                let _ = CloseHandle(stdout_read);
                ClosePseudoConsole(hpc);
            }
            return Err(e);
        }

        si.lpAttributeList = attr_list;

        let cwd_pcwstr = cwd_wide
            .as_ref()
            .map(|w| windows::core::PCWSTR(w.as_ptr()))
            .unwrap_or_else(windows::core::PCWSTR::null);

        let mut pi = PROCESS_INFORMATION::default();
        let create_result = unsafe {
            CreateProcessW(
                windows::core::PCWSTR::null(),
                windows::core::PWSTR(command_wide.as_mut_ptr()),
                None,
                None,
                BOOL(0),
                EXTENDED_STARTUPINFO_PRESENT,
                None,
                cwd_pcwstr,
                &si.StartupInfo,
                &mut pi,
            )
            .map_err(|_| ProcessError::Io(std::io::Error::last_os_error()))
        };

        // The attribute list is no longer needed after process creation.
        unsafe {
            DeleteProcThreadAttributeList(attr_list);
        }

        if let Err(e) = create_result {
            unsafe {
                let _ = CloseHandle(stdin_write);
                let _ = CloseHandle(stdout_read);
                ClosePseudoConsole(hpc);
            }
            return Err(e);
        }

        // We don't need the main thread handle; keep only the process handle.
        unsafe {
            let _ = CloseHandle(pi.hThread);
        }

        let shutdown_event = unsafe { CreateEventW(None, true, false, None) }
            .map_err(|_| ProcessError::Io(std::io::Error::last_os_error()))?;

        let (reader_tx, reader_rx) = mpsc::channel::<Vec<u8>>();
        let reader_handle =
            spawn_reader_thread(stdout_read.0 as usize, reader_tx, shutdown_event.0 as usize);

        Ok(Self {
            hpc,
            process: pi.hProcess,
            process_id: pi.dwProcessId,
            stdin_write,
            stdout_read,
            reader_rx,
            shutdown_event,
            reader_handle: Some(reader_handle),
        })
    }
}

impl PtyHandle for WindowsPty {
    fn write(&self, data: &[u8]) -> Result<(), ProcessError> {
        if self.stdin_write == INVALID_HANDLE_VALUE {
            return Err(ProcessError::Pty("PTY stdin is closed".to_string()));
        }

        let mut written = 0;
        while written < data.len() {
            let mut n: u32 = 0;
            let result = unsafe {
                WriteFile(
                    self.stdin_write,
                    Some(&data[written..]),
                    Some(&mut n as *mut u32),
                    None,
                )
            };
            if result.is_err() || n == 0 {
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
        if self.hpc == HPCON(0) {
            return Err(ProcessError::Pty("PTY is closed".to_string()));
        }
        let size = COORD {
            X: cols as i16,
            Y: rows as i16,
        };
        unsafe { ResizePseudoConsole(self.hpc, size) }
            .map_err(|_| ProcessError::Io(std::io::Error::last_os_error()))?;
        Ok(())
    }

    fn try_wait(&mut self) -> Result<Option<ExitStatus>, ProcessError> {
        if self.process == INVALID_HANDLE_VALUE {
            return Ok(None);
        }
        match unsafe { WaitForSingleObject(self.process, 0) } {
            WAIT_OBJECT_0 => {
                let mut code: u32 = 0;
                unsafe { GetExitCodeProcess(self.process, &mut code) }
                    .map_err(|_| ProcessError::Io(std::io::Error::last_os_error()))?;
                unsafe {
                    let _ = CloseHandle(self.process);
                }
                self.process = INVALID_HANDLE_VALUE;
                Ok(Some(ExitStatus::from_raw(code)))
            }
            WAIT_TIMEOUT => Ok(None),
            _ => Err(ProcessError::Io(std::io::Error::last_os_error())),
        }
    }

    fn kill(&mut self) -> Result<(), ProcessError> {
        if self.process == INVALID_HANDLE_VALUE {
            return Ok(());
        }
        unsafe { TerminateProcess(self.process, 1) }
            .map_err(|_| ProcessError::Io(std::io::Error::last_os_error()))?;
        unsafe {
            let _ = WaitForSingleObject(self.process, 5000);
            let _ = CloseHandle(self.process);
        }
        self.process = INVALID_HANDLE_VALUE;
        Ok(())
    }
}

impl Drop for WindowsPty {
    fn drop(&mut self) {
        // Terminate and reap the child so the reader thread unblocks.
        let _ = self.kill();

        // Signal the reader thread to exit on its next loop iteration.
        unsafe {
            let _ = SetEvent(self.shutdown_event);
        }

        // Wait for the reader thread to finish before closing its handles.
        if let Some(handle) = self.reader_handle.take() {
            let _ = handle.join();
        }

        if self.hpc != HPCON(0) {
            unsafe {
                ClosePseudoConsole(self.hpc);
            }
            self.hpc = HPCON(0);
        }

        for h in [self.stdin_write, self.stdout_read, self.shutdown_event] {
            if h != INVALID_HANDLE_VALUE {
                unsafe {
                    let _ = CloseHandle(h);
                }
            }
        }
        self.stdin_write = INVALID_HANDLE_VALUE;
        self.stdout_read = INVALID_HANDLE_VALUE;
        self.shutdown_event = INVALID_HANDLE_VALUE;
    }
}

fn spawn_reader_thread(
    stdout_read: usize,
    tx: mpsc::Sender<Vec<u8>>,
    shutdown_event: usize,
) -> thread::JoinHandle<()> {
    thread::spawn(move || {
        let stdout_read = HANDLE(stdout_read as *mut std::ffi::c_void);
        let shutdown_event = HANDLE(shutdown_event as *mut std::ffi::c_void);
        let mut buf = [0u8; 4096];
        loop {
            // Check for a shutdown request before blocking on ReadFile.
            if unsafe { WaitForSingleObject(shutdown_event, 0) } == WAIT_OBJECT_0 {
                break;
            }

            let mut read_bytes: u32 = 0;
            let result = unsafe {
                ReadFile(
                    stdout_read,
                    Some(&mut buf),
                    Some(&mut read_bytes as *mut u32),
                    None,
                )
            };

            if result.is_err() || read_bytes == 0 {
                break;
            }

            if tx.send(buf[..read_bytes as usize].to_vec()).is_err() {
                break;
            }
        }
    })
}
