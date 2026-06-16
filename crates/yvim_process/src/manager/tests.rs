#[cfg(test)]
mod tests {
    use std::time::{Duration, Instant};

    use yvim_core::ProcessId;

    use crate::error::ProcessError;
    use crate::manager::ProcessManager;

    async fn wait_until_empty(manager: &mut ProcessManager, timeout: Duration) -> bool {
        let deadline = Instant::now() + timeout;
        while Instant::now() < deadline {
            manager.reap_zombies().await;
            if manager.is_empty() {
                return true;
            }
            tokio::time::sleep(Duration::from_millis(10)).await;
        }
        false
    }

    #[tokio::test]
    async fn test_spawn_and_wait() {
        let mut manager = ProcessManager::new();
        let id = manager
            .spawn("echo", vec!["hello".to_string()])
            .await
            .unwrap();
        assert_eq!(manager.len(), 1);

        let status = manager.wait(id).await.unwrap();
        assert!(status.success());
        assert!(manager.is_empty());
    }

    #[tokio::test]
    async fn test_spawn_multiple() {
        let mut manager = ProcessManager::new();
        let id1 = manager.spawn("echo", vec!["a".to_string()]).await.unwrap();
        let id2 = manager.spawn("echo", vec!["b".to_string()]).await.unwrap();
        assert_eq!(manager.len(), 2);

        let _ = manager.wait(id1).await;
        let _ = manager.wait(id2).await;
        assert!(manager.is_empty());
    }

    #[tokio::test]
    async fn test_kill() {
        let mut manager = ProcessManager::new();
        let id = manager
            .spawn("sleep", vec!["10".to_string()])
            .await
            .unwrap();
        assert_eq!(manager.len(), 1);

        manager.kill(id).await.unwrap();
        assert!(matches!(
            manager.wait(id).await.unwrap_err(),
            ProcessError::AlreadyWaited
        ));
        manager.reap_zombies().await;
        assert!(manager.is_empty());
    }

    #[tokio::test]
    async fn test_read_output() {
        let mut manager = ProcessManager::new();
        let id = manager
            .spawn("echo", vec!["hello_world".to_string()])
            .await
            .unwrap();

        let mut stdout = Vec::new();
        let deadline = Instant::now() + Duration::from_secs(2);
        while Instant::now() < deadline {
            let proc = manager.get_mut(id).unwrap();
            stdout = proc.read_stdout();
            if stdout.iter().any(|line| line.contains("hello_world")) {
                break;
            }
            tokio::time::sleep(Duration::from_millis(10)).await;
        }

        assert_eq!(stdout, vec!["hello_world"]);

        let _ = manager.wait(id).await;
    }

    #[tokio::test]
    async fn test_wait_timeout() {
        let mut manager = ProcessManager::new();
        let id = manager
            .spawn("sleep", vec!["10".to_string()])
            .await
            .unwrap();

        let err = manager
            .wait_timeout(id, Duration::from_millis(100))
            .await
            .unwrap_err();
        assert!(matches!(err, ProcessError::Timeout));
        assert!(manager.is_empty());
    }

    #[tokio::test]
    async fn test_reap_zombies() {
        let mut manager = ProcessManager::new();
        let _id = manager
            .spawn("echo", vec!["zombie".to_string()])
            .await
            .unwrap();

        assert!(
            wait_until_empty(&mut manager, Duration::from_secs(2)).await,
            "manager should reap exited echo process"
        );
    }

    #[tokio::test]
    async fn test_kill_all() {
        let mut manager = ProcessManager::new();
        let _id1 = manager
            .spawn("sleep", vec!["10".to_string()])
            .await
            .unwrap();
        let _id2 = manager
            .spawn("sleep", vec!["10".to_string()])
            .await
            .unwrap();
        assert_eq!(manager.len(), 2);

        manager.kill_all().await.unwrap();

        tokio::time::sleep(Duration::from_millis(50)).await;
        manager.reap_zombies().await;
        assert!(manager.is_empty());
    }

    #[tokio::test]
    async fn test_process_not_found() {
        let mut manager = ProcessManager::new();
        let fake_id = ProcessId::new(999);

        assert!(matches!(
            manager.wait(fake_id).await.unwrap_err(),
            ProcessError::NotFound(_)
        ));
        assert!(matches!(
            manager.kill(fake_id).await.unwrap_err(),
            ProcessError::NotFound(_)
        ));
    }

    #[tokio::test]
    async fn test_spawn_with_stdin() {
        let mut manager = ProcessManager::new();
        let id = manager.spawn_with_stdin("cat", vec![]).await.unwrap();

        let proc = manager.get(id).unwrap();
        proc.write_stdin("hello").unwrap();
        proc.write_stdin("world").unwrap();

        manager.remove(id);
    }

    #[tokio::test]
    async fn test_spawn_failure() {
        let mut manager = ProcessManager::new();
        let result = manager.spawn("/definitely/not/a/real/binary", vec![]).await;
        assert!(result.is_err());
        assert!(manager.is_empty());
    }

    #[test]
    fn test_manager_new() {
        let manager = ProcessManager::new();
        assert!(manager.is_empty());
        assert_eq!(manager.len(), 0);
    }

    #[tokio::test]
    async fn test_shutdown() {
        let mut manager = ProcessManager::new();
        let _id1 = manager
            .spawn("sleep", vec!["10".to_string()])
            .await
            .unwrap();
        let _id2 = manager
            .spawn("sleep", vec!["10".to_string()])
            .await
            .unwrap();
        manager.shutdown().await;
        assert!(manager.is_empty());
    }

    #[tokio::test]
    async fn test_get_and_get_mut() {
        let mut manager = ProcessManager::new();
        let id = manager.spawn("echo", vec!["hi".to_string()]).await.unwrap();

        let proc = manager.get(id).unwrap();
        assert_eq!(proc.id(), id);
        assert_eq!(proc.cmd(), "echo");

        let proc = manager.get_mut(id).unwrap();
        assert_eq!(proc.args(), &["hi".to_string()]);

        assert!(manager.get(ProcessId::new(999)).is_none());
        assert!(manager.get_mut(ProcessId::new(999)).is_none());

        let _ = manager.wait(id).await;
    }

    #[tokio::test]
    async fn test_remove() {
        let mut manager = ProcessManager::new();
        let id = manager.spawn("echo", vec!["x".to_string()]).await.unwrap();
        assert_eq!(manager.len(), 1);

        let removed = manager.remove(id).unwrap();
        assert_eq!(removed.id(), id);
        assert!(manager.get(id).is_none());
        assert_eq!(manager.len(), 0);
        assert!(manager.is_empty());

        assert!(manager.remove(ProcessId::new(999)).is_none());

        // The removed process still owns the child; dropping it reaps it.
        drop(removed);
    }

    #[tokio::test]
    async fn test_terminate_manager() {
        let mut manager = ProcessManager::new();
        let id = manager
            .spawn("sleep", vec!["10".to_string()])
            .await
            .unwrap();

        manager.terminate(id).await.unwrap();
        let status = manager.wait(id).await.unwrap();
        assert!(!status.success() || cfg!(windows));
    }

    #[tokio::test]
    async fn test_wait_timeout_success() {
        let mut manager = ProcessManager::new();
        let id = manager.spawn("echo", vec!["ok".to_string()]).await.unwrap();

        let status = manager
            .wait_timeout(id, Duration::from_secs(5))
            .await
            .unwrap();
        assert!(status.success());
        assert!(manager.is_empty());
    }

    #[tokio::test]
    async fn test_kill_all_empty() {
        let mut manager = ProcessManager::new();
        manager.kill_all().await.unwrap();
        assert!(manager.is_empty());
    }

    #[tokio::test]
    async fn test_shutdown_empty() {
        let mut manager = ProcessManager::new();
        manager.shutdown().await;
        assert!(manager.is_empty());
    }

    #[tokio::test]
    async fn test_id_monotonicity() {
        let mut manager = ProcessManager::new();
        let mut ids = Vec::new();
        for i in 0..5 {
            let id = manager.spawn("echo", vec![i.to_string()]).await.unwrap();
            ids.push(id);
        }

        for window in ids.windows(2) {
            assert!(window[0].0 < window[1].0, "IDs must strictly increase");
        }

        manager.shutdown().await;
    }

    #[tokio::test]
    async fn test_double_wait() {
        let mut manager = ProcessManager::new();
        let id = manager.spawn("echo", vec!["hi".to_string()]).await.unwrap();

        let status = manager.wait(id).await.unwrap();
        assert!(status.success());

        // After a successful wait the process is removed from tracking.
        assert!(matches!(
            manager.wait(id).await.unwrap_err(),
            ProcessError::NotFound(_)
        ));
    }

    #[tokio::test]
    async fn test_reap_zombies_mixed() {
        let mut manager = ProcessManager::new();
        let exited = manager
            .spawn("echo", vec!["done".to_string()])
            .await
            .unwrap();
        let running = manager
            .spawn("sleep", vec!["10".to_string()])
            .await
            .unwrap();

        // Give the echo process time to exit.
        tokio::time::sleep(Duration::from_millis(100)).await;
        manager.reap_zombies().await;

        assert!(manager.get(exited).is_none());
        assert!(manager.get(running).is_some());

        manager.kill(running).await.unwrap();
        assert!(
            wait_until_empty(&mut manager, Duration::from_secs(2)).await,
            "running process should be reaped after kill"
        );
    }

    #[tokio::test]
    async fn test_wait_removes_process() {
        let mut manager = ProcessManager::new();
        let id = manager.spawn("true", vec![]).await.unwrap();

        assert!(manager.get(id).is_some());
        let _ = manager.wait(id).await;
        assert!(manager.get(id).is_none());
        assert!(manager.get_mut(id).is_none());
    }

    #[tokio::test]
    async fn test_terminate_not_found() {
        let mut manager = ProcessManager::new();
        assert!(matches!(
            manager.terminate(ProcessId::new(999)).await.unwrap_err(),
            ProcessError::NotFound(_)
        ));
    }

    #[test]
    fn test_len_and_is_empty_consistent() {
        let mut manager = ProcessManager::new();
        assert!(manager.is_empty());
        assert_eq!(manager.len(), 0);

        // next_id is advanced even though no process is inserted.
        manager.next_id += 1;
        assert!(manager.is_empty());
        assert_eq!(manager.len(), 0);
    }
}
