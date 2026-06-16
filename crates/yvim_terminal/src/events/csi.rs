//! CSI (Control Sequence Introducer) input parsing.
//!
//! Handles sequences that begin with `ESC [`: cursor keys, function keys,
//! bracketed-paste markers, focus events, mouse reports, and the Kitty
//! keyboard protocol (`CSI u`).

use std::io;

use yvim_core::{KeyCode, KeyEvent, KeyEventKind, KeyModifiers};

use crate::csi::parse_csi_params;
use crate::events::kitty::{decode_kitty_modifiers, parse_kitty_key};
use crate::events::mouse::parse_mouse;
use crate::events::{InputEvent, ParseResult, Utf8Decode};

/// Parse bytes that follow a leading `ESC`.
///
/// `buf` is the content *after* the initial `ESC`. Returns the parsed result
/// and the number of bytes consumed from `buf`.
pub(crate) fn parse_escape(buf: &[u8]) -> io::Result<Option<(ParseResult, usize)>> {
    if buf.is_empty() {
        return Ok(None);
    }

    match buf[0] {
        b'[' => {
            parse_csi(&buf[1..]).map(|opt| opt.map(|(result, consumed)| (result, consumed + 1)))
        }
        b'O' if buf.len() > 1 => match super::ss3::key_code_for_ss3(buf[1]) {
            Some(code) => Ok(Some((
                ParseResult::Event(InputEvent::Key(KeyEvent::new(
                    code,
                    KeyModifiers::NONE,
                    KeyEventKind::Press,
                ))),
                2,
            ))),
            None => Ok(Some((
                ParseResult::Event(InputEvent::Unknown(buf[..2].to_vec())),
                2,
            ))),
        },
        b'O' => Ok(None),
        b'\x1b' => Ok(Some((
            ParseResult::Event(InputEvent::Key(KeyEvent::new(
                KeyCode::Escape,
                KeyModifiers::NONE,
                KeyEventKind::Press,
            ))),
            1,
        ))),
        0x7f => Ok(Some((
            ParseResult::Event(InputEvent::Key(KeyEvent::new(
                KeyCode::Backspace,
                KeyModifiers::ALT,
                KeyEventKind::Press,
            ))),
            1,
        ))),
        0..=31 => {
            let ch = (buf[0] + b'@') as char;
            Ok(Some((
                ParseResult::Event(InputEvent::Key(KeyEvent::new(
                    KeyCode::Char(ch),
                    KeyModifiers::ALT | KeyModifiers::CONTROL,
                    KeyEventKind::Press,
                ))),
                1,
            )))
        }
        _ => match super::decode_utf8_char(buf) {
            Utf8Decode::Valid(ch, len) => Ok(Some((
                ParseResult::Event(InputEvent::Key(KeyEvent::new(
                    KeyCode::Char(ch),
                    KeyModifiers::ALT,
                    KeyEventKind::Press,
                ))),
                len,
            ))),
            Utf8Decode::Invalid(len) => Ok(Some((
                ParseResult::Event(InputEvent::Unknown(buf[..len].to_vec())),
                len,
            ))),
            Utf8Decode::Incomplete => Ok(None),
        },
    }
}

/// Parse a CSI sequence.
///
/// `buf` is the content *after* `ESC [`.
pub(crate) fn parse_csi(buf: &[u8]) -> io::Result<Option<(ParseResult, usize)>> {
    if buf.is_empty() {
        return Ok(None);
    }

    // Bracketed paste start: ESC [ 200 ~
    if buf.starts_with(b"200~") {
        return Ok(Some((ParseResult::PasteStart, 4)));
    }

    // Bracketed paste end: ESC [ 201 ~
    // If this leaks through outside paste mode, consume it so it does not
    // block the input buffer forever.
    if buf.starts_with(b"201~") {
        return Ok(Some((
            ParseResult::Event(InputEvent::Unknown(buf[..4].to_vec())),
            4,
        )));
    }

    // Mouse SGR-encoded sequence: ESC [ < Cb ; Cx ; Cy M/m
    if buf[0] == b'<' {
        return parse_mouse(buf).map(|opt| opt.map(|(ev, n)| (ParseResult::Event(ev), n)));
    }

    // Focus events.
    if buf == [b'I'] {
        return Ok(Some((ParseResult::Event(InputEvent::FocusGained), 1)));
    }
    if buf == [b'O'] {
        return Ok(Some((ParseResult::Event(InputEvent::FocusLost), 1)));
    }

    let (params, final_byte_idx) = match parse_csi_params(buf) {
        Some(result) => result,
        None => return Ok(None),
    };
    let final_byte = buf[final_byte_idx];
    let consumed = final_byte_idx + 1;

    match final_byte {
        b'A' | b'B' | b'C' | b'D' | b'H' | b'F' => {
            let code = csi_letter_to_keycode(final_byte);
            let modifiers = legacy_modifiers(params.get(1).copied().unwrap_or(1));
            Ok(Some((
                ParseResult::Event(InputEvent::Key(KeyEvent::new(
                    code,
                    modifiers,
                    KeyEventKind::Press,
                ))),
                consumed,
            )))
        }
        b'~' => parse_tilde_key(&params, consumed, buf),
        b'Z' => Ok(Some((
            ParseResult::Event(InputEvent::Key(KeyEvent::new(
                KeyCode::BackTab,
                KeyModifiers::SHIFT,
                KeyEventKind::Press,
            ))),
            consumed,
        ))),
        b'u' => {
            if let Some((code, modifiers, kind)) = parse_kitty_key(&params) {
                Ok(Some((
                    ParseResult::Event(InputEvent::Key(KeyEvent::new(code, modifiers, kind))),
                    consumed,
                )))
            } else {
                Ok(Some((
                    ParseResult::Event(InputEvent::Unknown(buf[..consumed].to_vec())),
                    consumed,
                )))
            }
        }
        _ => Ok(Some((
            ParseResult::Event(InputEvent::Unknown(buf[..consumed].to_vec())),
            consumed,
        ))),
    }
}

fn csi_letter_to_keycode(letter: u8) -> KeyCode {
    match letter {
        b'A' => KeyCode::Up,
        b'B' => KeyCode::Down,
        b'C' => KeyCode::Right,
        b'D' => KeyCode::Left,
        b'H' => KeyCode::Home,
        _ => KeyCode::End,
    }
}

/// Decode the modifier parameter used by xterm modifyOtherKeys and CSI cursor
/// keys. The value is the raw modifier bitmask plus one.
fn legacy_modifiers(value: u16) -> KeyModifiers {
    decode_kitty_modifiers(value.saturating_sub(1))
}

/// Parse a `CSI ... ~` key sequence.
fn parse_tilde_key(
    params: &[u16],
    consumed: usize,
    buf: &[u8],
) -> io::Result<Option<(ParseResult, usize)>> {
    let first = params.first().copied();

    // xterm modifyOtherKeys: CSI 27 ; mod ; code ~
    if first == Some(27) {
        let mod_value = params.get(1).copied().unwrap_or(1);
        let code = params.get(2).copied().unwrap_or(0);
        let modifiers = legacy_modifiers(mod_value);
        let code = ascii_code_to_keycode(code);
        return Ok(Some((
            ParseResult::Event(InputEvent::Key(KeyEvent::new(
                code,
                modifiers,
                KeyEventKind::Press,
            ))),
            consumed,
        )));
    }

    let code = match first {
        Some(1) | Some(7) => KeyCode::Home,
        Some(2) => KeyCode::Insert,
        Some(3) => KeyCode::Delete,
        Some(4) | Some(8) => KeyCode::End,
        Some(5) => KeyCode::PageUp,
        Some(6) => KeyCode::PageDown,
        Some(11) => KeyCode::F(1),
        Some(12) => KeyCode::F(2),
        Some(13) => KeyCode::F(3),
        Some(14) => KeyCode::F(4),
        Some(15) => KeyCode::F(5),
        Some(17) => KeyCode::F(6),
        Some(18) => KeyCode::F(7),
        Some(19) => KeyCode::F(8),
        Some(20) => KeyCode::F(9),
        Some(21) => KeyCode::F(10),
        Some(23) => KeyCode::F(11),
        Some(24) => KeyCode::F(12),
        _ => {
            return Ok(Some((
                ParseResult::Event(InputEvent::Unknown(buf[..consumed].to_vec())),
                consumed,
            )));
        }
    };

    let modifiers = legacy_modifiers(params.get(1).copied().unwrap_or(1));
    Ok(Some((
        ParseResult::Event(InputEvent::Key(KeyEvent::new(
            code,
            modifiers,
            KeyEventKind::Press,
        ))),
        consumed,
    )))
}

/// Convert an ASCII/Unicode codepoint from modifyOtherKeys or Kitty into a
/// [`KeyCode`].
fn ascii_code_to_keycode(code: u16) -> KeyCode {
    match code {
        0 => KeyCode::Null,
        8 | 127 => KeyCode::Backspace,
        9 => KeyCode::Tab,
        10 | 13 => KeyCode::Enter,
        27 => KeyCode::Escape,
        32 => KeyCode::Char(' '),
        n if n < 32 => KeyCode::Char((n as u8 + b'@') as char),
        _ => std::char::from_u32(code as u32)
            .map(KeyCode::Char)
            .unwrap_or(KeyCode::Char('?')),
    }
}
