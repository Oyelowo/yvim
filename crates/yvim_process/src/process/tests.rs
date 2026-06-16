#[cfg(test)]
mod tests {
    use std::time::Duration;

    use yvim_core::ProcessId;

    use crate::ProcessError;
    use crate::process::Process;

    async fn poll_stdout(proc: &mut Process, timeout: Duration) -> Vec<String> {
        let deadline = tokio::time::Instant::now() + timeout;
        loop {
            let lines = proc.read_stdout();
            if !lines.is_empty() {
                return lines;
            }
            if tokio::time::Instant::now() >= deadline {
                return Vec::new();
            }
            tokio::time::sleep(Duration::from_millis(5)).await;
        }
    }

    async fn poll_stderr(proc: &mut Process, timeout: Duration) -> Vec<String> {
        let deadline = tokio::time::Instant::now() + timeout;
        loop {
            let lines = proc.read_stderr();
            if !lines.is_empty() {
                return lines;
            }
            if tokio::time::Instant::now() >= deadline {
                return Vec::new();
            }
            tokio::time::sleep(Duration::from_millis(5)).await;
        }
    }

    #[tokio::test]
    async fn test_spawn_echo() {
        let child = tokio::process::Command::new("echo")
            .arg("hello")
            .stdout(std::process::Stdio::piped())
            .stderr(std::process::Stdio::piped())
            .spawn()
            .unwrap();

        let mut proc = Process::new(
            ProcessId::new(1),
            "echo".into(),
            vec!["hello".into()],
            child,
            false,
        );

        let stdout = poll_stdout(&mut proc, Duration::from_secs(2)).await;
        assert_eq!(stdout, vec!["hello"]);

        let status = proc.wait().await.unwrap();
        assert!(status.success());
    }

    #[tokio::test]
    async fn test_stderr_capture() {
        let child = tokio::process::Command::new("sh")
            .arg("-c")
            .arg("echo error >&2")
            .stdout(std::process::Stdio::piped())
            .stderr(std::process::Stdio::piped())
            .spawn()
            .unwrap();

        let mut proc = Process::new(
            ProcessId::new(1),
            "sh".into(),
            vec!["-c".into(), "echo error >&2".into()],
            child,
            false,
        );

        let stderr = poll_stderr(&mut proc, Duration::from_secs(2)).await;
        assert_eq!(stderr, vec!["error"]);

        proc.wait().await.unwrap();
    }

    #[tokio::test]
    async fn test_stdin_write() {
        let child = tokio::process::Command::new("cat")
            .stdout(std::process::Stdio::piped())
            .stdin(std::process::Stdio::piped())
            .spawn()
            .unwrap();

        let proc = Process::new(ProcessId::new(1), "cat".into(), vec![], child, true);

        proc.write_stdin("hello world").unwrap();
        proc.write_stdin("second line").unwrap();

        drop(proc);
    }

    #[tokio::test]
    async fn test_wait_timeout() {
        let child = tokio::process::Command::new("sleep")
            .arg("10")
            .stdout(std::process::Stdio::piped())
            .stderr(std::process::Stdio::piped())
            .spawn()
            .unwrap();

        let mut proc = Process::new(
            ProcessId::new(1),
            "sleep".into(),
            vec!["10".into()],
            child,
            false,
        );

        let err = proc
            .wait_timeout(Duration::from_millis(100))
            .await
            .unwrap_err();
        assert!(matches!(err, ProcessError::Timeout));
    }

    #[tokio::test]
    async fn test_try_wait() {
        let child = tokio::process::Command::new("echo")
            .arg("hi")
            .stdout(std::process::Stdio::piped())
            .stderr(std::process::Stdio::piped())
            .spawn()
            .unwrap();

        let mut proc = Process::new(
            ProcessId::new(1),
            "echo".into(),
            vec!["hi".into()],
            child,
            false,
        );

        assert!(proc.try_wait().unwrap().is_none());
        proc.wait().await.unwrap();
        assert!(proc.try_wait().is_err());
    }

    #[tokio::test]
    async fn test_kill() {
        let child = tokio::process::Command::new("sleep")
            .arg("10")
            .stdout(std::process::Stdio::piped())
            .stderr(std::process::Stdio::piped())
            .spawn()
            .unwrap();

        let mut proc = Process::new(
            ProcessId::new(1),
            "sleep".into(),
            vec!["10".into()],
            child,
            false,
        );

        proc.kill().await.unwrap();
        assert!(proc.wait().await.is_err());
    }

    #[tokio::test]
    async fn test_drop_reaps_child() {
        let child = tokio::process::Command::new("sleep")
            .arg("30")
            .stdout(std::process::Stdio::piped())
            .stderr(std::process::Stdio::piped())
            .spawn()
            .unwrap();

        let proc = Process::new(
            ProcessId::new(1),
            "sleep".into(),
            vec!["30".into()],
            child,
            false,
        );
        drop(proc);

        // Give tokio a moment to deliver SIGKILL and reap.
        tokio::time::sleep(Duration::from_millis(100)).await;
    }

    #[tokio::test]
    async fn test_process_spawn_public() {
        let mut proc = Process::spawn("echo", vec!["public".to_string()], false)
            .await
            .unwrap();
        assert_eq!(proc.id(), ProcessId::new(0));
        assert_eq!(proc.cmd(), "echo");
        assert_eq!(proc.args(), &["public".to_string()]);
        assert!(!proc.has_stdin());

        let stdout = poll_stdout(&mut proc, Duration::from_secs(2)).await;
        assert_eq!(stdout, vec!["public"]);

        let status = proc.wait().await.unwrap();
        assert!(status.success());
    }

    #[tokio::test]
    async fn test_process_accessors() {
        let child = tokio::process::Command::new("true")
            .stdout(std::process::Stdio::piped())
            .stderr(std::process::Stdio::piped())
            .spawn()
            .unwrap();

        let proc = Process::new(
            ProcessId::new(42),
            "true".into(),
            vec!["a".into(), "b".into()],
            child,
            true,
        );

        assert_eq!(proc.id(), ProcessId::new(42));
        assert_eq!(proc.cmd(), "true");
        assert_eq!(proc.args(), &["a", "b"]);
        assert!(proc.has_stdin());

        drop(proc);
    }

    #[tokio::test]
    async fn test_read_stdout_empty() {
        let child = tokio::process::Command::new("true")
            .stdout(std::process::Stdio::piped())
            .stderr(std::process::Stdio::piped())
            .spawn()
            .unwrap();

        let mut proc = Process::new(ProcessId::new(1), "true".into(), vec![], child, false);

        let _ = proc.wait().await.unwrap();
        assert!(proc.read_stdout().is_empty());
        assert!(proc.read_stderr().is_empty());
    }

    #[tokio::test]
    async fn test_read_stderr_empty() {
        let child = tokio::process::Command::new("true")
            .stdout(std::process::Stdio::piped())
            .stderr(std::process::Stdio::piped())
            .spawn()
            .unwrap();

        let mut proc = Process::new(ProcessId::new(1), "true".into(), vec![], child, false);

        let _ = proc.wait().await.unwrap();
        assert!(proc.read_stderr().is_empty());
    }

    #[tokio::test]
    async fn test_write_stdin_bytes() {
        let child = tokio::process::Command::new("cat")
            .stdout(std::process::Stdio::piped())
            .stdin(std::process::Stdio::piped())
            .spawn()
            .unwrap();

        let proc = Process::new(ProcessId::new(1), "cat".into(), vec![], child, true);

        proc.write_stdin_bytes(b"hello").unwrap();
        proc.write_stdin_bytes(b" world").unwrap();
        proc.write_stdin_bytes(b"\n").unwrap();
        // Close stdin by dropping the process after reading.
        drop(proc);
    }

    #[tokio::test]
    async fn test_write_stdin_unavailable() {
        let child = tokio::process::Command::new("true")
            .stdout(std::process::Stdio::piped())
            .spawn()
            .unwrap();

        let proc = Process::new(ProcessId::new(1), "true".into(), vec![], child, false);
        assert!(matches!(
            proc.write_stdin("hello").unwrap_err(),
            ProcessError::StdinNotAvailable
        ));
        drop(proc);
    }

    #[tokio::test]
    async fn test_write_stdin_bytes_unavailable() {
        let child = tokio::process::Command::new("true")
            .stdout(std::process::Stdio::piped())
            .spawn()
            .unwrap();

        let proc = Process::new(ProcessId::new(1), "true".into(), vec![], child, false);
        assert!(matches!(
            proc.write_stdin_bytes(b"hello").unwrap_err(),
            ProcessError::StdinNotAvailable
        ));
        drop(proc);
    }

    #[tokio::test]
    async fn test_kill_already_killed() {
        let child = tokio::process::Command::new("sleep")
            .arg("10")
            .stdout(std::process::Stdio::piped())
            .stderr(std::process::Stdio::piped())
            .spawn()
            .unwrap();

        let mut proc = Process::new(
            ProcessId::new(1),
            "sleep".into(),
            vec!["10".into()],
            child,
            false,
        );

        proc.kill().await.unwrap();
        assert!(matches!(
            proc.kill().await.unwrap_err(),
            ProcessError::AlreadyWaited
        ));
    }

    #[tokio::test]
    async fn test_wait_idempotent() {
        let child = tokio::process::Command::new("echo")
            .arg("hi")
            .stdout(std::process::Stdio::piped())
            .stderr(std::process::Stdio::piped())
            .spawn()
            .unwrap();

        let mut proc = Process::new(
            ProcessId::new(1),
            "echo".into(),
            vec!["hi".into()],
            child,
            false,
        );

        let status = proc.wait().await.unwrap();
        assert!(status.success());
        // `wait` is idempotent: a second call returns the cached status.
        let status2 = proc.wait().await.unwrap();
        assert_eq!(status2, status);
    }

    #[tokio::test]
    async fn test_terminate() {
        let child = tokio::process::Command::new("sleep")
            .arg("10")
            .stdout(std::process::Stdio::piped())
            .stderr(std::process::Stdio::piped())
            .spawn()
            .unwrap();

        let mut proc = Process::new(
            ProcessId::new(1),
            "sleep".into(),
            vec!["10".into()],
            child,
            false,
        );

        proc.terminate().await.unwrap();
        let status = proc.wait().await.unwrap();
        assert!(!status.success() || cfg!(windows));
    }

    #[tokio::test]
    async fn test_wait_timeout_success() {
        let child = tokio::process::Command::new("echo")
            .arg("ok")
            .stdout(std::process::Stdio::piped())
            .stderr(std::process::Stdio::piped())
            .spawn()
            .unwrap();

        let mut proc = Process::new(
            ProcessId::new(1),
            "echo".into(),
            vec!["ok".into()],
            child,
            false,
        );

        let status = proc.wait_timeout(Duration::from_secs(5)).await.unwrap();
        assert!(status.success());
    }

    #[tokio::test]
    async fn test_try_wait_after_exit() {
        let child = tokio::process::Command::new("echo")
            .arg("hi")
            .stdout(std::process::Stdio::piped())
            .stderr(std::process::Stdio::piped())
            .spawn()
            .unwrap();

        let mut proc = Process::new(
            ProcessId::new(1),
            "echo".into(),
            vec!["hi".into()],
            child,
            false,
        );

        let deadline = tokio::time::Instant::now() + Duration::from_secs(2);
        let status = loop {
            if let Some(status) = proc.try_wait().unwrap() {
                break status;
            }
            if tokio::time::Instant::now() >= deadline {
                panic!("process did not exit in time");
            }
            tokio::time::sleep(Duration::from_millis(10)).await;
        };
        assert!(status.success());
        assert!(matches!(
            proc.try_wait().unwrap_err(),
            ProcessError::AlreadyWaited
        ));
    }

    #[tokio::test]
    async fn test_multi_line_stdout() {
        let child = tokio::process::Command::new("sh")
            .arg("-c")
            .arg("printf 'line1\nline2\nline3\n'")
            .stdout(std::process::Stdio::piped())
            .stderr(std::process::Stdio::piped())
            .spawn()
            .unwrap();

        let mut proc = Process::new(
            ProcessId::new(1),
            "sh".into(),
            vec!["-c".into(), "printf 'line1\nline2\nline3\n'".into()],
            child,
            false,
        );

        let stdout = poll_stdout(&mut proc, Duration::from_secs(2)).await;
        assert_eq!(stdout, vec!["line1", "line2", "line3"]);
        proc.wait().await.unwrap();
    }

    #[tokio::test]
    async fn test_drop_with_stdin() {
        let child = tokio::process::Command::new("cat")
            .stdout(std::process::Stdio::piped())
            .stdin(std::process::Stdio::piped())
            .spawn()
            .unwrap();

        let proc = Process::new(ProcessId::new(1), "cat".into(), vec![], child, true);
        proc.write_stdin("hello").unwrap();
        drop(proc);

        tokio::time::sleep(Duration::from_millis(50)).await;
    }

    #[tokio::test]
    async fn test_process_spawn_failure() {
        let result = Process::spawn("/definitely/not/a/real/binary", vec![], false).await;
        assert!(result.is_err());
    }
}
