//! Unit tests for ANSI input event parsing.

mod edge_cases;
mod keys;
mod modifiers;
mod mouse;
mod property;

use yvim_core::{
    KeyCode, KeyEvent, KeyEventKind, KeyModifiers, MouseButton, MouseEvent, MouseEventKind,
};

use crate::events::{InputEvent, ParseResult};

fn parse_one(buf: &[u8]) -> Option<ParseResult> {
    crate::events::parse_input(buf)
        .unwrap()
        .map(|(result, _consumed)| result)
}

fn parse_consumed(buf: &[u8]) -> Option<(ParseResult, usize)> {
    crate::events::parse_input(buf).unwrap()
}

fn key(code: KeyCode, modifiers: KeyModifiers) -> Option<ParseResult> {
    Some(ParseResult::Event(InputEvent::Key(KeyEvent::new(
        code,
        modifiers,
        KeyEventKind::Press,
    ))))
}

fn key_kind(code: KeyCode, modifiers: KeyModifiers, kind: KeyEventKind) -> Option<ParseResult> {
    Some(ParseResult::Event(InputEvent::Key(KeyEvent::new(
        code, modifiers, kind,
    ))))
}

fn mouse(
    kind: MouseEventKind,
    column: u16,
    row: u16,
    modifiers: KeyModifiers,
    button: Option<MouseButton>,
) -> Option<ParseResult> {
    Some(ParseResult::Event(InputEvent::Mouse(MouseEvent {
        kind,
        column,
        row,
        modifiers,
        button,
    })))
}
