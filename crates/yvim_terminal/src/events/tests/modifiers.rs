//! Modifier, protocol, and marker tests.

use yvim_core::{KeyCode, KeyEventKind, KeyModifiers, MediaKeyCode, ModifierKeyCode};

use super::*;

#[test]
fn test_parse_csi_arrows_with_modifiers() {
    assert_eq!(
        parse_one(b"\x1b[1;5A"),
        key(KeyCode::Up, KeyModifiers::CONTROL)
    );
    assert_eq!(
        parse_one(b"\x1b[1;2B"),
        key(KeyCode::Down, KeyModifiers::SHIFT)
    );
    assert_eq!(
        parse_one(b"\x1b[1;3C"),
        key(KeyCode::Right, KeyModifiers::ALT)
    );
    assert_eq!(
        parse_one(b"\x1b[1;7D"),
        key(KeyCode::Left, KeyModifiers::ALT | KeyModifiers::CONTROL)
    );
}

#[test]
fn test_parse_csi_tilde_with_modifiers() {
    assert_eq!(
        parse_one(b"\x1b[3;5~"),
        key(KeyCode::Delete, KeyModifiers::CONTROL)
    );
    assert_eq!(
        parse_one(b"\x1b[11;2~"),
        key(KeyCode::F(1), KeyModifiers::SHIFT)
    );
}

#[test]
fn test_parse_kitty_keyboard() {
    // Kitty modifier values are raw bitmask + 1.
    // Ctrl+C: actual ctrl=4 -> sent 5.
    assert_eq!(
        parse_one(b"\x1b[99;5u"),
        key(KeyCode::Char('c'), KeyModifiers::CONTROL)
    );
    // Ctrl+Shift+C: actual ctrl|shift=5 -> sent 6.
    assert_eq!(
        parse_one(b"\x1b[99;6u"),
        key(
            KeyCode::Char('c'),
            KeyModifiers::CONTROL | KeyModifiers::SHIFT
        )
    );
    // Alt+A: actual alt=2 -> sent 3.
    assert_eq!(
        parse_one(b"\x1b[65;3u"),
        key(KeyCode::Char('A'), KeyModifiers::ALT)
    );
}

#[test]
fn test_parse_kitty_keyboard_no_mods() {
    assert_eq!(
        parse_one(b"\x1b[97u"),
        key(KeyCode::Char('a'), KeyModifiers::NONE)
    );
}

#[test]
fn test_parse_kitty_keyboard_event_types() {
    assert_eq!(
        parse_one(b"\x1b[97;1;3u"),
        key_kind(
            KeyCode::Char('a'),
            KeyModifiers::NONE,
            KeyEventKind::Release
        )
    );
    assert_eq!(
        parse_one(b"\x1b[97;1;2u"),
        key_kind(KeyCode::Char('a'), KeyModifiers::NONE, KeyEventKind::Repeat)
    );
}

#[test]
fn test_parse_kitty_special_keys() {
    assert_eq!(
        parse_one(b"\x1b[57358u"),
        key(KeyCode::CapsLock, KeyModifiers::NONE)
    );
    assert_eq!(
        parse_one(b"\x1b[57376u"),
        key(KeyCode::F(13), KeyModifiers::NONE)
    );
    assert_eq!(
        parse_one(b"\x1b[57442u"),
        key(
            KeyCode::Modifier(ModifierKeyCode::LeftControl),
            KeyModifiers::NONE
        )
    );
    assert_eq!(
        parse_one(b"\x1b[57430u"),
        key(KeyCode::Media(MediaKeyCode::PlayPause), KeyModifiers::NONE)
    );
}

#[test]
fn test_parse_modify_other_keys() {
    assert_eq!(
        parse_one(b"\x1b[27;5;13~"),
        key(KeyCode::Enter, KeyModifiers::CONTROL)
    );
    assert_eq!(
        parse_one(b"\x1b[27;2;9~"),
        key(KeyCode::Tab, KeyModifiers::SHIFT)
    );
}

#[test]
fn test_parse_alt_key() {
    assert_eq!(
        parse_one(b"\x1bX"),
        key(KeyCode::Char('X'), KeyModifiers::ALT)
    );
    assert_eq!(
        parse_one(b"\x1b\x01"),
        key(
            KeyCode::Char('A'),
            KeyModifiers::ALT | KeyModifiers::CONTROL
        )
    );
}

#[test]
fn test_parse_double_escape() {
    assert_eq!(
        parse_one(b"\x1b\x1b"),
        key(KeyCode::Escape, KeyModifiers::NONE)
    );
}

#[test]
fn test_parse_focus_events() {
    assert_eq!(
        parse_one(b"\x1b[I"),
        Some(ParseResult::Event(InputEvent::FocusGained))
    );
    assert_eq!(
        parse_one(b"\x1b[O"),
        Some(ParseResult::Event(InputEvent::FocusLost))
    );
}

#[test]
fn test_parse_focus_events_consumed_bytes() {
    assert_eq!(
        parse_consumed(b"\x1b[I"),
        Some((ParseResult::Event(InputEvent::FocusGained), 3))
    );
    assert_eq!(
        parse_consumed(b"\x1b[O"),
        Some((ParseResult::Event(InputEvent::FocusLost), 3))
    );
}

#[test]
fn test_parse_paste_start() {
    assert_eq!(parse_one(b"\x1b[200~"), Some(ParseResult::PasteStart));
}

#[test]
fn test_parse_paste_start_consumes_only_marker() {
    // A real paste may include the start marker and content in one read.
    let buf = b"\x1b[200~hello";
    assert_eq!(parse_consumed(buf), Some((ParseResult::PasteStart, 6)));
}

#[test]
fn test_parse_paste_end_consumed() {
    // Leaked end marker is consumed so it does not block the buffer.
    assert_eq!(
        parse_consumed(b"\x1b[201~"),
        Some((ParseResult::Event(InputEvent::Unknown(b"201~".to_vec())), 6))
    );
}

#[test]
fn test_parse_kitty_all_modifiers() {
    // raw = shift|alt|ctrl|super|hyper|meta = 0b111111 = 63, sent value = 64.
    assert_eq!(
        parse_one(b"\x1b[97;64u"),
        key(
            KeyCode::Char('a'),
            KeyModifiers::SHIFT
                | KeyModifiers::ALT
                | KeyModifiers::CONTROL
                | KeyModifiers::SUPER
                | KeyModifiers::HYPER
                | KeyModifiers::META
        )
    );
}

#[test]
fn test_parse_kitty_event_type_defaults_to_press() {
    // Event value 4 is undefined, so the parser falls back to Press.
    assert_eq!(
        parse_one(b"\x1b[97;1;4u"),
        key(KeyCode::Char('a'), KeyModifiers::NONE)
    );
}

#[test]
fn test_parse_csi_modifier_value_zero() {
    // A modifier parameter of 0 is treated the same as the default (1): no
    // modifiers, because unsigned saturating_sub clamps at zero.
    assert_eq!(
        parse_one(b"\x1b[1;0A"),
        key(KeyCode::Up, KeyModifiers::NONE)
    );
}

#[test]
fn test_parse_modify_other_keys_space() {
    assert_eq!(
        parse_one(b"\x1b[27;5;32~"),
        key(KeyCode::Char(' '), KeyModifiers::CONTROL)
    );
}

#[test]
fn test_parse_unknown_csi_with_params() {
    assert_eq!(
        parse_one(b"\x1b[1;2x"),
        Some(ParseResult::Event(InputEvent::Unknown(b"1;2x".to_vec())))
    );
}

#[test]
fn test_parse_alt_backspace() {
    assert_eq!(
        parse_one(b"\x1b\x7f"),
        key(KeyCode::Backspace, KeyModifiers::ALT)
    );
}

#[test]
fn test_parse_alt_enter() {
    assert_eq!(
        parse_one(b"\x1b\r"),
        key(
            KeyCode::Char('M'),
            KeyModifiers::ALT | KeyModifiers::CONTROL
        )
    );
}

#[test]
fn test_parse_double_escape_consumed() {
    assert_eq!(
        parse_consumed(b"\x1b\x1b"),
        Some((key(KeyCode::Escape, KeyModifiers::NONE).unwrap(), 2))
    );
}
