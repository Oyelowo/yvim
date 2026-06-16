//! SS3 (Single Shift 3) input parsing.
//!
//! Sequences of the form `ESC O X` are used by some terminals for cursor,
//! editing, and function keys.

use yvim_core::KeyCode;

/// Map an SS3 final byte to its [`KeyCode`].
///
/// Returns `None` when the byte is not a recognized SS3 key.
pub(crate) fn key_code_for_ss3(byte: u8) -> Option<KeyCode> {
    match byte {
        b'A' => Some(KeyCode::Up),
        b'B' => Some(KeyCode::Down),
        b'C' => Some(KeyCode::Right),
        b'D' => Some(KeyCode::Left),
        b'F' => Some(KeyCode::End),
        b'H' => Some(KeyCode::Home),
        b'P' => Some(KeyCode::F(1)),
        b'Q' => Some(KeyCode::F(2)),
        b'R' => Some(KeyCode::F(3)),
        b'S' => Some(KeyCode::F(4)),
        _ => None,
    }
}
