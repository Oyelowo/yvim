//! Keyboard event parsing tests.

use yvim_core::{KeyCode, KeyModifiers};

use super::*;

#[test]
fn test_parse_simple_keys() {
    assert_eq!(parse_one(b"a"), key(KeyCode::Char('a'), KeyModifiers::NONE));
    assert_eq!(parse_one(b"Z"), key(KeyCode::Char('Z'), KeyModifiers::NONE));
    assert_eq!(parse_one(b"\n"), key(KeyCode::Enter, KeyModifiers::NONE));
    assert_eq!(parse_one(b"\r"), key(KeyCode::Enter, KeyModifiers::NONE));
    assert_eq!(parse_one(b"\t"), key(KeyCode::Tab, KeyModifiers::NONE));
    assert_eq!(parse_one(b"\x1b"), key(KeyCode::Escape, KeyModifiers::NONE));
    assert_eq!(
        parse_one(b"\x7f"),
        key(KeyCode::Backspace, KeyModifiers::NONE)
    );
}

#[test]
fn test_parse_control_chars() {
    assert_eq!(
        parse_one(b"\x00"),
        key(KeyCode::Char('@'), KeyModifiers::CONTROL)
    ); // Ctrl+Space / Ctrl+@
    assert_eq!(
        parse_one(b"\x01"),
        key(KeyCode::Char('A'), KeyModifiers::CONTROL)
    ); // Ctrl+A
    assert_eq!(
        parse_one(b"\x1a"),
        key(KeyCode::Char('Z'), KeyModifiers::CONTROL)
    ); // Ctrl+Z
    assert_eq!(
        parse_one(b"\x1f"),
        key(KeyCode::Char('_'), KeyModifiers::CONTROL)
    ); // Ctrl+_
}

#[test]
fn test_parse_utf8_char() {
    assert_eq!(
        parse_one("é".as_bytes()),
        key(KeyCode::Char('é'), KeyModifiers::NONE)
    );
    assert_eq!(
        parse_one("世".as_bytes()),
        key(KeyCode::Char('世'), KeyModifiers::NONE)
    );
}

#[test]
fn test_parse_empty_buffer() {
    assert_eq!(parse_one(b""), None);
}

#[test]
fn test_parse_csi_arrows() {
    assert_eq!(parse_one(b"\x1b[A"), key(KeyCode::Up, KeyModifiers::NONE));
    assert_eq!(parse_one(b"\x1b[B"), key(KeyCode::Down, KeyModifiers::NONE));
    assert_eq!(
        parse_one(b"\x1b[C"),
        key(KeyCode::Right, KeyModifiers::NONE)
    );
    assert_eq!(parse_one(b"\x1b[D"), key(KeyCode::Left, KeyModifiers::NONE));
}

#[test]
fn test_parse_csi_home_end() {
    assert_eq!(parse_one(b"\x1b[H"), key(KeyCode::Home, KeyModifiers::NONE));
    assert_eq!(parse_one(b"\x1b[F"), key(KeyCode::End, KeyModifiers::NONE));
}

#[test]
fn test_parse_csi_tilde_keys() {
    assert_eq!(
        parse_one(b"\x1b[1~"),
        key(KeyCode::Home, KeyModifiers::NONE)
    );
    assert_eq!(
        parse_one(b"\x1b[2~"),
        key(KeyCode::Insert, KeyModifiers::NONE)
    );
    assert_eq!(
        parse_one(b"\x1b[3~"),
        key(KeyCode::Delete, KeyModifiers::NONE)
    );
    assert_eq!(parse_one(b"\x1b[4~"), key(KeyCode::End, KeyModifiers::NONE));
    assert_eq!(
        parse_one(b"\x1b[5~"),
        key(KeyCode::PageUp, KeyModifiers::NONE)
    );
    assert_eq!(
        parse_one(b"\x1b[6~"),
        key(KeyCode::PageDown, KeyModifiers::NONE)
    );
    assert_eq!(
        parse_one(b"\x1b[7~"),
        key(KeyCode::Home, KeyModifiers::NONE)
    );
    assert_eq!(parse_one(b"\x1b[8~"), key(KeyCode::End, KeyModifiers::NONE));
}

#[test]
fn test_parse_csi_function_keys() {
    assert_eq!(
        parse_one(b"\x1b[11~"),
        key(KeyCode::F(1), KeyModifiers::NONE)
    );
    assert_eq!(
        parse_one(b"\x1b[12~"),
        key(KeyCode::F(2), KeyModifiers::NONE)
    );
    assert_eq!(
        parse_one(b"\x1b[13~"),
        key(KeyCode::F(3), KeyModifiers::NONE)
    );
    assert_eq!(
        parse_one(b"\x1b[14~"),
        key(KeyCode::F(4), KeyModifiers::NONE)
    );
    assert_eq!(
        parse_one(b"\x1b[15~"),
        key(KeyCode::F(5), KeyModifiers::NONE)
    );
    assert_eq!(
        parse_one(b"\x1b[17~"),
        key(KeyCode::F(6), KeyModifiers::NONE)
    );
    assert_eq!(
        parse_one(b"\x1b[18~"),
        key(KeyCode::F(7), KeyModifiers::NONE)
    );
    assert_eq!(
        parse_one(b"\x1b[19~"),
        key(KeyCode::F(8), KeyModifiers::NONE)
    );
    assert_eq!(
        parse_one(b"\x1b[20~"),
        key(KeyCode::F(9), KeyModifiers::NONE)
    );
    assert_eq!(
        parse_one(b"\x1b[21~"),
        key(KeyCode::F(10), KeyModifiers::NONE)
    );
    assert_eq!(
        parse_one(b"\x1b[23~"),
        key(KeyCode::F(11), KeyModifiers::NONE)
    );
    assert_eq!(
        parse_one(b"\x1b[24~"),
        key(KeyCode::F(12), KeyModifiers::NONE)
    );
}

#[test]
fn test_parse_ss3_keys() {
    assert_eq!(parse_one(b"\x1bOA"), key(KeyCode::Up, KeyModifiers::NONE));
    assert_eq!(parse_one(b"\x1bOB"), key(KeyCode::Down, KeyModifiers::NONE));
    assert_eq!(
        parse_one(b"\x1bOC"),
        key(KeyCode::Right, KeyModifiers::NONE)
    );
    assert_eq!(parse_one(b"\x1bOD"), key(KeyCode::Left, KeyModifiers::NONE));
    assert_eq!(parse_one(b"\x1bOF"), key(KeyCode::End, KeyModifiers::NONE));
    assert_eq!(parse_one(b"\x1bOH"), key(KeyCode::Home, KeyModifiers::NONE));
    assert_eq!(parse_one(b"\x1bOP"), key(KeyCode::F(1), KeyModifiers::NONE));
    assert_eq!(parse_one(b"\x1bOQ"), key(KeyCode::F(2), KeyModifiers::NONE));
    assert_eq!(parse_one(b"\x1bOR"), key(KeyCode::F(3), KeyModifiers::NONE));
    assert_eq!(parse_one(b"\x1bOS"), key(KeyCode::F(4), KeyModifiers::NONE));
}

#[test]
fn test_parse_backtab() {
    assert_eq!(
        parse_one(b"\x1b[Z"),
        key(KeyCode::BackTab, KeyModifiers::SHIFT)
    );
}

#[test]
fn test_parse_multiple_events_in_buffer() {
    let buf = b"a\x1b[A\t";
    let (first, consumed) = parse_consumed(buf).unwrap();
    assert_eq!(first, key(KeyCode::Char('a'), KeyModifiers::NONE).unwrap());
    assert_eq!(consumed, 1);

    let (second, consumed) = parse_consumed(&buf[1..]).unwrap();
    assert_eq!(second, key(KeyCode::Up, KeyModifiers::NONE).unwrap());
    assert_eq!(consumed, 3);

    let (third, consumed) = parse_consumed(&buf[4..]).unwrap();
    assert_eq!(third, key(KeyCode::Tab, KeyModifiers::NONE).unwrap());
    assert_eq!(consumed, 1);
}

#[test]
fn test_parse_alt_utf8() {
    assert_eq!(
        parse_one("\x1b世".as_bytes()),
        key(KeyCode::Char('世'), KeyModifiers::ALT)
    );
}

#[test]
fn test_parse_all_control_chars() {
    // Every C0 control except the special-cased ones maps to Ctrl+letter.
    for byte in 0x01u8..=0x1f {
        let (expected, modifiers) = match byte {
            b'\r' | b'\n' => (KeyCode::Enter, KeyModifiers::NONE),
            b'\t' => (KeyCode::Tab, KeyModifiers::NONE),
            0x1b => (KeyCode::Escape, KeyModifiers::NONE),
            _ => (KeyCode::Char((byte + b'@') as char), KeyModifiers::CONTROL),
        };
        assert_eq!(parse_one(&[byte]), key(expected, modifiers));
    }
}
