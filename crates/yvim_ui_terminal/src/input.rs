//! Encode [`KeyEvent`]s into the byte sequences a PTY/shell expects.

use yvim_core::{KeyCode, KeyEvent, KeyEventKind, KeyModifiers};

/// Encode a key event into the bytes that should be sent to a PTY/shell.
#[must_use]
pub fn encode_key_event(key: &KeyEvent) -> Vec<u8> {
    if key.kind != KeyEventKind::Press {
        return Vec::new();
    }

    match key.code {
        KeyCode::Char(c) => encode_char(c, key.modifiers),
        KeyCode::Enter => vec![b'\r'],
        KeyCode::Tab => vec![b'\t'],
        KeyCode::Backspace => vec![0x7f],
        KeyCode::Escape => vec![0x1b],
        KeyCode::Up => vec![0x1b, b'[', b'A'],
        KeyCode::Down => vec![0x1b, b'[', b'B'],
        KeyCode::Right => vec![0x1b, b'[', b'C'],
        KeyCode::Left => vec![0x1b, b'[', b'D'],
        KeyCode::Home => vec![0x1b, b'[', b'H'],
        KeyCode::End => vec![0x1b, b'[', b'F'],
        KeyCode::Insert => vec![0x1b, b'[', b'2', b'~'],
        KeyCode::Delete => vec![0x1b, b'[', b'3', b'~'],
        KeyCode::PageUp => vec![0x1b, b'[', b'5', b'~'],
        KeyCode::PageDown => vec![0x1b, b'[', b'6', b'~'],
        KeyCode::F(n) if (1..=12).contains(&n) => encode_function_key(n),
        _ => Vec::new(),
    }
}

fn encode_char(c: char, modifiers: KeyModifiers) -> Vec<u8> {
    let mut bytes = Vec::new();

    if modifiers.contains(KeyModifiers::CONTROL) {
        if let Some(b) = ascii_control(c) {
            bytes.push(b);
        } else {
            // Fallback: send the lowercased character's UTF-8 bytes when no
            // standard control mapping exists.
            let mut buf = [0; 4];
            let s = c.to_ascii_lowercase().encode_utf8(&mut buf);
            bytes.extend_from_slice(s.as_bytes());
        }
    } else {
        let mut buf = [0; 4];
        let s = c.encode_utf8(&mut buf);
        bytes.extend_from_slice(s.as_bytes());
    }

    if modifiers.contains(KeyModifiers::ALT) {
        let mut prefixed = vec![0x1b];
        prefixed.append(&mut bytes);
        bytes = prefixed;
    }

    bytes
}

fn ascii_control(c: char) -> Option<u8> {
    if c.is_ascii_alphabetic() {
        Some((c.to_ascii_uppercase() as u8) & 0x1f)
    } else if matches!(c, '@' | '\\' | ']' | '^' | '_') {
        Some((c as u8) & 0x1f)
    } else {
        let lower = c.to_ascii_lowercase();
        if lower.is_ascii_alphabetic() {
            Some((lower as u8) & 0x1f)
        } else {
            None
        }
    }
}

fn encode_function_key(n: u8) -> Vec<u8> {
    match n {
        1 => vec![0x1b, b'O', b'P'],
        2 => vec![0x1b, b'O', b'Q'],
        3 => vec![0x1b, b'O', b'R'],
        4 => vec![0x1b, b'O', b'S'],
        _ => {
            let id = [15u8, 17, 18, 19, 20, 21, 23, 24][(n - 5) as usize];
            format!("\x1b[{id}~").into_bytes()
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use yvim_core::{KeyCode, KeyEvent, KeyEventKind, KeyModifiers};

    fn press(code: KeyCode, modifiers: KeyModifiers) -> KeyEvent {
        KeyEvent::new(code, modifiers, KeyEventKind::Press)
    }

    #[test]
    fn ignores_non_press_events() {
        let release = KeyEvent::new(
            KeyCode::Char('a'),
            KeyModifiers::NONE,
            KeyEventKind::Release,
        );
        let repeat = KeyEvent::new(KeyCode::Char('a'), KeyModifiers::NONE, KeyEventKind::Repeat);
        assert!(encode_key_event(&release).is_empty());
        assert!(encode_key_event(&repeat).is_empty());
    }

    #[test]
    fn printable_chars() {
        assert_eq!(
            encode_key_event(&press(KeyCode::Char('a'), KeyModifiers::NONE)),
            b"a"
        );
        assert_eq!(
            encode_key_event(&press(KeyCode::Char('A'), KeyModifiers::NONE)),
            b"A"
        );
        assert_eq!(
            encode_key_event(&press(KeyCode::Char('1'), KeyModifiers::NONE)),
            b"1"
        );
        assert_eq!(
            encode_key_event(&press(KeyCode::Char('é'), KeyModifiers::NONE)),
            "é".as_bytes()
        );
    }

    #[test]
    fn control_chars() {
        assert_eq!(
            encode_key_event(&press(KeyCode::Char('a'), KeyModifiers::CONTROL)),
            b"\x01"
        );
        assert_eq!(
            encode_key_event(&press(KeyCode::Char('A'), KeyModifiers::CONTROL)),
            b"\x01"
        );
        assert_eq!(
            encode_key_event(&press(KeyCode::Char('c'), KeyModifiers::CONTROL)),
            b"\x03"
        );
        assert_eq!(
            encode_key_event(&press(KeyCode::Char('m'), KeyModifiers::CONTROL)),
            b"\x0d"
        );
        assert_eq!(
            encode_key_event(&press(KeyCode::Char('\\'), KeyModifiers::CONTROL)),
            b"\x1c"
        );
        assert_eq!(
            encode_key_event(&press(KeyCode::Char(']'), KeyModifiers::CONTROL)),
            b"\x1d"
        );
        assert_eq!(
            encode_key_event(&press(KeyCode::Char('^'), KeyModifiers::CONTROL)),
            b"\x1e"
        );
        assert_eq!(
            encode_key_event(&press(KeyCode::Char('_'), KeyModifiers::CONTROL)),
            b"\x1f"
        );
        assert_eq!(
            encode_key_event(&press(KeyCode::Char('@'), KeyModifiers::CONTROL)),
            b"\x00"
        );
    }

    #[test]
    fn alt_prefix() {
        assert_eq!(
            encode_key_event(&press(KeyCode::Char('a'), KeyModifiers::ALT)),
            b"\x1ba"
        );
        assert_eq!(
            encode_key_event(&press(KeyCode::Char('A'), KeyModifiers::ALT)),
            b"\x1bA"
        );
        assert_eq!(
            encode_key_event(&press(
                KeyCode::Char('a'),
                KeyModifiers::CONTROL | KeyModifiers::ALT
            )),
            b"\x1b\x01"
        );
    }

    #[test]
    fn special_keys() {
        assert_eq!(
            encode_key_event(&press(KeyCode::Enter, KeyModifiers::NONE)),
            b"\r"
        );
        assert_eq!(
            encode_key_event(&press(KeyCode::Tab, KeyModifiers::NONE)),
            b"\t"
        );
        assert_eq!(
            encode_key_event(&press(KeyCode::Backspace, KeyModifiers::NONE)),
            b"\x7f"
        );
        assert_eq!(
            encode_key_event(&press(KeyCode::Escape, KeyModifiers::NONE)),
            b"\x1b"
        );
    }

    #[test]
    fn arrow_keys() {
        assert_eq!(
            encode_key_event(&press(KeyCode::Up, KeyModifiers::NONE)),
            b"\x1b[A"
        );
        assert_eq!(
            encode_key_event(&press(KeyCode::Down, KeyModifiers::NONE)),
            b"\x1b[B"
        );
        assert_eq!(
            encode_key_event(&press(KeyCode::Right, KeyModifiers::NONE)),
            b"\x1b[C"
        );
        assert_eq!(
            encode_key_event(&press(KeyCode::Left, KeyModifiers::NONE)),
            b"\x1b[D"
        );
    }

    #[test]
    fn navigation_keys() {
        assert_eq!(
            encode_key_event(&press(KeyCode::Home, KeyModifiers::NONE)),
            b"\x1b[H"
        );
        assert_eq!(
            encode_key_event(&press(KeyCode::End, KeyModifiers::NONE)),
            b"\x1b[F"
        );
        assert_eq!(
            encode_key_event(&press(KeyCode::Insert, KeyModifiers::NONE)),
            b"\x1b[2~"
        );
        assert_eq!(
            encode_key_event(&press(KeyCode::Delete, KeyModifiers::NONE)),
            b"\x1b[3~"
        );
        assert_eq!(
            encode_key_event(&press(KeyCode::PageUp, KeyModifiers::NONE)),
            b"\x1b[5~"
        );
        assert_eq!(
            encode_key_event(&press(KeyCode::PageDown, KeyModifiers::NONE)),
            b"\x1b[6~"
        );
    }

    #[test]
    fn function_keys() {
        assert_eq!(
            encode_key_event(&press(KeyCode::F(1), KeyModifiers::NONE)),
            b"\x1bOP"
        );
        assert_eq!(
            encode_key_event(&press(KeyCode::F(2), KeyModifiers::NONE)),
            b"\x1bOQ"
        );
        assert_eq!(
            encode_key_event(&press(KeyCode::F(3), KeyModifiers::NONE)),
            b"\x1bOR"
        );
        assert_eq!(
            encode_key_event(&press(KeyCode::F(4), KeyModifiers::NONE)),
            b"\x1bOS"
        );
        assert_eq!(
            encode_key_event(&press(KeyCode::F(5), KeyModifiers::NONE)),
            b"\x1b[15~"
        );
        assert_eq!(
            encode_key_event(&press(KeyCode::F(6), KeyModifiers::NONE)),
            b"\x1b[17~"
        );
        assert_eq!(
            encode_key_event(&press(KeyCode::F(7), KeyModifiers::NONE)),
            b"\x1b[18~"
        );
        assert_eq!(
            encode_key_event(&press(KeyCode::F(8), KeyModifiers::NONE)),
            b"\x1b[19~"
        );
        assert_eq!(
            encode_key_event(&press(KeyCode::F(9), KeyModifiers::NONE)),
            b"\x1b[20~"
        );
        assert_eq!(
            encode_key_event(&press(KeyCode::F(10), KeyModifiers::NONE)),
            b"\x1b[21~"
        );
        assert_eq!(
            encode_key_event(&press(KeyCode::F(11), KeyModifiers::NONE)),
            b"\x1b[23~"
        );
        assert_eq!(
            encode_key_event(&press(KeyCode::F(12), KeyModifiers::NONE)),
            b"\x1b[24~"
        );
    }

    #[test]
    fn unknown_keys_are_empty() {
        assert!(encode_key_event(&press(KeyCode::CapsLock, KeyModifiers::NONE)).is_empty());
        assert!(encode_key_event(&press(KeyCode::F(13), KeyModifiers::NONE)).is_empty());
    }
}
