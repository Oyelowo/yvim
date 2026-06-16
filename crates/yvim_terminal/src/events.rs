//! ANSI input event parsing.
//!
//! Converts raw byte sequences from the terminal into structured
//! [`InputEvent`] values (keys, mouse, focus, paste markers).
//!
//! Parsing is designed to be used with a persistent input buffer: callers
//! should accumulate bytes and re-parse until a complete event is available.
//! The returned byte count tells the caller how many bytes to discard.

use std::io;

mod csi;
mod kitty;
mod mouse;
mod ss3;

#[cfg(test)]
mod tests;

/// Parsed input event.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum InputEvent {
    /// A keyboard key was pressed, released, or is repeating.
    Key(yvim_core::KeyEvent),
    /// A mouse button or scroll wheel event.
    Mouse(yvim_core::MouseEvent),
    /// Terminal gained focus (focus-in event).
    FocusGained,
    /// Terminal lost focus (focus-out event).
    FocusLost,
    /// Bracketed paste content.
    Paste(String),
    /// Terminal size changed.
    Resize { width: usize, height: usize },
    /// An unrecognized escape sequence.
    Unknown(Vec<u8>),
}

/// Cursor shape codes that can be sent to the terminal.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CursorShape {
    Block,
    Line,
    Underline,
}

/// Detected color support level of the terminal.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ColorSupport {
    None,
    Eight,
    Sixteen,
    TwoFiftySix,
    TrueColor,
}

/// Intermediate result from the low-level parsers.
///
/// Most variants map directly to an [`InputEvent`], but [`ParseResult::PasteStart`]
/// is a control signal that tells the caller to switch into bracketed-paste mode.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) enum ParseResult {
    Event(InputEvent),
    PasteStart,
}

/// Parse the first input event (or paste marker) from a raw byte buffer.
///
/// Returns `Ok(Some((result, consumed)))` when a complete sequence is found,
/// where `consumed` is the number of bytes from the start of `buf` that
/// belong to the parsed event. Returns `Ok(None)` for incomplete sequences;
/// in that case no bytes are consumed and the caller should wait for more
/// input.
pub(crate) fn parse_input(buf: &[u8]) -> io::Result<Option<(ParseResult, usize)>> {
    use yvim_core::{KeyCode, KeyEvent, KeyEventKind, KeyModifiers};

    if buf.is_empty() {
        return Ok(None);
    }

    match buf[0] {
        b'\x1b' if buf.len() > 1 => csi::parse_escape(&buf[1..])
            .map(|opt| opt.map(|(result, consumed)| (result, consumed + 1))),
        b'\x1b' => Ok(Some((
            ParseResult::Event(InputEvent::Key(KeyEvent::new(
                KeyCode::Escape,
                KeyModifiers::NONE,
                KeyEventKind::Press,
            ))),
            1,
        ))),
        b'\r' | b'\n' => Ok(Some((
            ParseResult::Event(InputEvent::Key(KeyEvent::new(
                KeyCode::Enter,
                KeyModifiers::NONE,
                KeyEventKind::Press,
            ))),
            1,
        ))),
        b'\t' => Ok(Some((
            ParseResult::Event(InputEvent::Key(KeyEvent::new(
                KeyCode::Tab,
                KeyModifiers::NONE,
                KeyEventKind::Press,
            ))),
            1,
        ))),
        0x7f => Ok(Some((
            ParseResult::Event(InputEvent::Key(KeyEvent::new(
                KeyCode::Backspace,
                KeyModifiers::NONE,
                KeyEventKind::Press,
            ))),
            1,
        ))),
        0..=31 => {
            let ch = (buf[0] + b'@') as char;
            Ok(Some((
                ParseResult::Event(InputEvent::Key(KeyEvent::new(
                    KeyCode::Char(ch),
                    KeyModifiers::CONTROL,
                    KeyEventKind::Press,
                ))),
                1,
            )))
        }
        _ => match decode_utf8_char(buf) {
            Utf8Decode::Valid(ch, len) => Ok(Some((
                ParseResult::Event(InputEvent::Key(KeyEvent::new(
                    KeyCode::Char(ch),
                    KeyModifiers::NONE,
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

/// Outcome of attempting to decode the leading UTF-8 character in a buffer.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Utf8Decode {
    /// A valid character spanning `usize` bytes.
    Valid(char, usize),
    /// An invalid leading byte or malformed sequence spanning `usize` bytes.
    Invalid(usize),
    /// The buffer ends in the middle of a multi-byte sequence.
    Incomplete,
}

/// Decode the first UTF-8 character in `buf`.
///
/// Returns `Incomplete` when more bytes are needed. Returns `Invalid(len)` for
/// an invalid leading byte or malformed sequence so the caller can discard the
/// bad bytes rather than block forever.
pub(crate) fn decode_utf8_char(buf: &[u8]) -> Utf8Decode {
    if buf.is_empty() {
        return Utf8Decode::Incomplete;
    }

    let first = buf[0];
    if first < 0x80 {
        return Utf8Decode::Valid(first as char, 1);
    }
    let len = utf8_char_width(first);
    if len == 1 {
        // Invalid UTF-8 leading byte (e.g. a lone continuation byte).
        return Utf8Decode::Invalid(1);
    }
    if buf.len() < len {
        return Utf8Decode::Incomplete;
    }

    match std::str::from_utf8(&buf[..len]) {
        Ok(s) => Utf8Decode::Valid(s.chars().next().unwrap_or('\0'), len),
        Err(e) => {
            let valid = e.valid_up_to();
            if valid > 0 {
                // A valid prefix should not happen when the leading byte is
                // well-formed, but decode what we can and continue after it.
                if let Ok(s) = std::str::from_utf8(&buf[..valid]) {
                    Utf8Decode::Valid(s.chars().next().unwrap_or('\0'), valid)
                } else {
                    Utf8Decode::Invalid(1)
                }
            } else {
                Utf8Decode::Invalid(e.error_len().unwrap_or(1).max(1))
            }
        }
    }
}

/// Expected UTF-8 width for a leading byte.
///
/// Invalid leading bytes (0x80-0xbf, 0xc0-0xc1, 0xf5-0xff) are treated as
/// single-byte invalid sequences so the parser can recover.
fn utf8_char_width(first: u8) -> usize {
    match first {
        0x00..=0x7f => 1,
        0xc2..=0xdf => 2,
        0xe0..=0xef => 3,
        0xf0..=0xf4 => 4,
        _ => 1,
    }
}
