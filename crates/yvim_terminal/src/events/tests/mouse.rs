//! Mouse event parsing tests.

use yvim_core::{KeyModifiers, MouseButton, MouseEventKind};

use super::*;

#[test]
fn test_parse_mouse_left_down() {
    assert_eq!(
        parse_one(b"\x1b[<0;10;20M"),
        mouse(
            MouseEventKind::Down,
            9,
            19,
            KeyModifiers::NONE,
            Some(MouseButton::Left)
        )
    );
}

#[test]
fn test_parse_mouse_left_up() {
    assert_eq!(
        parse_one(b"\x1b[<0;10;20m"),
        mouse(
            MouseEventKind::Up,
            9,
            19,
            KeyModifiers::NONE,
            Some(MouseButton::Left)
        )
    );
}

#[test]
fn test_parse_mouse_right_down() {
    assert_eq!(
        parse_one(b"\x1b[<2;5;5M"),
        mouse(
            MouseEventKind::Down,
            4,
            4,
            KeyModifiers::NONE,
            Some(MouseButton::Right)
        )
    );
}

#[test]
fn test_parse_mouse_middle_down() {
    assert_eq!(
        parse_one(b"\x1b[<1;3;3M"),
        mouse(
            MouseEventKind::Down,
            2,
            2,
            KeyModifiers::NONE,
            Some(MouseButton::Middle)
        )
    );
}

#[test]
fn test_parse_mouse_scroll_up() {
    assert_eq!(
        parse_one(b"\x1b[<64;1;1M"),
        mouse(MouseEventKind::ScrollUp, 0, 0, KeyModifiers::NONE, None)
    );
}

#[test]
fn test_parse_mouse_scroll_down() {
    assert_eq!(
        parse_one(b"\x1b[<65;1;1M"),
        mouse(MouseEventKind::ScrollDown, 0, 0, KeyModifiers::NONE, None)
    );
}

#[test]
fn test_parse_mouse_with_modifiers() {
    // Shift + left click: cb = 4 (0 | 4)
    assert_eq!(
        parse_one(b"\x1b[<4;1;1M"),
        mouse(
            MouseEventKind::Down,
            0,
            0,
            KeyModifiers::SHIFT,
            Some(MouseButton::Left)
        )
    );
}

#[test]
fn test_parse_mouse_scroll_with_modifiers() {
    // Shift + scroll up: cb = 64 | 4 = 68
    assert_eq!(
        parse_one(b"\x1b[<68;1;1M"),
        mouse(MouseEventKind::ScrollUp, 0, 0, KeyModifiers::SHIFT, None)
    );
}

#[test]
fn test_parse_mouse_drag() {
    // Motion bit (32) + left button (0) => drag
    assert_eq!(
        parse_one(b"\x1b[<32;5;5M"),
        mouse(
            MouseEventKind::Drag,
            4,
            4,
            KeyModifiers::NONE,
            Some(MouseButton::Left)
        )
    );
}

#[test]
fn test_parse_mouse_moved() {
    // Motion bit (32) + button bits 0b11 => no button, moved
    assert_eq!(
        parse_one(b"\x1b[<35;5;5M"),
        mouse(MouseEventKind::Moved, 4, 4, KeyModifiers::NONE, None)
    );
}

#[test]
fn test_parse_mouse_too_short() {
    // Too short to be a valid SGR mouse sequence — the terminator is present
    // but the payload is malformed, so it is reported as unknown.
    assert_eq!(
        parse_one(b"\x1b[<0;1M"),
        Some(ParseResult::Event(InputEvent::Unknown(b"<0;1M".to_vec())))
    );
}

#[test]
fn test_parse_mouse_coordinate_zero() {
    assert_eq!(
        parse_one(b"\x1b[<0;0;0M"),
        mouse(
            MouseEventKind::Down,
            0,
            0,
            KeyModifiers::NONE,
            Some(MouseButton::Left)
        )
    );
}

#[test]
fn test_parse_mouse_large_coordinates() {
    assert_eq!(
        parse_one(b"\x1b[<0;65535;65535M"),
        mouse(
            MouseEventKind::Down,
            65534,
            65534,
            KeyModifiers::NONE,
            Some(MouseButton::Left)
        )
    );
}

#[test]
fn test_parse_mouse_malformed_payload() {
    // Non-numeric coordinates fall back to 0 instead of blocking the buffer.
    assert_eq!(
        parse_one(b"\x1b[<0;foo;barM"),
        mouse(
            MouseEventKind::Down,
            0,
            0,
            KeyModifiers::NONE,
            Some(MouseButton::Left)
        )
    );
}

#[test]
fn test_parse_mouse_drag_with_modifiers() {
    // Motion bit (32) + left button (0) + control (16) => ctrl-drag
    assert_eq!(
        parse_one(b"\x1b[<48;1;1M"),
        mouse(
            MouseEventKind::Drag,
            0,
            0,
            KeyModifiers::CONTROL,
            Some(MouseButton::Left)
        )
    );
}

#[test]
fn test_parse_mouse_moved_with_modifiers() {
    // Motion bit (32) + no button (3) + shift (4) => shift-moved
    assert_eq!(
        parse_one(b"\x1b[<39;1;1M"),
        mouse(MouseEventKind::Moved, 0, 0, KeyModifiers::SHIFT, None)
    );
}

#[test]
fn test_parse_mouse_scroll_with_alt_modifier() {
    // Scroll up (64) + alt (8)
    assert_eq!(
        parse_one(b"\x1b[<72;5;5M"),
        mouse(MouseEventKind::ScrollUp, 4, 4, KeyModifiers::ALT, None)
    );
}
