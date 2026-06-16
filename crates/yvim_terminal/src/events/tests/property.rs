//! Property-based tests for input parsing and helper functions.

use quickcheck::quickcheck;

use crate::csi::{find_subsequence, parse_csi_params};
use crate::events::{Utf8Decode, decode_utf8_char, parse_input};
use crate::paste::process_paste_bytes;

fn prop_find_subsequence_matches_std(haystack: Vec<u8>, needle: Vec<u8>) -> bool {
    let result = find_subsequence(&haystack, &needle);
    if needle.is_empty() {
        result == Some(0)
    } else {
        result == haystack.windows(needle.len()).position(|w| w == needle)
    }
}

#[test]
fn find_subsequence_matches_std() {
    quickcheck(prop_find_subsequence_matches_std as fn(Vec<u8>, Vec<u8>) -> bool);
}

fn prop_parse_csi_params_round_trips(params: Vec<u16>, final_byte: u8) -> bool {
    // A final byte that is part of the parameter grammar cannot be tested
    // with this round-trip generator.
    if final_byte.is_ascii_digit() || final_byte == b';' {
        return true; // discard
    }

    let mut buf: Vec<u8> = Vec::new();
    for (i, p) in params.iter().enumerate() {
        if i > 0 {
            buf.push(b';');
        }
        buf.extend_from_slice(p.to_string().as_bytes());
    }
    buf.push(final_byte);

    let (parsed, idx) = match parse_csi_params(&buf) {
        Some(v) => v,
        None => return false,
    };

    let expected_params = if params.is_empty() { vec![0] } else { params };

    idx == buf.len() - 1 && parsed == expected_params && buf[idx] == final_byte
}

#[test]
fn parse_csi_params_round_trips() {
    quickcheck(prop_parse_csi_params_round_trips as fn(Vec<u16>, u8) -> bool);
}

fn prop_parse_csi_params_saturates(digits: Vec<u8>, final_byte: u8) -> bool {
    if final_byte.is_ascii_digit() || final_byte == b';' {
        return true; // discard
    }
    let mut buf: Vec<u8> = digits.into_iter().map(|b| (b % 10) + b'0').collect();
    if buf.is_empty() {
        buf.push(b'0');
    }
    buf.push(final_byte);
    parse_csi_params(&buf).is_some()
}

#[test]
fn parse_csi_params_saturates() {
    quickcheck(prop_parse_csi_params_saturates as fn(Vec<u8>, u8) -> bool);
}

fn prop_decode_utf8_char_never_panics(bytes: Vec<u8>) -> bool {
    match decode_utf8_char(&bytes) {
        Utf8Decode::Valid(ch, len) => {
            len > 0
                && len <= bytes.len()
                && len <= ch.len_utf8()
                && std::str::from_utf8(&bytes[..len])
                    .ok()
                    .and_then(|s| s.chars().next())
                    == Some(ch)
        }
        Utf8Decode::Invalid(len) => len > 0 && len <= bytes.len(),
        Utf8Decode::Incomplete => true,
    }
}

#[test]
fn decode_utf8_char_never_panics() {
    quickcheck(prop_decode_utf8_char_never_panics as fn(Vec<u8>) -> bool);
}

fn prop_parse_input_never_panics_and_consumes_in_bounds(bytes: Vec<u8>) -> bool {
    match parse_input(&bytes) {
        Ok(None) => true,
        Ok(Some((_, consumed))) => consumed > 0 && consumed <= bytes.len(),
        Err(_) => false,
    }
}

#[test]
fn parse_input_never_panics_and_consumes_in_bounds() {
    quickcheck(prop_parse_input_never_panics_and_consumes_in_bounds as fn(Vec<u8>) -> bool);
}

fn prop_process_paste_bytes_single_chunk(content: String, trailing: Vec<u8>) -> bool {
    // Content that already contains the end marker cannot round-trip as a
    // single paste value because the parser stops at the first marker.
    if content.contains("\x1b[201~") {
        return true; // discard
    }

    let mut pending = Vec::new();
    let mut bytes: Vec<u8> = content.clone().into_bytes();
    bytes.extend_from_slice(b"\x1b[201~");
    bytes.extend_from_slice(&trailing);

    match process_paste_bytes(&bytes, &mut pending) {
        Some((got, consumed)) => {
            got == content
                && consumed == content.len() + b"\x1b[201~".len()
                && pending.is_empty()
                && consumed <= bytes.len()
        }
        None => false,
    }
}

#[test]
fn process_paste_bytes_single_chunk() {
    quickcheck(prop_process_paste_bytes_single_chunk as fn(String, Vec<u8>) -> bool);
}

fn prop_process_paste_bytes_split_at_arbitrary_positions(
    content: String,
    splits: Vec<usize>,
) -> bool {
    if content.contains("\x1b[201~") {
        return true; // discard
    }

    let end = b"\x1b[201~";
    let mut bytes: Vec<u8> = content.clone().into_bytes();
    bytes.extend_from_slice(end);

    // Clamp split points to valid positions within the byte vector.
    let mut positions: Vec<usize> = splits
        .into_iter()
        .map(|n| n % (bytes.len().max(1)))
        .collect();
    positions.sort_unstable();
    positions.dedup();

    let mut pending = Vec::new();
    let mut last = 0;
    let mut final_content: Option<String> = None;
    for pos in positions {
        if pos <= last || pos > bytes.len() {
            continue;
        }
        if let Some((got, _)) = process_paste_bytes(&bytes[last..pos], &mut pending) {
            final_content = Some(got);
            last = pos;
            break;
        }
        last = pos;
    }

    // If no split happened to land after the end marker, feed the rest.
    if final_content.is_none() && last < bytes.len() {
        if let Some((got, _)) = process_paste_bytes(&bytes[last..], &mut pending) {
            final_content = Some(got);
        }
    }

    final_content == Some(content) && pending.is_empty()
}

#[test]
fn process_paste_bytes_split_at_arbitrary_positions() {
    quickcheck(
        prop_process_paste_bytes_split_at_arbitrary_positions as fn(String, Vec<usize>) -> bool,
    );
}
