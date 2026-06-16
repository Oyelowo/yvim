//! File watcher that monitors paths for changes.
//!
//! `FileWatcher` automatically selects the best available backend. When the
//! `notify-watcher` feature is enabled (the default) it uses the native OS
//! file-system event APIs via the `notify` crate. Otherwise it falls back to
//! a poll-based watcher.
//!
//! Both backends support debouncing and recursive directory watching.

use crate::Result;
use async_trait::async_trait;
use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::time::{Duration, SystemTime};
use tokio::sync::{Mutex, mpsc};
use tokio::task::JoinHandle;
use tracing::{debug, trace};

#[cfg(feature = "notify-watcher")]
use crate::IoError;
#[cfg(feature = "notify-watcher")]
use std::collections::HashSet;
#[cfg(feature = "notify-watcher")]
use tracing::warn;

/// Default latency used by the native backend for event debouncing and as
/// the polling interval for the fallback backend.
const DEFAULT_LATENCY: Duration = Duration::from_millis(100);

/// Events emitted by the file watcher.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum WatchEvent {
    /// File was modified.
    Modified(PathBuf),
    /// File was created.
    Created(PathBuf),
    /// File was removed.
    Removed(PathBuf),
    /// File was renamed (old path, new path).
    Renamed(PathBuf, PathBuf),
}

/// Backend abstraction for file-system watching implementations.
///
/// All backends are asynchronous and `Send` so they can be driven from the
/// Tokio runtime.
#[async_trait]
pub trait WatcherBackend: Send {
    /// Start the background watching task.
    fn start(&mut self);

    /// Start watching `path`.
    ///
    /// When `recursive` is `true` and `path` points to a directory, changes
    /// inside sub-directories are reported as well.
    async fn watch(&mut self, path: &Path, recursive: bool) -> Result<()>;

    /// Stop watching `path`.
    async fn unwatch(&mut self, path: &Path) -> Result<()>;

    /// Return the number of paths currently registered with the backend.
    async fn watched_count(&self) -> usize;

    /// Stop the background watching task.
    fn stop(&mut self);
}

/// High-level file watcher that selects the best available backend.
pub struct FileWatcher {
    backend: Box<dyn WatcherBackend>,
}

impl FileWatcher {
    /// Create a new watcher using the best available backend.
    ///
    /// Prefers the native `notify` backend when the `notify-watcher` feature
    /// is enabled, falling back to polling otherwise.
    pub fn new() -> (Self, mpsc::Receiver<WatchEvent>) {
        Self::with_latency(DEFAULT_LATENCY)
    }

    /// Create a new watcher with a custom latency value.
    ///
    /// For the native backend this is the debounce duration. For the polling
    /// fallback this is the poll interval.
    pub fn with_latency(latency: Duration) -> (Self, mpsc::Receiver<WatchEvent>) {
        let (sender, receiver) = mpsc::channel(256);
        let backend = best_available_backend(latency, sender);
        (Self { backend }, receiver)
    }

    /// Create a new watcher that uses the polling backend with a custom
    /// interval.
    pub fn with_interval(interval: Duration) -> (Self, mpsc::Receiver<WatchEvent>) {
        let (sender, receiver) = mpsc::channel(256);
        let backend = Box::new(PollingWatcher::new(interval, sender));
        (Self { backend }, receiver)
    }

    /// Watch a single path non-recursively.
    pub async fn watch(&mut self, path: impl AsRef<Path>) -> Result<()> {
        self.backend.watch(path.as_ref(), false).await
    }

    /// Watch a path recursively.
    ///
    /// For directories this also monitors all descendants. For files this
    /// behaves like [`Self::watch`].
    pub async fn watch_recursive(&mut self, path: impl AsRef<Path>) -> Result<()> {
        self.backend.watch(path.as_ref(), true).await
    }

    /// Stop watching a path.
    pub async fn unwatch(&mut self, path: impl AsRef<Path>) -> Result<()> {
        self.backend.unwatch(path.as_ref()).await
    }

    /// Start the background watching task.
    pub fn start(&mut self) {
        self.backend.start();
    }

    /// Stop the background watching task.
    pub fn stop(&mut self) {
        self.backend.stop();
    }

    /// Return the number of watched paths.
    pub async fn watched_count(&self) -> usize {
        self.backend.watched_count().await
    }
}

impl Default for FileWatcher {
    fn default() -> Self {
        let (watcher, _) = Self::new();
        watcher
    }
}

impl Drop for FileWatcher {
    fn drop(&mut self) {
        self.stop();
    }
}

fn best_available_backend(
    latency: Duration,
    sender: mpsc::Sender<WatchEvent>,
) -> Box<dyn WatcherBackend> {
    #[cfg(feature = "notify-watcher")]
    {
        match NotifyWatcher::new(latency, sender.clone()) {
            Ok(backend) => {
                debug!("using notify file watcher backend");
                return Box::new(backend);
            }
            Err(e) => {
                warn!("notify watcher unavailable, falling back to polling: {}", e);
            }
        }
    }

    debug!("using polling file watcher backend");
    Box::new(PollingWatcher::new(latency, sender))
}

// ---------------------------------------------------------------------------
// Polling backend
// ---------------------------------------------------------------------------

/// Poll-based file watcher with optional recursive directory tracking.
pub struct PollingWatcher {
    interval: Duration,
    roots: Arc<Mutex<HashMap<PathBuf, WatchRoot>>>,
    entries: Arc<Mutex<HashMap<PathBuf, WatchedEntry>>>,
    sender: mpsc::Sender<WatchEvent>,
    handle: Option<JoinHandle<()>>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct WatchRoot {
    recursive: bool,
}

#[derive(Debug, Clone, PartialEq, Eq)]
struct WatchedEntry {
    last_modified: Option<SystemTime>,
}

impl PollingWatcher {
    /// Create a new polling watcher.
    pub fn new(interval: Duration, sender: mpsc::Sender<WatchEvent>) -> Self {
        Self {
            interval,
            roots: Arc::new(Mutex::new(HashMap::new())),
            entries: Arc::new(Mutex::new(HashMap::new())),
            sender,
            handle: None,
        }
    }

    async fn scan_root(root: &Path, recursive: bool, entries: &mut HashMap<PathBuf, WatchedEntry>) {
        let mut stack: Vec<(PathBuf, bool)> = vec![(root.to_path_buf(), recursive)];
        while let Some((path, recurse)) = stack.pop() {
            if let Ok(meta) = tokio::fs::metadata(&path).await {
                let entry = WatchedEntry {
                    last_modified: meta.modified().ok(),
                };
                entries.insert(path.clone(), entry);
                if recurse
                    && meta.is_dir()
                    && let Ok(mut read_dir) = tokio::fs::read_dir(&path).await
                {
                    while let Ok(Some(child)) = read_dir.next_entry().await {
                        stack.push((child.path(), true));
                    }
                }
            }
        }
    }

    async fn poll_once(
        roots: &Mutex<HashMap<PathBuf, WatchRoot>>,
        entries: &Mutex<HashMap<PathBuf, WatchedEntry>>,
    ) -> Vec<WatchEvent> {
        let roots_guard = roots.lock().await;
        let mut new_entries: HashMap<PathBuf, WatchedEntry> = HashMap::new();
        for (root, opts) in roots_guard.iter() {
            Self::scan_root(root, opts.recursive, &mut new_entries).await;
        }
        drop(roots_guard);

        let mut events = Vec::new();
        let mut entries_guard = entries.lock().await;

        for path in entries_guard.keys() {
            if !new_entries.contains_key(path) {
                events.push(WatchEvent::Removed(path.clone()));
            }
        }

        for (path, entry) in new_entries.iter() {
            match entries_guard.get(path) {
                None => events.push(WatchEvent::Created(path.clone())),
                Some(old) if old.last_modified != entry.last_modified => {
                    events.push(WatchEvent::Modified(path.clone()));
                }
                _ => {}
            }
        }

        *entries_guard = new_entries;
        events
    }
}

#[async_trait]
impl WatcherBackend for PollingWatcher {
    fn start(&mut self) {
        if self.handle.is_some() {
            return;
        }

        let roots = Arc::clone(&self.roots);
        let entries = Arc::clone(&self.entries);
        let interval = self.interval;
        let sender = self.sender.clone();

        let handle = tokio::spawn(async move {
            let mut ticker = tokio::time::interval(interval);
            loop {
                ticker.tick().await;
                let events = Self::poll_once(&roots, &entries).await;
                for event in events {
                    trace!("poll watch event: {:?}", event);
                    if sender.send(event).await.is_err() {
                        break;
                    }
                }
            }
        });

        self.handle = Some(handle);
        debug!("polling watcher started");
    }

    async fn watch(&mut self, path: &Path, recursive: bool) -> Result<()> {
        let path = path.to_path_buf();
        let mut roots = self.roots.lock().await;
        roots.insert(path.clone(), WatchRoot { recursive });
        let roots_snapshot: Vec<(PathBuf, bool)> = roots
            .iter()
            .map(|(p, r)| (p.clone(), r.recursive))
            .collect();
        drop(roots);

        let mut entries = self.entries.lock().await;
        // Drop entries that are no longer covered by any root (for example,
        // descendants of a path that just switched from recursive to
        // non-recursive).
        entries.retain(|p, _| {
            roots_snapshot
                .iter()
                .any(|(root, rec)| root == p || (*rec && p.starts_with(root)))
        });
        // Pre-populate entries so we don't emit a spurious creation event for
        // paths that already exist.
        Self::scan_root(&path, recursive, &mut entries).await;
        debug!("polling watcher started watching: {}", path.display());
        Ok(())
    }

    async fn unwatch(&mut self, path: &Path) -> Result<()> {
        let path = path.to_path_buf();
        let mut roots = self.roots.lock().await;
        let removed = roots.remove(&path).is_some();
        let roots_snapshot: Vec<(PathBuf, bool)> = roots
            .iter()
            .map(|(p, r)| (p.clone(), r.recursive))
            .collect();
        drop(roots);

        if removed {
            let mut entries = self.entries.lock().await;
            // Remove entries that are no longer covered by any remaining root so
            // unwatching an existing path does not emit a spurious Removed event.
            entries.retain(|p, _| {
                roots_snapshot
                    .iter()
                    .any(|(root, rec)| root == p || (*rec && p.starts_with(root)))
            });
            debug!("polling watcher stopped watching: {}", path.display());
        }
        Ok(())
    }

    async fn watched_count(&self) -> usize {
        self.roots.lock().await.len()
    }

    fn stop(&mut self) {
        if let Some(handle) = self.handle.take() {
            handle.abort();
            debug!("polling watcher stopped");
        }
    }
}

impl Drop for PollingWatcher {
    fn drop(&mut self) {
        self.stop();
    }
}

// ---------------------------------------------------------------------------
// Notify backend
// ---------------------------------------------------------------------------

#[cfg(feature = "notify-watcher")]
/// Native OS file-system watcher backed by `notify`.
pub struct NotifyWatcher {
    debouncer: Option<
        notify_debouncer_full::Debouncer<
            notify::RecommendedWatcher,
            notify_debouncer_full::RecommendedCache,
        >,
    >,
    watched: Arc<Mutex<HashSet<PathBuf>>>,
    _handle: Option<std::thread::JoinHandle<()>>,
}

#[cfg(feature = "notify-watcher")]
impl NotifyWatcher {
    /// Create a new notify-backed watcher.
    pub fn new(debounce: Duration, sender: mpsc::Sender<WatchEvent>) -> Result<Self> {
        use notify_debouncer_full::new_debouncer;

        let (tx, rx) = std::sync::mpsc::channel();
        let debouncer = new_debouncer(debounce, None, tx)
            .map_err(|e| IoError::Watch(format!("failed to create notify debouncer: {e}")))?;

        let watched = Arc::new(Mutex::new(HashSet::new()));
        let handle = std::thread::spawn(move || {
            while let Ok(result) = rx.recv() {
                match result {
                    Ok(events) => {
                        for event in events {
                            for watch_event in Self::convert_event(event) {
                                if sender.blocking_send(watch_event).is_err() {
                                    return;
                                }
                            }
                        }
                    }
                    Err(errors) => {
                        for error in errors {
                            trace!("notify error: {}", error);
                        }
                    }
                }
            }
        });

        Ok(Self {
            debouncer: Some(debouncer),
            watched,
            _handle: Some(handle),
        })
    }

    fn convert_event(event: notify_debouncer_full::DebouncedEvent) -> Vec<WatchEvent> {
        use notify::event::{CreateKind, EventKind, ModifyKind, RemoveKind, RenameMode};

        let kind = event.kind;
        let paths = event.paths.clone();

        match kind {
            EventKind::Create(CreateKind::File) | EventKind::Create(CreateKind::Any) => {
                paths.into_iter().map(WatchEvent::Created).collect()
            }
            EventKind::Create(CreateKind::Folder) => {
                paths.into_iter().map(WatchEvent::Created).collect()
            }
            EventKind::Modify(ModifyKind::Name(RenameMode::Both)) if paths.len() == 2 => {
                vec![WatchEvent::Renamed(paths[0].clone(), paths[1].clone())]
            }
            EventKind::Modify(ModifyKind::Name(RenameMode::From)) => {
                paths.into_iter().map(WatchEvent::Removed).collect()
            }
            EventKind::Modify(ModifyKind::Name(RenameMode::To)) => {
                paths.into_iter().map(WatchEvent::Created).collect()
            }
            EventKind::Modify(_) => paths.into_iter().map(WatchEvent::Modified).collect(),
            EventKind::Remove(RemoveKind::File)
            | EventKind::Remove(RemoveKind::Folder)
            | EventKind::Remove(RemoveKind::Any) => {
                paths.into_iter().map(WatchEvent::Removed).collect()
            }
            _ => Vec::new(),
        }
    }
}

#[cfg(feature = "notify-watcher")]
#[async_trait]
impl WatcherBackend for NotifyWatcher {
    fn start(&mut self) {
        // Notify backend is always running once created.
    }

    async fn watch(&mut self, path: &Path, recursive: bool) -> Result<()> {
        use notify::RecursiveMode;

        let path = path.to_path_buf();
        let debouncer = self
            .debouncer
            .as_mut()
            .ok_or_else(|| IoError::Watch("notify watcher already stopped".into()))?;
        let mode = if recursive {
            RecursiveMode::Recursive
        } else {
            RecursiveMode::NonRecursive
        };
        debouncer
            .watch(&path, mode)
            .map_err(|e| IoError::Watch(format!("failed to watch {}: {e}", path.display())))?;

        self.watched.lock().await.insert(path.clone());
        debug!("notify watcher started watching: {}", path.display());
        Ok(())
    }

    async fn unwatch(&mut self, path: &Path) -> Result<()> {
        let path = path.to_path_buf();
        let debouncer = self
            .debouncer
            .as_mut()
            .ok_or_else(|| IoError::Watch("notify watcher already stopped".into()))?;
        debouncer
            .unwatch(&path)
            .map_err(|e| IoError::Watch(format!("failed to unwatch {}: {e}", path.display())))?;

        self.watched.lock().await.remove(&path);
        debug!("notify watcher stopped watching: {}", path.display());
        Ok(())
    }

    async fn watched_count(&self) -> usize {
        self.watched.lock().await.len()
    }

    fn stop(&mut self) {
        if self.debouncer.take().is_some() {
            debug!("notify watcher stopped");
        }
    }
}

#[cfg(feature = "notify-watcher")]
impl Drop for NotifyWatcher {
    fn drop(&mut self) {
        self.stop();
    }
}

// ---------------------------------------------------------------------------
// Tests
// ---------------------------------------------------------------------------

#[cfg(test)]
mod tests {
    use super::*;

    /// Serialize notify-backed tests to avoid contention between multiple
    /// FSEvents streams on macOS.
    #[cfg(feature = "notify-watcher")]
    static NOTIFY_TEST_LOCK: tokio::sync::Mutex<()> = tokio::sync::Mutex::const_new(());

    #[tokio::test]
    async fn test_watch_and_unwatch() {
        // Use the polling backend for a fast, deterministic registration test.
        let (mut watcher, _rx) = FileWatcher::with_interval(Duration::from_millis(50));
        let tmp = tempfile::NamedTempFile::new().unwrap();

        watcher.watch(tmp.path()).await.unwrap();
        assert_eq!(watcher.watched_count().await, 1);

        watcher.unwatch(tmp.path()).await.unwrap();
        assert_eq!(watcher.watched_count().await, 0);
    }

    #[tokio::test]
    async fn test_watch_duplicate_is_noop() {
        // Use the polling backend for a fast, deterministic registration test.
        let (mut watcher, _rx) = FileWatcher::with_interval(Duration::from_millis(50));
        let tmp = tempfile::NamedTempFile::new().unwrap();

        watcher.watch(tmp.path()).await.unwrap();
        watcher.watch(tmp.path()).await.unwrap();
        assert_eq!(watcher.watched_count().await, 1);
    }

    #[tokio::test]
    async fn test_detects_modification() {
        let (mut watcher, mut rx) = FileWatcher::with_interval(Duration::from_millis(50));
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("watched.txt");
        tokio::fs::write(&path, "v1").await.unwrap();

        watcher.watch(&path).await.unwrap();
        watcher.start();

        // Wait for initial state to be recorded.
        tokio::time::sleep(Duration::from_millis(100)).await;

        tokio::fs::write(&path, "v2").await.unwrap();

        let event = tokio::time::timeout(Duration::from_secs(5), rx.recv())
            .await
            .unwrap()
            .unwrap();

        watcher.stop();
        assert_eq!(event, WatchEvent::Modified(path));
    }

    #[tokio::test]
    async fn test_detects_creation() {
        let (mut watcher, mut rx) = FileWatcher::with_interval(Duration::from_millis(50));
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("new.txt");

        watcher.watch(&path).await.unwrap();
        watcher.start();

        tokio::time::sleep(Duration::from_millis(100)).await;
        tokio::fs::write(&path, "hello").await.unwrap();

        let event = tokio::time::timeout(Duration::from_secs(5), rx.recv())
            .await
            .unwrap()
            .unwrap();

        watcher.stop();
        assert_eq!(event, WatchEvent::Created(path));
    }

    #[tokio::test]
    async fn test_detects_removal() {
        let (mut watcher, mut rx) = FileWatcher::with_interval(Duration::from_millis(50));
        let tmp = tempfile::NamedTempFile::new().unwrap();
        let path = tmp.path().to_path_buf();

        watcher.watch(&path).await.unwrap();
        watcher.start();

        tokio::time::sleep(Duration::from_millis(100)).await;
        tokio::fs::remove_file(&path).await.unwrap();

        let event = tokio::time::timeout(Duration::from_secs(5), rx.recv())
            .await
            .unwrap()
            .unwrap();

        watcher.stop();
        assert_eq!(event, WatchEvent::Removed(path));
    }

    #[tokio::test]
    async fn test_polling_recursive_directory_watch() {
        let dir = tempfile::tempdir().unwrap();
        let sub = dir.path().join("sub");
        tokio::fs::create_dir(&sub).await.unwrap();
        let file = sub.join("deep.txt");

        let (mut watcher, mut rx) = FileWatcher::with_interval(Duration::from_millis(50));
        watcher.watch_recursive(dir.path()).await.unwrap();
        watcher.start();

        tokio::time::sleep(Duration::from_millis(100)).await;
        tokio::fs::write(&file, "deep").await.unwrap();

        let found = tokio::time::timeout(Duration::from_secs(5), async {
            while let Some(event) = rx.recv().await {
                if let WatchEvent::Created(ref p) = event {
                    if p == &file {
                        return true;
                    }
                }
            }
            false
        })
        .await
        .unwrap_or(false);

        watcher.stop();
        assert!(found, "expected Created event for {}", file.display());
    }

    #[tokio::test]
    async fn test_backend_trait_object() {
        let (tx, _rx) = mpsc::channel(256);
        let mut backend: Box<dyn WatcherBackend> =
            Box::new(PollingWatcher::new(Duration::from_millis(50), tx));

        let tmp = tempfile::NamedTempFile::new().unwrap();
        backend.watch(tmp.path(), false).await.unwrap();
        backend.unwatch(tmp.path()).await.unwrap();
    }

    #[tokio::test]
    #[cfg(feature = "notify-watcher")]
    async fn test_notify_watch_and_unwatch() {
        let _guard = NOTIFY_TEST_LOCK.lock().await;
        let (tx, _rx) = mpsc::channel(256);
        let mut backend = NotifyWatcher::new(Duration::from_millis(50), tx).unwrap();
        let tmp = tempfile::NamedTempFile::new().unwrap();

        backend.watch(tmp.path(), false).await.unwrap();
        backend.unwatch(tmp.path()).await.unwrap();
    }

    #[tokio::test]
    #[cfg(feature = "notify-watcher")]
    async fn test_notify_detects_creation() {
        let _guard = NOTIFY_TEST_LOCK.lock().await;
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("new.txt");

        let (mut watcher, mut rx) = FileWatcher::with_latency(Duration::from_millis(50));
        watcher.watch(dir.path()).await.unwrap();

        tokio::time::sleep(Duration::from_millis(100)).await;
        tokio::fs::write(&path, "hello").await.unwrap();

        let found = tokio::time::timeout(Duration::from_secs(5), async {
            while let Some(event) = rx.recv().await {
                if let WatchEvent::Created(ref p) = event {
                    if p.ends_with("new.txt") {
                        return true;
                    }
                }
            }
            false
        })
        .await
        .unwrap_or(false);

        watcher.stop();
        assert!(found, "expected Created event for new.txt");
    }

    #[tokio::test]
    #[cfg(feature = "notify-watcher")]
    async fn test_notify_recursive_directory_watch() {
        let _guard = NOTIFY_TEST_LOCK.lock().await;
        let dir = tempfile::tempdir().unwrap();
        let sub = dir.path().join("sub");
        tokio::fs::create_dir(&sub).await.unwrap();
        let file = sub.join("deep.txt");

        let (mut watcher, mut rx) = FileWatcher::with_latency(Duration::from_millis(50));
        watcher.watch_recursive(dir.path()).await.unwrap();

        tokio::time::sleep(Duration::from_millis(100)).await;
        tokio::fs::write(&file, "deep").await.unwrap();

        let found = tokio::time::timeout(Duration::from_secs(5), async {
            while let Some(event) = rx.recv().await {
                if let WatchEvent::Created(ref p) = event {
                    if p.ends_with("sub/deep.txt") {
                        return true;
                    }
                }
            }
            false
        })
        .await
        .unwrap_or(false);

        watcher.stop();
        assert!(found, "expected Created event for {}", file.display());
    }

    #[test]
    fn test_watchevent_variants() {
        let a = PathBuf::from("/a");
        let b = PathBuf::from("/b");

        assert_eq!(
            WatchEvent::Modified(a.clone()),
            WatchEvent::Modified(a.clone())
        );
        assert_ne!(
            WatchEvent::Modified(a.clone()),
            WatchEvent::Created(a.clone())
        );
        assert_eq!(
            WatchEvent::Renamed(a.clone(), b.clone()),
            WatchEvent::Renamed(a.clone(), b.clone())
        );

        // Clone works.
        let cloned = WatchEvent::Removed(a.clone());
        assert_eq!(cloned, WatchEvent::Removed(a));
    }

    #[tokio::test]
    async fn test_file_watcher_default_does_not_panic() {
        let watcher = FileWatcher::default();
        assert_eq!(watcher.watched_count().await, 0);
    }

    #[tokio::test]
    async fn test_file_watcher_drop_closes_sender() {
        let (mut watcher, mut rx) = FileWatcher::with_interval(Duration::from_millis(50));
        watcher.start();

        drop(watcher);

        // Once the watcher is dropped all sender clones are dropped, so the
        // receiver should report the channel as closed.
        let result = tokio::time::timeout(Duration::from_secs(2), rx.recv()).await;
        assert_eq!(result, Ok(None));
    }

    #[tokio::test]
    async fn test_polling_stop_without_start_is_safe() {
        let (mut watcher, _rx) = FileWatcher::with_interval(Duration::from_millis(50));
        watcher.stop();
        watcher.stop();
    }

    #[tokio::test]
    async fn test_polling_start_is_idempotent() {
        let (mut watcher, _rx) = FileWatcher::with_interval(Duration::from_millis(50));
        watcher.start();
        watcher.start();
        watcher.stop();
    }

    #[tokio::test]
    async fn test_unwatch_not_watched_is_ok() {
        let (mut watcher, _rx) = FileWatcher::with_interval(Duration::from_millis(50));
        let tmp = tempfile::NamedTempFile::new().unwrap();

        watcher.unwatch(tmp.path()).await.unwrap();
        assert_eq!(watcher.watched_count().await, 0);
    }

    #[tokio::test]
    async fn test_watch_nonexistent_path_then_create() {
        let (mut watcher, mut rx) = FileWatcher::with_interval(Duration::from_millis(50));
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("will-exist.txt");

        watcher.watch(&path).await.unwrap();
        assert_eq!(watcher.watched_count().await, 1);
        watcher.start();

        tokio::time::sleep(Duration::from_millis(100)).await;
        tokio::fs::write(&path, "hello").await.unwrap();

        let event = tokio::time::timeout(Duration::from_secs(5), rx.recv())
            .await
            .unwrap()
            .unwrap();

        watcher.stop();
        assert_eq!(event, WatchEvent::Created(path));
    }

    #[tokio::test]
    async fn test_polling_non_recursive_directory_ignores_descendants() {
        let (mut watcher, mut rx) = FileWatcher::with_interval(Duration::from_millis(50));
        let dir = tempfile::tempdir().unwrap();
        let sub = dir.path().join("sub");
        tokio::fs::create_dir(&sub).await.unwrap();
        let file = sub.join("deep.txt");

        watcher.watch(dir.path()).await.unwrap();
        watcher.start();

        tokio::time::sleep(Duration::from_millis(100)).await;
        tokio::fs::write(&file, "deep").await.unwrap();

        // Give the watcher a few poll intervals to potentially emit an event.
        let result = tokio::time::timeout(Duration::from_millis(400), rx.recv()).await;

        watcher.stop();
        assert!(
            result.is_err() || result.unwrap().is_none(),
            "non-recursive watch should not report changes inside subdirectories"
        );
    }

    #[tokio::test]
    async fn test_polling_detects_rename() {
        let (mut watcher, mut rx) = FileWatcher::with_interval(Duration::from_millis(50));
        let dir = tempfile::tempdir().unwrap();
        let old_path = dir.path().join("old.txt");
        let new_path = dir.path().join("new.txt");
        tokio::fs::write(&old_path, "data").await.unwrap();

        watcher.watch_recursive(dir.path()).await.unwrap();
        watcher.start();

        tokio::time::sleep(Duration::from_millis(100)).await;
        tokio::fs::rename(&old_path, &new_path).await.unwrap();

        let mut saw_removed = false;
        let mut saw_created = false;
        let found = tokio::time::timeout(Duration::from_secs(5), async {
            while let Some(event) = rx.recv().await {
                match event {
                    WatchEvent::Removed(ref p) if p == &old_path => saw_removed = true,
                    WatchEvent::Created(ref p) if p == &new_path => saw_created = true,
                    _ => {}
                }
                if saw_removed && saw_created {
                    return true;
                }
            }
            false
        })
        .await
        .unwrap_or(false);

        watcher.stop();
        assert!(found, "expected Removed(old) and Created(new) events");
    }

    #[tokio::test]
    async fn test_polling_detects_multiple_creations() {
        let (mut watcher, mut rx) = FileWatcher::with_interval(Duration::from_millis(50));
        let dir = tempfile::tempdir().unwrap();

        watcher.watch_recursive(dir.path()).await.unwrap();
        watcher.start();

        tokio::time::sleep(Duration::from_millis(100)).await;
        tokio::fs::write(dir.path().join("a.txt"), "a")
            .await
            .unwrap();
        tokio::fs::write(dir.path().join("b.txt"), "b")
            .await
            .unwrap();

        let mut created = std::collections::HashSet::new();
        let found = tokio::time::timeout(Duration::from_secs(5), async {
            while let Some(event) = rx.recv().await {
                if let WatchEvent::Created(p) = event {
                    created.insert(p.file_name().unwrap().to_os_string());
                }
                if created.len() == 2 {
                    return true;
                }
            }
            false
        })
        .await
        .unwrap_or(false);

        watcher.stop();
        assert!(found, "expected Created events for a.txt and b.txt");
    }

    #[tokio::test]
    async fn test_watch_recursive_updates_existing_root() {
        let (mut watcher, mut rx) = FileWatcher::with_interval(Duration::from_millis(50));
        let dir = tempfile::tempdir().unwrap();
        let sub = dir.path().join("sub");
        tokio::fs::create_dir(&sub).await.unwrap();
        let file = sub.join("deep.txt");

        // Start non-recursive, then upgrade to recursive.
        watcher.watch(dir.path()).await.unwrap();
        watcher.watch_recursive(dir.path()).await.unwrap();
        watcher.start();

        tokio::time::sleep(Duration::from_millis(100)).await;
        tokio::fs::write(&file, "deep").await.unwrap();

        let found = tokio::time::timeout(Duration::from_secs(5), async {
            while let Some(event) = rx.recv().await {
                if let WatchEvent::Created(ref p) = event {
                    if p == &file {
                        return true;
                    }
                }
            }
            false
        })
        .await
        .unwrap_or(false);

        watcher.stop();
        assert!(
            found,
            "expected Created event after upgrading to recursive watch"
        );
    }

    #[tokio::test]
    async fn test_unwatch_does_not_emit_spurious_removed() {
        let (mut watcher, mut rx) = FileWatcher::with_interval(Duration::from_millis(50));
        let tmp = tempfile::NamedTempFile::new().unwrap();
        let path = tmp.path().to_path_buf();

        watcher.watch(&path).await.unwrap();
        watcher.start();

        tokio::time::sleep(Duration::from_millis(100)).await;
        watcher.unwatch(&path).await.unwrap();

        // The file still exists; unwatching it should not synthesize a Removed event.
        let result = tokio::time::timeout(Duration::from_millis(400), rx.recv()).await;

        watcher.stop();
        assert!(
            result.is_err() || result.unwrap().is_none(),
            "unwatching a still-existing path should not emit a Removed event"
        );
    }
}
