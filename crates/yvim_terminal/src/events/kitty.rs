//! Kitty keyboard protocol parsing.
//!
//! Reference: <https://sw.kovidgoyal.net/kitty/keyboard-protocol/>
//!
//! Kitty reports keys as `CSI code ; modifiers ; event u`. The modifier value
//! is the raw modifier bitmask plus one; event values are 1 = press,
//! 2 = repeat, 3 = release.

use yvim_core::{KeyCode, KeyEventKind, KeyModifiers, MediaKeyCode, ModifierKeyCode};

/// Decode a raw Kitty modifier bit field (after subtracting the protocol's
/// mandatory `+1`).
pub(crate) fn decode_kitty_modifiers(raw: u16) -> KeyModifiers {
    let mut modifiers = KeyModifiers::NONE;
    if raw & 0b1 != 0 {
        modifiers |= KeyModifiers::SHIFT;
    }
    if raw & 0b10 != 0 {
        modifiers |= KeyModifiers::ALT;
    }
    if raw & 0b100 != 0 {
        modifiers |= KeyModifiers::CONTROL;
    }
    if raw & 0b1000 != 0 {
        modifiers |= KeyModifiers::SUPER;
    }
    if raw & 0b10000 != 0 {
        modifiers |= KeyModifiers::HYPER;
    }
    if raw & 0b100000 != 0 {
        modifiers |= KeyModifiers::META;
    }
    modifiers
}

/// Parse the payload of a `CSI ... u` key event.
///
/// `params` is the list of numeric CSI parameters already parsed by the
/// caller. Returns `None` when the sequence does not contain a key code.
pub(crate) fn parse_kitty_key(params: &[u16]) -> Option<(KeyCode, KeyModifiers, KeyEventKind)> {
    let codepoint = *params.first()?;

    let mod_value = params.get(1).copied().unwrap_or(1);
    let modifiers = decode_kitty_modifiers(mod_value.saturating_sub(1));

    let event_value = params.get(2).copied().unwrap_or(1);
    let kind = match event_value {
        1 => KeyEventKind::Press,
        2 => KeyEventKind::Repeat,
        3 => KeyEventKind::Release,
        _ => KeyEventKind::Press,
    };

    let code = kitty_codepoint_to_keycode(codepoint);
    Some((code, modifiers, kind))
}

fn kitty_codepoint_to_keycode(codepoint: u16) -> KeyCode {
    match codepoint {
        0 => KeyCode::Null,
        8 | 127 => KeyCode::Backspace,
        9 => KeyCode::Tab,
        10 | 13 => KeyCode::Enter,
        27 => KeyCode::Escape,
        32 => KeyCode::Char(' '),
        57358 => KeyCode::CapsLock,
        57359 => KeyCode::ScrollLock,
        57360 => KeyCode::NumLock,
        57361 => KeyCode::PrintScreen,
        57362 => KeyCode::Pause,
        57363 => KeyCode::Menu,
        n @ 57376..=57398 => KeyCode::F((n - 57363) as u8),
        n @ 57428..=57440 => KeyCode::Media(media_keycode(n)),
        n @ 57441..=57454 => KeyCode::Modifier(modifier_keycode(n)),
        _ => std::char::from_u32(codepoint as u32)
            .map(KeyCode::Char)
            .unwrap_or(KeyCode::Char('?')),
    }
}

fn media_keycode(n: u16) -> MediaKeyCode {
    match n {
        57428 => MediaKeyCode::Play,
        57429 => MediaKeyCode::Pause,
        57430 => MediaKeyCode::PlayPause,
        57431 => MediaKeyCode::Reverse,
        57432 => MediaKeyCode::Stop,
        57433 => MediaKeyCode::FastForward,
        57434 => MediaKeyCode::Rewind,
        57435 => MediaKeyCode::NextTrack,
        57436 => MediaKeyCode::PrevTrack,
        57437 => MediaKeyCode::Record,
        57438 => MediaKeyCode::LowerVolume,
        57439 => MediaKeyCode::RaiseVolume,
        _ => MediaKeyCode::MuteVolume,
    }
}

fn modifier_keycode(n: u16) -> ModifierKeyCode {
    match n {
        57441 => ModifierKeyCode::LeftShift,
        57442 => ModifierKeyCode::LeftControl,
        57443 => ModifierKeyCode::LeftAlt,
        57444 => ModifierKeyCode::LeftSuper,
        57445 => ModifierKeyCode::LeftHyper,
        57446 => ModifierKeyCode::LeftMeta,
        57447 => ModifierKeyCode::RightShift,
        57448 => ModifierKeyCode::RightControl,
        57449 => ModifierKeyCode::RightAlt,
        57450 => ModifierKeyCode::RightSuper,
        57451 => ModifierKeyCode::RightHyper,
        57452 => ModifierKeyCode::RightMeta,
        57453 => ModifierKeyCode::IsoLevel3Shift,
        _ => ModifierKeyCode::IsoLevel5Shift,
    }
}
