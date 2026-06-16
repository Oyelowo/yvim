//! SGR mouse event parsing.
//!
//! Sequences have the form `ESC [ < Cb ; Cx ; Cy M` (press) or `... m`
//! (release). Coordinates are one-based and are converted to zero-based
//! column/row values.

use std::io;

use yvim_core::{KeyModifiers, MouseButton, MouseEvent, MouseEventKind};

use crate::events::InputEvent;

/// Parse an SGR-encoded mouse sequence.
///
/// `buf` is the content after `ESC [`, beginning with `<`. Returns the parsed
/// event and the number of bytes consumed from `buf`.
pub(crate) fn parse_mouse(buf: &[u8]) -> io::Result<Option<(InputEvent, usize)>> {
    let end = buf
        .iter()
        .position(|&b| b == b'M' || b == b'm')
        .unwrap_or(0);
    if end == 0 || end >= buf.len() {
        return Ok(None);
    }

    let seq = &buf[..=end];
    let payload = String::from_utf8_lossy(seq);
    let inner = &payload[1..payload.len() - 1];
    let parts: Vec<&str> = inner.split(';').collect();
    if parts.len() < 3 {
        return Ok(Some((InputEvent::Unknown(seq.to_vec()), end + 1)));
    }

    let cb = parse_u16(parts[0]).unwrap_or(0);
    let cx = parse_u16(parts[1]).unwrap_or(0);
    let cy = parse_u16(parts[2]).unwrap_or(0);
    let pressed = seq[end] == b'M';

    let button_bits = cb & 0b11;
    let is_scroll = cb & 64 != 0;
    let is_motion = cb & 32 != 0;

    let button = if is_scroll || (is_motion && button_bits == 0b11) {
        None
    } else {
        match button_bits {
            0 => Some(MouseButton::Left),
            1 => Some(MouseButton::Middle),
            2 => Some(MouseButton::Right),
            _ => None,
        }
    };

    let kind = if is_scroll {
        if cb & 1 != 0 {
            MouseEventKind::ScrollDown
        } else {
            MouseEventKind::ScrollUp
        }
    } else if is_motion && button_bits == 0b11 {
        MouseEventKind::Moved
    } else if is_motion {
        MouseEventKind::Drag
    } else if pressed {
        MouseEventKind::Down
    } else {
        MouseEventKind::Up
    };

    let modifiers = decode_mouse_modifiers(cb);

    Ok(Some((
        InputEvent::Mouse(MouseEvent {
            kind,
            column: cx.saturating_sub(1),
            row: cy.saturating_sub(1),
            modifiers,
            button,
        }),
        end + 1,
    )))
}

fn parse_u16(s: &str) -> Option<u16> {
    s.parse::<u16>().ok()
}

fn decode_mouse_modifiers(cb: u16) -> KeyModifiers {
    let mut modifiers = KeyModifiers::NONE;
    if cb & 4 != 0 {
        modifiers |= KeyModifiers::SHIFT;
    }
    if cb & 8 != 0 {
        modifiers |= KeyModifiers::ALT;
    }
    if cb & 16 != 0 {
        modifiers |= KeyModifiers::CONTROL;
    }
    modifiers
}
