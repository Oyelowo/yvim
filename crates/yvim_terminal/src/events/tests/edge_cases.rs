//! Edge-case tests for input parsing.

use super::*;

#[test]
fn test_parse_incomplete_csi() {
    assert_eq!(parse_consumed(b"\x1b["), None);
    assert_eq!(parse_consumed(b"\x1b[1"), None);
    assert_eq!(parse_consumed(b"\x1b[1;"), None);
}

#[test]
fn test_parse_incomplete_ss3() {
    // ESC O with no following byte
    assert_eq!(parse_consumed(b"\x1bO"), None);
}

#[test]
fn test_parse_incomplete_mouse() {
    // Missing terminating M/m
    assert_eq!(parse_consumed(b"\x1b[<0;1;2"), None);
}

#[test]
fn test_parse_unknown_csi() {
    assert_eq!(
        parse_one(b"\x1b[X"),
        Some(ParseResult::Event(InputEvent::Unknown(b"X".to_vec())))
    );
}

#[test]
fn test_parse_unknown_ss3() {
    // SS3 unknown sequence includes both the introducer byte and the payload.
    assert_eq!(
        parse_one(b"\x1bOX"),
        Some(ParseResult::Event(InputEvent::Unknown(b"OX".to_vec())))
    );
}

#[test]
fn test_parse_invalid_utf8() {
    // A lone continuation byte is invalid and should be discarded.
    assert_eq!(
        parse_consumed(b"\x80"),
        Some((ParseResult::Event(InputEvent::Unknown(vec![0x80])), 1))
    );
}

#[test]
fn test_decode_utf8_incomplete() {
    use crate::events::Utf8Decode;
    use crate::events::decode_utf8_char;

    assert_eq!(decode_utf8_char(&[0xc3]), Utf8Decode::Incomplete);
    assert_eq!(decode_utf8_char(&[0xc3, 0xa9]), Utf8Decode::Valid('é', 2));
}

#[test]
fn test_parse_resize_event_construction() {
    let ev = InputEvent::Resize {
        width: 80,
        height: 24,
    };
    assert_eq!(
        ev,
        InputEvent::Resize {
            width: 80,
            height: 24
        }
    );
}

#[test]
fn test_cursor_shape_variants() {
    use crate::events::CursorShape;

    assert_ne!(CursorShape::Block, CursorShape::Line);
    assert_ne!(CursorShape::Line, CursorShape::Underline);
}

#[test]
fn test_color_support_variants() {
    use crate::events::ColorSupport;

    let variants = [
        ColorSupport::None,
        ColorSupport::Eight,
        ColorSupport::Sixteen,
        ColorSupport::TwoFiftySix,
        ColorSupport::TrueColor,
    ];
    for i in 0..variants.len() {
        for j in i + 1..variants.len() {
            assert_ne!(variants[i], variants[j]);
        }
    }
}

#[test]
fn test_decode_utf8_invalid_leading_bytes() {
    use crate::events::Utf8Decode;
    use crate::events::decode_utf8_char;

    // Continuation bytes and forbidden start bytes are invalid single-byte
    // sequences so the parser can recover immediately.
    assert_eq!(decode_utf8_char(&[0x80]), Utf8Decode::Invalid(1));
    assert_eq!(decode_utf8_char(&[0xbf]), Utf8Decode::Invalid(1));
    assert_eq!(decode_utf8_char(&[0xc0]), Utf8Decode::Invalid(1));
    assert_eq!(decode_utf8_char(&[0xc1]), Utf8Decode::Invalid(1));
    assert_eq!(decode_utf8_char(&[0xf5]), Utf8Decode::Invalid(1));
    assert_eq!(decode_utf8_char(&[0xff]), Utf8Decode::Invalid(1));
}

#[test]
fn test_decode_utf8_overlong_sequence() {
    use crate::events::Utf8Decode;
    use crate::events::decode_utf8_char;

    // 0xc0 0x80 is an overlong encoding of NUL and must not block parsing.
    assert_eq!(decode_utf8_char(&[0xc0, 0x80]), Utf8Decode::Invalid(1));
}

#[test]
fn test_parse_incomplete_utf8_returns_none() {
    assert_eq!(parse_consumed(&[0xc3]), None);
}

#[test]
fn test_parse_two_events_from_buffer() {
    let buf = b"ab";
    let (first, n) = parse_consumed(buf).unwrap();
    assert_eq!(first, key(KeyCode::Char('a'), KeyModifiers::NONE).unwrap());
    assert_eq!(n, 1);
    let (second, n) = parse_consumed(&buf[1..]).unwrap();
    assert_eq!(second, key(KeyCode::Char('b'), KeyModifiers::NONE).unwrap());
    assert_eq!(n, 1);
}
