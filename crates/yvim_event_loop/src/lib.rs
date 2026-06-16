//! yvim_event_loop — Async event loop driving the entire editor.

use std::collections::{BinaryHeap, HashSet};
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::{Duration, Instant};

use crossbeam_channel::{Receiver, Sender};
use yvim_core::{KeyEvent, MouseEvent};
use yvim_terminal::InputEvent;

/// Handle to request redraws without borrowing the [`EventLoop`].
#[derive(Clone, Debug)]
pub struct RedrawHandle(Arc<AtomicBool>);

impl RedrawHandle {
    /// Request a redraw on the next frame.
    pub fn request(&self) {
        self.0.store(true, Ordering::Relaxed);
    }
}

/// All possible events in the editor.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Event {
    Key(KeyEvent),
    Mouse(MouseEvent),
    Paste(String),
    FocusGained,
    FocusLost,
    Resize { width: usize, height: usize },
    Signal(Signal),
    Timer(TimerId),
    LspMessage(u64, LspMessage),
    FileChanged(std::path::PathBuf),
    ProcessOutput { id: u64, data: Vec<u8> },
    ProcessExit { id: u64, status: i32 },
    User(String),
    Redraw,
    Idle,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Signal {
    Winch,
    Term,
    Int,
    Cont,
    Tstp,
    Hup,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum LspMessage {
    Request(u64, String, String),
    Response(u64, Result<String, String>),
    Notification(String, String),
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct TimerId(pub u64);

struct Timer {
    id: TimerId,
    deadline: Instant,
    interval: Option<Duration>,
}

impl PartialEq for Timer {
    fn eq(&self, other: &Self) -> bool {
        self.deadline == other.deadline && self.id.0 == other.id.0
    }
}

impl Eq for Timer {}

impl PartialOrd for Timer {
    fn partial_cmp(&self, other: &Self) -> Option<std::cmp::Ordering> {
        Some(self.cmp(other))
    }
}

impl Ord for Timer {
    fn cmp(&self, other: &Self) -> std::cmp::Ordering {
        other.deadline.cmp(&self.deadline)
    }
}

/// A far-future instant used as a safe fallback when a caller-provided
/// duration would overflow `Instant::now() + duration`.
fn far_future_instant() -> Instant {
    // One hundred years is effectively "never" for an editor session and is
    // guaranteed not to overflow when added to the current instant.
    Instant::now() + Duration::from_secs(60 * 60 * 24 * 365 * 100)
}

/// Event loop that multiplexes input, timers, signals, and external events.
pub struct EventLoop {
    event_sender: Sender<Event>,
    event_receiver: Receiver<Event>,
    timer_heap: BinaryHeap<Timer>,
    cancelled_timers: HashSet<TimerId>,
    next_timer_id: u64,
    running: Arc<AtomicBool>,
    redraw_pending: Arc<AtomicBool>,
    last_frame: Instant,
    frame_interval: Duration,
    /// Minimum time between Idle events to prevent busy-looping.
    idle_interval: Duration,
    last_idle: Instant,
}

impl EventLoop {
    pub fn new() -> Self {
        let (tx, rx) = crossbeam_channel::unbounded();
        Self {
            event_sender: tx,
            event_receiver: rx,
            timer_heap: BinaryHeap::new(),
            cancelled_timers: HashSet::new(),
            next_timer_id: 1,
            running: Arc::new(AtomicBool::new(false)),
            redraw_pending: Arc::new(AtomicBool::new(false)),
            last_frame: Instant::now(),
            frame_interval: Duration::from_secs_f64(1.0 / 60.0),
            idle_interval: Duration::from_millis(16),
            last_idle: Instant::now(),
        }
    }

    pub fn sender(&self) -> Sender<Event> {
        self.event_sender.clone()
    }

    pub fn schedule_timer(&mut self, delay: Duration) -> TimerId {
        let id = TimerId(self.next_timer_id);
        self.next_timer_id += 1;
        self.timer_heap.push(Timer {
            id,
            deadline: Instant::now()
                .checked_add(delay)
                .unwrap_or_else(far_future_instant),
            interval: None,
        });
        id
    }

    pub fn schedule_interval(&mut self, interval: Duration) -> TimerId {
        // A zero interval would reschedule itself with the same deadline and
        // spin forever, so enforce a positive minimum.
        let interval = interval.max(Duration::from_nanos(1));
        let id = TimerId(self.next_timer_id);
        self.next_timer_id += 1;
        self.timer_heap.push(Timer {
            id,
            deadline: Instant::now()
                .checked_add(interval)
                .unwrap_or_else(far_future_instant),
            interval: Some(interval),
        });
        id
    }

    /// Cancel a timer. O(1) amortized — lazily skipped when fired.
    pub fn cancel_timer(&mut self, id: TimerId) {
        self.cancelled_timers.insert(id);
    }

    pub fn request_redraw(&self) {
        self.redraw_pending.store(true, Ordering::Relaxed);
    }

    /// Obtain a [`RedrawHandle`] that can be used to request redraws
    /// from contexts where the [`EventLoop`] itself is not accessible.
    pub fn redraw_handle(&self) -> RedrawHandle {
        RedrawHandle(self.redraw_pending.clone())
    }

    pub fn take_redraw(&self) -> bool {
        self.redraw_pending.swap(false, Ordering::Relaxed)
    }

    pub fn run<F>(&mut self, mut handler: F) -> std::io::Result<()>
    where
        F: FnMut(Event) -> std::ops::ControlFlow<()>,
    {
        self.running.store(true, Ordering::SeqCst);
        while self.running.load(Ordering::Relaxed) {
            while let Ok(event) = self.event_receiver.try_recv() {
                if handler(event).is_break() {
                    self.running.store(false, Ordering::Relaxed);
                    return Ok(());
                }
            }
            let now = Instant::now();
            while let Some(timer) = self.timer_heap.peek() {
                if timer.deadline > now {
                    break;
                }
                let timer = self.timer_heap.pop().unwrap();
                // Skip lazily-cancelled timers
                if self.cancelled_timers.remove(&timer.id) {
                    continue;
                }
                if handler(Event::Timer(timer.id)).is_break() {
                    self.running.store(false, Ordering::Relaxed);
                    return Ok(());
                }
                if let Some(interval) = timer.interval {
                    self.timer_heap.push(Timer {
                        id: timer.id,
                        deadline: now.checked_add(interval).unwrap_or_else(far_future_instant),
                        interval: Some(interval),
                    });
                }
            }
            // Redraw takes priority over Idle to prevent starvation
            if self.take_redraw() {
                let elapsed = self.last_frame.elapsed();
                if elapsed >= self.frame_interval {
                    if handler(Event::Redraw).is_break() {
                        self.running.store(false, Ordering::Relaxed);
                        return Ok(());
                    }
                    self.last_frame = Instant::now();
                } else {
                    self.redraw_pending.store(true, Ordering::Relaxed);
                }
            } else if self.event_receiver.is_empty()
                && self
                    .timer_heap
                    .peek()
                    .map(|t| t.deadline > now)
                    .unwrap_or(true)
                && self.last_idle.elapsed() >= self.idle_interval
            {
                self.last_idle = Instant::now();
                if handler(Event::Idle).is_break() {
                    self.running.store(false, Ordering::Relaxed);
                    return Ok(());
                }
            }
            let sleep_duration = self
                .timer_heap
                .peek()
                .map(|t| t.deadline.saturating_duration_since(now))
                .unwrap_or(Duration::from_millis(16));
            std::thread::sleep(sleep_duration.min(Duration::from_millis(16)));
        }
        Ok(())
    }

    pub fn stop(&self) {
        self.running.store(false, Ordering::Relaxed);
    }

    pub fn set_fps(&mut self, fps: u32) {
        self.frame_interval = Duration::from_secs_f64(1.0 / fps.max(1) as f64);
    }
}

impl Default for EventLoop {
    fn default() -> Self {
        Self::new()
    }
}

pub struct EventInjector {
    sender: Sender<Event>,
}

impl EventInjector {
    pub fn new(sender: Sender<Event>) -> Self {
        Self { sender }
    }

    pub fn send(&self, event: Event) {
        let _ = self.sender.send(event);
    }

    pub fn redraw(&self) {
        let _ = self.sender.send(Event::Redraw);
    }

    pub fn resize(&self, width: usize, height: usize) {
        let _ = self.sender.send(Event::Resize { width, height });
    }

    pub fn lsp_message(&self, server_id: u64, msg: LspMessage) {
        let _ = self.sender.send(Event::LspMessage(server_id, msg));
    }

    pub fn file_changed(&self, path: std::path::PathBuf) {
        let _ = self.sender.send(Event::FileChanged(path));
    }
}

/// Convert terminal input events to editor events.
pub fn convert_terminal_event(ev: InputEvent) -> Option<Event> {
    match ev {
        InputEvent::Key(k) => Some(Event::Key(k)),
        InputEvent::Mouse(m) => Some(Event::Mouse(m)),
        InputEvent::Paste(s) => Some(Event::Paste(s)),
        InputEvent::FocusGained => Some(Event::FocusGained),
        InputEvent::FocusLost => Some(Event::FocusLost),
        InputEvent::Resize { width, height } => Some(Event::Resize { width, height }),
        InputEvent::Unknown(_) => None,
    }
}

#[cfg(test)]
mod tests;
