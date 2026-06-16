use std::ops::ControlFlow;
use std::path::PathBuf;
use std::sync::mpsc;
use std::thread;
use std::time::Duration;

use quickcheck::{Arbitrary, Gen};
use yvim_core::{
    KeyCode, KeyEvent, KeyEventKind, KeyModifiers, MouseButton, MouseEvent, MouseEventKind,
};
use yvim_terminal::InputEvent;

use crate::{Event, EventInjector, EventLoop, LspMessage, Signal, TimerId, convert_terminal_event};

// =============================================================================
// QuickCheck arbitrary helpers
// =============================================================================

#[derive(Clone, Debug, PartialEq, Eq)]
struct TestKeyEvent(KeyEvent);

#[derive(Clone, Debug, PartialEq, Eq)]
struct TestMouseEvent(MouseEvent);

#[derive(Clone, Debug, PartialEq, Eq)]
struct TestInputEvent(InputEvent);

#[derive(Clone, Debug, PartialEq, Eq)]
struct TestEvent(Event);

fn arbitrary_key_modifiers(g: &mut Gen) -> KeyModifiers {
    KeyModifiers::from_bits_truncate(u8::arbitrary(g))
}

fn arbitrary_key_code(g: &mut Gen) -> KeyCode {
    type F = fn(&mut Gen) -> KeyCode;
    const VARIANTS: &[F] = &[
        |g| KeyCode::Char(char::arbitrary(g)),
        |g| KeyCode::F(u8::arbitrary(g)),
        |_| KeyCode::Backspace,
        |_| KeyCode::Enter,
        |_| KeyCode::Left,
        |_| KeyCode::Right,
        |_| KeyCode::Up,
        |_| KeyCode::Down,
        |_| KeyCode::Home,
        |_| KeyCode::End,
        |_| KeyCode::PageUp,
        |_| KeyCode::PageDown,
        |_| KeyCode::Tab,
        |_| KeyCode::BackTab,
        |_| KeyCode::Delete,
        |_| KeyCode::Insert,
        |_| KeyCode::Escape,
        |_| KeyCode::Null,
        |_| KeyCode::CapsLock,
        |_| KeyCode::ScrollLock,
        |_| KeyCode::NumLock,
        |_| KeyCode::PrintScreen,
        |_| KeyCode::Pause,
        |_| KeyCode::Menu,
        |_| KeyCode::KeypadBegin,
        |g| {
            KeyCode::Media(
                *g.choose(&[
                    yvim_core::MediaKeyCode::Play,
                    yvim_core::MediaKeyCode::Pause,
                    yvim_core::MediaKeyCode::PlayPause,
                    yvim_core::MediaKeyCode::Reverse,
                    yvim_core::MediaKeyCode::Stop,
                    yvim_core::MediaKeyCode::FastForward,
                    yvim_core::MediaKeyCode::Rewind,
                    yvim_core::MediaKeyCode::NextTrack,
                    yvim_core::MediaKeyCode::PrevTrack,
                    yvim_core::MediaKeyCode::Record,
                    yvim_core::MediaKeyCode::LowerVolume,
                    yvim_core::MediaKeyCode::RaiseVolume,
                    yvim_core::MediaKeyCode::MuteVolume,
                ])
                .unwrap(),
            )
        },
        |g| {
            KeyCode::Modifier(
                *g.choose(&[
                    yvim_core::ModifierKeyCode::LeftShift,
                    yvim_core::ModifierKeyCode::LeftControl,
                    yvim_core::ModifierKeyCode::LeftAlt,
                    yvim_core::ModifierKeyCode::LeftSuper,
                    yvim_core::ModifierKeyCode::LeftHyper,
                    yvim_core::ModifierKeyCode::LeftMeta,
                    yvim_core::ModifierKeyCode::RightShift,
                    yvim_core::ModifierKeyCode::RightControl,
                    yvim_core::ModifierKeyCode::RightAlt,
                    yvim_core::ModifierKeyCode::RightSuper,
                    yvim_core::ModifierKeyCode::RightHyper,
                    yvim_core::ModifierKeyCode::RightMeta,
                    yvim_core::ModifierKeyCode::IsoLevel3Shift,
                    yvim_core::ModifierKeyCode::IsoLevel5Shift,
                ])
                .unwrap(),
            )
        },
    ];
    g.choose(VARIANTS).unwrap()(g)
}

fn arbitrary_mouse_button(g: &mut Gen) -> MouseButton {
    *g.choose(&[
        MouseButton::Left,
        MouseButton::Right,
        MouseButton::Middle,
        MouseButton::ScrollUp,
        MouseButton::ScrollDown,
        MouseButton::ScrollLeft,
        MouseButton::ScrollRight,
        MouseButton::Back,
        MouseButton::Forward,
    ])
    .unwrap()
}

fn arbitrary_lsp_message(g: &mut Gen) -> LspMessage {
    type F = fn(&mut Gen) -> LspMessage;
    const VARIANTS: &[F] = &[
        |g| {
            LspMessage::Request(
                u64::arbitrary(g),
                String::arbitrary(g),
                String::arbitrary(g),
            )
        },
        |g| {
            if bool::arbitrary(g) {
                LspMessage::Response(u64::arbitrary(g), Ok(String::arbitrary(g)))
            } else {
                LspMessage::Response(u64::arbitrary(g), Err(String::arbitrary(g)))
            }
        },
        |g| LspMessage::Notification(String::arbitrary(g), String::arbitrary(g)),
    ];
    g.choose(VARIANTS).unwrap()(g)
}

impl Arbitrary for TestKeyEvent {
    fn arbitrary(g: &mut Gen) -> Self {
        let code = arbitrary_key_code(g);
        let modifiers = arbitrary_key_modifiers(g);
        let kind = *g
            .choose(&[
                KeyEventKind::Press,
                KeyEventKind::Release,
                KeyEventKind::Repeat,
            ])
            .unwrap();
        TestKeyEvent(KeyEvent::new(code, modifiers, kind))
    }

    fn shrink(&self) -> Box<dyn Iterator<Item = Self>> {
        Box::new(std::iter::empty())
    }
}

impl Arbitrary for TestMouseEvent {
    fn arbitrary(g: &mut Gen) -> Self {
        let kind = *g
            .choose(&[
                MouseEventKind::Down,
                MouseEventKind::Up,
                MouseEventKind::Drag,
                MouseEventKind::ScrollUp,
                MouseEventKind::ScrollDown,
                MouseEventKind::Moved,
            ])
            .unwrap();
        let column = u16::arbitrary(g);
        let row = u16::arbitrary(g);
        let modifiers = arbitrary_key_modifiers(g);
        let button = if bool::arbitrary(g) {
            Some(arbitrary_mouse_button(g))
        } else {
            None
        };
        TestMouseEvent(MouseEvent::new(kind, column, row, modifiers, button))
    }

    fn shrink(&self) -> Box<dyn Iterator<Item = Self>> {
        Box::new(std::iter::empty())
    }
}

impl Arbitrary for TestInputEvent {
    fn arbitrary(g: &mut Gen) -> Self {
        type F = fn(&mut Gen) -> InputEvent;
        const VARIANTS: &[F] = &[
            |g| InputEvent::Key(TestKeyEvent::arbitrary(g).0),
            |g| InputEvent::Mouse(TestMouseEvent::arbitrary(g).0),
            |_| InputEvent::FocusGained,
            |_| InputEvent::FocusLost,
            |g| InputEvent::Paste(String::arbitrary(g)),
            |g| InputEvent::Resize {
                width: usize::arbitrary(g),
                height: usize::arbitrary(g),
            },
            |g| InputEvent::Unknown(Vec::<u8>::arbitrary(g)),
        ];
        TestInputEvent(g.choose(VARIANTS).unwrap()(g))
    }

    fn shrink(&self) -> Box<dyn Iterator<Item = Self>> {
        Box::new(std::iter::empty())
    }
}

impl Arbitrary for TestEvent {
    fn arbitrary(g: &mut Gen) -> Self {
        type F = fn(&mut Gen) -> Event;
        const VARIANTS: &[F] = &[
            |g| Event::Key(TestKeyEvent::arbitrary(g).0),
            |g| Event::Mouse(TestMouseEvent::arbitrary(g).0),
            |g| Event::Paste(String::arbitrary(g)),
            |_| Event::FocusGained,
            |_| Event::FocusLost,
            |g| Event::Resize {
                width: usize::arbitrary(g),
                height: usize::arbitrary(g),
            },
            |g| {
                Event::Signal(
                    *g.choose(&[
                        Signal::Winch,
                        Signal::Term,
                        Signal::Int,
                        Signal::Cont,
                        Signal::Tstp,
                        Signal::Hup,
                    ])
                    .unwrap(),
                )
            },
            |g| Event::Timer(TimerId(u64::arbitrary(g))),
            |g| Event::LspMessage(u64::arbitrary(g), arbitrary_lsp_message(g)),
            |g| Event::FileChanged(PathBuf::from(String::arbitrary(g))),
            |g| Event::ProcessOutput {
                id: u64::arbitrary(g),
                data: Vec::<u8>::arbitrary(g),
            },
            |g| Event::ProcessExit {
                id: u64::arbitrary(g),
                status: i32::arbitrary(g),
            },
            |g| Event::User(String::arbitrary(g)),
            |_| Event::Redraw,
            |_| Event::Idle,
        ];
        TestEvent(g.choose(VARIANTS).unwrap()(g))
    }

    fn shrink(&self) -> Box<dyn Iterator<Item = Self>> {
        Box::new(std::iter::empty())
    }
}

// =============================================================================
// Construction and handle tests
// =============================================================================

#[test]
fn new_creates_usable_loop() {
    let event_loop = EventLoop::new();
    assert!(!event_loop.take_redraw());

    let sender = event_loop.sender();
    sender.send(Event::Idle).unwrap();
    assert_eq!(event_loop.event_receiver.recv().unwrap(), Event::Idle);
}

#[test]
fn default_same_as_new() {
    let event_loop = EventLoop::default();
    let sender = event_loop.sender();
    assert!(sender.send(Event::Idle).is_ok());
}

#[test]
fn sender_clone_is_independent() {
    let event_loop = EventLoop::new();
    let sender = event_loop.sender();
    let clone = sender.clone();
    drop(sender);
    clone.send(Event::Idle).unwrap();
    assert_eq!(event_loop.event_receiver.recv().unwrap(), Event::Idle);
}

#[test]
fn redraw_handle_requests_redraw() {
    let event_loop = EventLoop::new();
    let handle = event_loop.redraw_handle();

    assert!(!event_loop.take_redraw());
    handle.request();
    assert!(event_loop.take_redraw());
    assert!(!event_loop.take_redraw());

    // The original loop and cloned handle share the same flag.
    let handle2 = handle.clone();
    handle2.request();
    assert!(event_loop.take_redraw());
}

#[test]
fn set_fps_does_not_panic_at_extremes() {
    let mut event_loop = EventLoop::new();
    event_loop.set_fps(0);
    event_loop.set_fps(1);
    event_loop.set_fps(60);
    event_loop.set_fps(u32::MAX);
}

// =============================================================================
// Timer tests
// =============================================================================

#[test]
fn timer_ids_are_unique_and_increasing() {
    let mut event_loop = EventLoop::new();
    let a = event_loop.schedule_timer(Duration::from_millis(1));
    let b = event_loop.schedule_interval(Duration::from_millis(2));
    let c = event_loop.schedule_timer(Duration::from_millis(3));

    assert!(a < b);
    assert!(b < c);
    assert_eq!(event_loop.next_timer_id, 4);
}

#[test]
fn zero_delay_timer_fires_immediately() {
    let mut event_loop = EventLoop::new();
    let id = event_loop.schedule_timer(Duration::ZERO);

    event_loop
        .run(|ev| {
            if ev == Event::Timer(id) {
                ControlFlow::Break(())
            } else {
                ControlFlow::Continue(())
            }
        })
        .unwrap();
}

#[test]
fn cancelled_timer_is_skipped() {
    let mut event_loop = EventLoop::new();
    let id = event_loop.schedule_timer(Duration::ZERO);
    event_loop.cancel_timer(id);

    let sender = event_loop.sender();
    sender.send(Event::User("stop".into())).unwrap();

    let mut saw_timer = false;
    event_loop
        .run(|ev| {
            if matches!(ev, Event::Timer(_)) {
                saw_timer = true;
            }
            if ev == Event::User("stop".into()) {
                ControlFlow::Break(())
            } else {
                ControlFlow::Continue(())
            }
        })
        .unwrap();

    assert!(!saw_timer);
}

#[test]
fn cancelled_interval_is_not_rescheduled() {
    let mut event_loop = EventLoop::new();
    let id = event_loop.schedule_interval(Duration::from_nanos(1));
    event_loop.cancel_timer(id);

    let sender = event_loop.sender();
    sender.send(Event::User("stop".into())).unwrap();

    let mut saw_timer = false;
    event_loop
        .run(|ev| {
            if matches!(ev, Event::Timer(_)) {
                saw_timer = true;
            }
            if ev == Event::User("stop".into()) {
                ControlFlow::Break(())
            } else {
                ControlFlow::Continue(())
            }
        })
        .unwrap();

    assert!(!saw_timer);
}

#[test]
fn interval_timer_fires_multiple_times() {
    let mut event_loop = EventLoop::new();
    let id = event_loop.schedule_interval(Duration::from_nanos(1));

    let mut count = 0;
    event_loop
        .run(|ev| {
            if ev == Event::Timer(id) {
                count += 1;
                if count == 5 {
                    return ControlFlow::Break(());
                }
            }
            ControlFlow::Continue(())
        })
        .unwrap();

    assert_eq!(count, 5);
}

#[test]
fn timer_heap_orders_by_deadline() {
    let mut event_loop = EventLoop::new();
    let slow = event_loop.schedule_timer(Duration::from_millis(100));
    let fast = event_loop.schedule_timer(Duration::from_millis(10));
    let mid = event_loop.schedule_timer(Duration::from_millis(50));

    let order = [
        event_loop.timer_heap.pop().unwrap().id,
        event_loop.timer_heap.pop().unwrap().id,
        event_loop.timer_heap.pop().unwrap().id,
    ];
    assert_eq!(order, [fast, mid, slow]);
    assert!(event_loop.timer_heap.is_empty());
}

#[test]
fn cancelling_timer_preserves_heap_order() {
    let mut event_loop = EventLoop::new();
    let first = event_loop.schedule_timer(Duration::from_millis(10));
    let second = event_loop.schedule_timer(Duration::from_millis(20));
    let third = event_loop.schedule_timer(Duration::from_millis(30));

    event_loop.cancel_timer(second);

    let mut ids = Vec::new();
    while let Some(timer) = event_loop.timer_heap.pop() {
        if !event_loop.cancelled_timers.contains(&timer.id) {
            ids.push(timer.id);
        }
    }
    assert_eq!(ids, vec![first, third]);
}

#[test]
fn large_delay_does_not_panic_and_stays_pending() {
    let mut event_loop = EventLoop::new();
    let id = event_loop.schedule_timer(Duration::MAX);

    let sender = event_loop.sender();
    sender.send(Event::User("stop".into())).unwrap();
    event_loop
        .run(|ev| {
            if ev == Event::User("stop".into()) {
                ControlFlow::Break(())
            } else {
                ControlFlow::Continue(())
            }
        })
        .unwrap();

    assert!(event_loop.timer_heap.iter().any(|t| t.id == id));
}

#[test]
fn zero_interval_is_clamped_to_avoid_spin() {
    // A zero interval used to cause an infinite reschedule loop. The production
    // code now clamps it to a positive minimum.
    let mut event_loop = EventLoop::new();
    let id = event_loop.schedule_interval(Duration::ZERO);

    let mut count = 0;
    event_loop
        .run(|ev| {
            if ev == Event::Timer(id) {
                count += 1;
                if count == 3 {
                    return ControlFlow::Break(());
                }
            }
            ControlFlow::Continue(())
        })
        .unwrap();

    assert_eq!(count, 3);
}

// =============================================================================
// Event passing and injector tests
// =============================================================================

#[test]
fn event_injector_delivers_events() {
    let event_loop = EventLoop::new();
    let injector = EventInjector::new(event_loop.sender());

    injector.resize(80, 24);
    injector.redraw();
    injector.file_changed(PathBuf::from("/tmp/file.txt"));
    injector.lsp_message(7, LspMessage::Response(42, Ok("result".into())));
    injector.send(Event::User("custom".into()));

    assert_eq!(
        event_loop.event_receiver.recv().unwrap(),
        Event::Resize {
            width: 80,
            height: 24
        }
    );
    assert_eq!(event_loop.event_receiver.recv().unwrap(), Event::Redraw);
    assert_eq!(
        event_loop.event_receiver.recv().unwrap(),
        Event::FileChanged(PathBuf::from("/tmp/file.txt"))
    );
    assert_eq!(
        event_loop.event_receiver.recv().unwrap(),
        Event::LspMessage(7, LspMessage::Response(42, Ok("result".into())))
    );
    assert_eq!(
        event_loop.event_receiver.recv().unwrap(),
        Event::User("custom".into())
    );
}

#[test]
fn run_delivers_injected_events_in_order() {
    let mut event_loop = EventLoop::new();
    let sender = event_loop.sender();
    sender.send(Event::User("a".into())).unwrap();
    sender.send(Event::User("b".into())).unwrap();
    sender.send(Event::User("stop".into())).unwrap();

    let mut seen = Vec::new();
    event_loop
        .run(|ev| {
            seen.push(ev.clone());
            if ev == Event::User("stop".into()) {
                ControlFlow::Break(())
            } else {
                ControlFlow::Continue(())
            }
        })
        .unwrap();

    assert_eq!(
        seen,
        vec![
            Event::User("a".into()),
            Event::User("b".into()),
            Event::User("stop".into()),
        ]
    );
}

// =============================================================================
// Terminal event conversion tests
// =============================================================================

#[test]
fn convert_terminal_event_maps_known_variants() {
    let key = KeyEvent::new(
        KeyCode::Char('x'),
        KeyModifiers::CONTROL,
        KeyEventKind::Press,
    );
    assert_eq!(
        convert_terminal_event(InputEvent::Key(key)),
        Some(Event::Key(key))
    );

    let mouse = MouseEvent::new(
        MouseEventKind::Down,
        10,
        20,
        KeyModifiers::SHIFT,
        Some(MouseButton::Left),
    );
    assert_eq!(
        convert_terminal_event(InputEvent::Mouse(mouse)),
        Some(Event::Mouse(mouse))
    );

    assert_eq!(
        convert_terminal_event(InputEvent::Paste("hello".into())),
        Some(Event::Paste("hello".into()))
    );
    assert_eq!(
        convert_terminal_event(InputEvent::FocusGained),
        Some(Event::FocusGained)
    );
    assert_eq!(
        convert_terminal_event(InputEvent::FocusLost),
        Some(Event::FocusLost)
    );
    assert_eq!(
        convert_terminal_event(InputEvent::Resize {
            width: 100,
            height: 50
        }),
        Some(Event::Resize {
            width: 100,
            height: 50
        })
    );
}

#[test]
fn convert_terminal_event_unknown_returns_none() {
    assert_eq!(
        convert_terminal_event(InputEvent::Unknown(vec![0x1b, 0x5b, 0x7a])),
        None
    );
}

// =============================================================================
// Run-loop integration tests
// =============================================================================

#[test]
fn run_generates_idle_event_when_quiet() {
    let mut event_loop = EventLoop::new();
    let (tx, rx) = mpsc::channel();

    let handle = thread::spawn(move || {
        event_loop
            .run(|ev| {
                tx.send(ev.clone()).ok();
                if ev == Event::Idle {
                    ControlFlow::Break(())
                } else {
                    ControlFlow::Continue(())
                }
            })
            .unwrap();
    });

    let ev = rx
        .recv_timeout(Duration::from_millis(200))
        .expect("expected Idle event");
    assert_eq!(ev, Event::Idle);
    handle.join().unwrap();
}

#[test]
fn run_emits_redraw_when_frame_interval_elapsed() {
    let mut event_loop = EventLoop::new();
    event_loop.set_fps(1_000); // ~1 ms frame interval
    event_loop.request_redraw();
    thread::sleep(Duration::from_millis(5));

    event_loop
        .run(|ev| {
            if ev == Event::Redraw {
                ControlFlow::Break(())
            } else {
                ControlFlow::Continue(())
            }
        })
        .unwrap();
}

#[test]
fn run_holds_back_redraw_until_frame_interval_elapses() {
    let mut event_loop = EventLoop::new();
    event_loop.set_fps(1_000);
    event_loop.request_redraw();

    let sender = event_loop.sender();
    let (tx, rx) = mpsc::channel();

    let handle = thread::spawn(move || {
        let mut seen = Vec::new();
        event_loop
            .run(|ev| {
                seen.push(ev.clone());
                if ev == Event::User("stop".into()) {
                    ControlFlow::Break(())
                } else {
                    ControlFlow::Continue(())
                }
            })
            .unwrap();
        tx.send(seen).ok();
    });

    // Send stop before the 1 ms frame interval has elapsed.
    thread::sleep(Duration::from_micros(100));
    sender.send(Event::User("stop".into())).unwrap();

    let seen = rx.recv_timeout(Duration::from_millis(200)).unwrap();
    handle.join().unwrap();

    assert!(!seen.contains(&Event::Redraw));
    assert!(seen.contains(&Event::User("stop".into())));
}

// =============================================================================
// Property tests
// =============================================================================

#[test]
fn prop_send_receive_roundtrip() {
    fn prop(events: Vec<TestEvent>) -> bool {
        let event_loop = EventLoop::new();
        let sender = event_loop.sender();
        for expected in &events {
            sender.send(expected.0.clone()).unwrap();
        }
        for expected in &events {
            let actual = event_loop.event_receiver.recv().unwrap();
            if actual != expected.0 {
                return false;
            }
        }
        true
    }
    quickcheck::quickcheck(prop as fn(Vec<TestEvent>) -> bool);
}

#[test]
fn prop_event_clone_equals_original() {
    fn prop(event: TestEvent) -> bool {
        event.0.clone() == event.0
    }
    quickcheck::quickcheck(prop as fn(TestEvent) -> bool);
}

#[test]
fn prop_convert_terminal_event_preserves_known_variants() {
    fn prop(input: TestInputEvent) -> bool {
        match &input.0 {
            InputEvent::Unknown(_) => convert_terminal_event(input.0).is_none(),
            other => {
                let expected = match other {
                    InputEvent::Key(k) => Event::Key(*k),
                    InputEvent::Mouse(m) => Event::Mouse(*m),
                    InputEvent::Paste(s) => Event::Paste(s.clone()),
                    InputEvent::FocusGained => Event::FocusGained,
                    InputEvent::FocusLost => Event::FocusLost,
                    InputEvent::Resize { width, height } => Event::Resize {
                        width: *width,
                        height: *height,
                    },
                    InputEvent::Unknown(_) => unreachable!(),
                };
                convert_terminal_event(input.0) == Some(expected)
            }
        }
    }
    quickcheck::quickcheck(prop as fn(TestInputEvent) -> bool);
}

#[test]
fn prop_timer_ids_strictly_increase() {
    fn prop(durations: Vec<u64>) -> bool {
        let mut event_loop = EventLoop::new();
        let mut ids = Vec::with_capacity(durations.len());
        for nanos in durations {
            let id = event_loop.schedule_timer(Duration::from_nanos(nanos));
            if ids.last().map_or(false, |last| *last >= id) {
                return false;
            }
            ids.push(id);
        }
        true
    }
    quickcheck::quickcheck(prop as fn(Vec<u64>) -> bool);
}
