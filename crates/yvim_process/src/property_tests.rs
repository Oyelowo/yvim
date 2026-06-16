//! Property-based tests for `yvim_process`.

use std::time::Duration;

use quickcheck::{Arbitrary, Gen, TestResult, quickcheck};

use crate::process::Process;
use crate::shell::{run, run_with_timeout};
use crate::{ProcessError, ProcessManager};

/// Wrapper to generate strings without line endings.
#[derive(Debug, Clone)]
struct NoNewlineString(String);

impl Arbitrary for NoNewlineString {
    fn arbitrary(g: &mut Gen) -> Self {
        let len = usize::arbitrary(g) % 64;
        let s: String = (0..len)
            .map(|_| {
                // Printable ASCII except control characters and quotes/backslashes.
                let c = (b' ' + (u8::arbitrary(g) % 95)) as char;
                c
            })
            .filter(|&c| c != '\n' && c != '\r')
            .collect();
        Self(s)
    }

    fn shrink(&self) -> Box<dyn Iterator<Item = Self>> {
        Box::new(self.0.shrink().map(|s| {
            let filtered: String = s.chars().filter(|&c| c != '\n' && c != '\r').collect();
            Self(filtered)
        }))
    }
}

/// Wrapper to generate shell-safe alphanumeric strings.
#[derive(Debug, Clone)]
struct SafeShellString(String);

impl Arbitrary for SafeShellString {
    fn arbitrary(g: &mut Gen) -> Self {
        let len = usize::arbitrary(g) % 32;
        let s: String = (0..len)
            .map(|_| match u8::arbitrary(g) % 3 {
                0 => (b'0' + (u8::arbitrary(g) % 10)) as char,
                1 => (b'a' + (u8::arbitrary(g) % 26)) as char,
                _ => (b'A' + (u8::arbitrary(g) % 26)) as char,
            })
            .collect();
        Self(s)
    }

    fn shrink(&self) -> Box<dyn Iterator<Item = Self>> {
        Box::new(self.0.shrink().map(Self))
    }
}

quickcheck! {
    fn prop_manager_ids_monotonic(count: u8) -> TestResult {
        if count == 0 {
            return TestResult::discard();
        }
        let count = (count % 16).max(1) as usize;

        tokio::runtime::Builder::new_current_thread()
            .enable_all()
            .build()
            .unwrap()
            .block_on(async {
                let mut manager = ProcessManager::new();
                let mut ids = Vec::with_capacity(count);
                for _ in 0..count {
                    let id = manager.spawn("true", vec![]).await.unwrap();
                    ids.push(id.0);
                }

                for window in ids.windows(2) {
                    assert!(window[0] < window[1], "manager IDs must strictly increase");
                }
                assert_eq!(ids[0], 1, "first manager-assigned ID must be 1");
                assert_eq!(manager.len(), count);

                manager.shutdown().await;
            });

        TestResult::passed()
    }
}

quickcheck! {
    fn prop_id_accessor_roundtrip(raw_id: u64) -> TestResult {
        tokio::runtime::Builder::new_current_thread()
            .enable_all()
            .build()
            .unwrap()
            .block_on(async {
                let child = tokio::process::Command::new("true")
                    .stdout(std::process::Stdio::piped())
                    .stderr(std::process::Stdio::piped())
                    .spawn()
                    .unwrap();

                let proc = Process::new(
                    yvim_core::ProcessId::new(raw_id),
                    "true".into(),
                    vec![],
                    child,
                    false,
                );
                assert_eq!(proc.id().0, raw_id);
                assert_eq!(proc.cmd(), "true");
                assert!(proc.args().is_empty());
                assert!(!proc.has_stdin());
                drop(proc);
            });

        TestResult::passed()
    }
}

quickcheck! {
    fn prop_write_stdin_newline(input: NoNewlineString) -> TestResult {
        let line = input.0;
        tokio::runtime::Builder::new_current_thread()
            .enable_all()
            .build()
            .unwrap()
            .block_on(async {
                let child = tokio::process::Command::new("cat")
                    .stdout(std::process::Stdio::piped())
                    .stdin(std::process::Stdio::piped())
                    .spawn()
                    .unwrap();

                let mut proc = Process::new(
                    yvim_core::ProcessId::new(1),
                    "cat".into(),
                    vec![],
                    child,
                    true,
                );

                proc.write_stdin(&line).unwrap();

                let deadline = tokio::time::Instant::now() + Duration::from_secs(2);
                let stdout = loop {
                    let out = proc.read_stdout();
                    if !out.is_empty() {
                        break out;
                    }
                    if tokio::time::Instant::now() >= deadline {
                        panic!("cat did not echo stdin in time");
                    }
                    tokio::time::sleep(Duration::from_millis(5)).await;
                };

                assert_eq!(stdout, vec![line]);
                drop(proc);
            });

        TestResult::passed()
    }
}

quickcheck! {
    fn prop_shell_preserves_lines(lines: Vec<SafeShellString>) -> TestResult {
        let expected: Vec<String> = lines.iter().map(|s| s.0.clone()).collect();
        if expected.is_empty() {
            // `printf '%s\n'` with no args has undefined behavior across shells.
            return TestResult::discard();
        }

        let args: Vec<String> = expected.iter().map(|s| format!("'{}'", s)).collect();
        let command = format!("printf '%s\\n' {}", args.join(" "));

        tokio::runtime::Builder::new_current_thread()
            .enable_all()
            .build()
            .unwrap()
            .block_on(async {
                let out = run(&command).await.unwrap();
                assert_eq!(out.stdout, expected);
                assert!(out.stderr.is_empty());
                assert!(out.status.success());
            });

        TestResult::passed()
    }
}

quickcheck! {
    fn prop_run_with_timeout_never_exceeds(timeout_ms: u64) -> TestResult {
        // Use a bounded timeout large enough to absorb shell spawn overhead
        // under parallel test runners, while still verifying timely completion.
        let timeout = Duration::from_millis((timeout_ms % 500) + 1000);

        tokio::runtime::Builder::new_current_thread()
            .enable_all()
            .build()
            .unwrap()
            .block_on(async {
                let start = std::time::Instant::now();
                let out = run_with_timeout("echo ok", timeout).await.unwrap();
                let elapsed = start.elapsed();
                assert_eq!(out.stdout, vec!["ok"]);
                assert!(elapsed < timeout + Duration::from_millis(500));
            });

        TestResult::passed()
    }
}

quickcheck! {
    fn prop_process_error_from_io(code: u8) -> TestResult {
        let kind = match code % 4 {
            0 => std::io::ErrorKind::NotFound,
            1 => std::io::ErrorKind::PermissionDenied,
            2 => std::io::ErrorKind::TimedOut,
            _ => std::io::ErrorKind::Other,
        };
        let io_err = std::io::Error::new(kind, "generated");
        let err: ProcessError = io_err.into();
        assert!(matches!(err, ProcessError::Io(_)));
        TestResult::passed()
    }
}
