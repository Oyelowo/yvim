//! Input event types (keyboard and mouse).

use bitflags::bitflags;
use serde::{Deserialize, Serialize};

/// Media keys available on some keyboards.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum MediaKeyCode {
    /// Play media.
    Play,
    /// Pause media.
    Pause,
    /// Toggle play/pause.
    PlayPause,
    /// Reverse playback.
    Reverse,
    /// Stop media.
    Stop,
    /// Fast-forward.
    FastForward,
    /// Rewind.
    Rewind,
    /// Next track.
    NextTrack,
    /// Previous track.
    PrevTrack,
    /// Record.
    Record,
    /// Lower volume.
    LowerVolume,
    /// Raise volume.
    RaiseVolume,
    /// Mute volume.
    MuteVolume,
}

/// Modifier-only key codes.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum ModifierKeyCode {
    /// Left Shift.
    LeftShift,
    /// Left Control.
    LeftControl,
    /// Left Alt / Option.
    LeftAlt,
    /// Left Super / Command / Windows.
    LeftSuper,
    /// Left Hyper.
    LeftHyper,
    /// Left Meta.
    LeftMeta,
    /// Right Shift.
    RightShift,
    /// Right Control.
    RightControl,
    /// Right Alt / Option.
    RightAlt,
    /// Right Super / Command / Windows.
    RightSuper,
    /// Right Hyper.
    RightHyper,
    /// Right Meta.
    RightMeta,
    /// ISO Level 3 Shift (AltGr).
    IsoLevel3Shift,
    /// ISO Level 5 Shift.
    IsoLevel5Shift,
}

/// Representation of a single key.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum KeyCode {
    /// A printable character.
    Char(char),
    /// Function key (F1–F24).
    F(u8),
    /// Backspace.
    Backspace,
    /// Enter / Return.
    Enter,
    /// Left arrow.
    Left,
    /// Right arrow.
    Right,
    /// Up arrow.
    Up,
    /// Down arrow.
    Down,
    /// Home.
    Home,
    /// End.
    End,
    /// Page up.
    PageUp,
    /// Page down.
    PageDown,
    /// Tab.
    Tab,
    /// Back-tab (Shift+Tab).
    BackTab,
    /// Delete.
    Delete,
    /// Insert.
    Insert,
    /// Escape.
    Escape,
    /// Null (Ctrl+Space or Ctrl+@).
    Null,
    /// Caps Lock.
    CapsLock,
    /// Scroll Lock.
    ScrollLock,
    /// Num Lock.
    NumLock,
    /// Print Screen.
    PrintScreen,
    /// Pause / Break.
    Pause,
    /// Context menu.
    Menu,
    /// Keypad begin (5 with NumLock off on some keypads).
    KeypadBegin,
    /// Media key.
    Media(MediaKeyCode),
    /// Standalone modifier key.
    Modifier(ModifierKeyCode),
}

bitflags! {
    /// Modifier keys held during a key or mouse event.
    #[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, Serialize, Deserialize)]
    #[serde(transparent)]
    pub struct KeyModifiers: u8 {
        /// No modifiers.
        const NONE = 0;
        /// Shift.
        const SHIFT = 1 << 0;
        /// Control.
        const CONTROL = 1 << 1;
        /// Alt / Option.
        const ALT = 1 << 2;
        /// Super / Command / Windows.
        const SUPER = 1 << 3;
        /// Hyper.
        const HYPER = 1 << 4;
        /// Meta.
        const META = 1 << 5;
    }
}

/// The kind of key event.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum KeyEventKind {
    /// Key was pressed.
    Press,
    /// Key was released.
    Release,
    /// Key is being held and repeating.
    Repeat,
}

/// A keyboard event.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct KeyEvent {
    /// The key that was actuated.
    pub code: KeyCode,
    /// Modifiers held.
    pub modifiers: KeyModifiers,
    /// Press / Release / Repeat.
    pub kind: KeyEventKind,
}

impl KeyEvent {
    /// Create a new key event.
    #[must_use]
    pub const fn new(code: KeyCode, modifiers: KeyModifiers, kind: KeyEventKind) -> Self {
        Self {
            code,
            modifiers,
            kind,
        }
    }
}

/// Mouse button identifiers.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum MouseButton {
    /// Left mouse button.
    Left,
    /// Right mouse button.
    Right,
    /// Middle mouse button.
    Middle,
    /// Scroll wheel up.
    ScrollUp,
    /// Scroll wheel down.
    ScrollDown,
    /// Scroll wheel left.
    ScrollLeft,
    /// Scroll wheel right.
    ScrollRight,
    /// Back button (side button).
    Back,
    /// Forward button (side button).
    Forward,
}

/// The kind of mouse event.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum MouseEventKind {
    /// Button pressed.
    Down,
    /// Button released.
    Up,
    /// Mouse moved while button is held.
    Drag,
    /// Scroll wheel up.
    ScrollUp,
    /// Scroll wheel down.
    ScrollDown,
    /// Mouse moved without any button held.
    Moved,
}

/// A mouse event.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct MouseEvent {
    /// Kind of event.
    pub kind: MouseEventKind,
    /// Column in the grid (zero-based).
    pub column: u16,
    /// Row in the grid (zero-based).
    pub row: u16,
    /// Modifiers held.
    pub modifiers: KeyModifiers,
    /// Button involved (if any).
    pub button: Option<MouseButton>,
}

impl MouseEvent {
    /// Create a new mouse event.
    #[must_use]
    pub const fn new(
        kind: MouseEventKind,
        column: u16,
        row: u16,
        modifiers: KeyModifiers,
        button: Option<MouseButton>,
    ) -> Self {
        Self {
            kind,
            column,
            row,
            modifiers,
            button,
        }
    }
}
