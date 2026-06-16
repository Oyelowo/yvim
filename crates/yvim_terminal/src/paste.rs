//! Bracketed paste handling.

use crate::csi::find_subsequence;

/// State machine for bracketed paste mode.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum PasteState {
    /// Normal input processing.
    Idle,
    /// Accumulating raw bytes between paste start (`ESC[200~`) and end
    /// (`ESC[201~`) sequences.
    Collecting,
}

/// The end-of-paste CSI sequence.
const PASTE_END_SEQ: &[u8] = b"\x1b[201~";

/// Process incoming bytes while in bracketed-paste mode.
///
/// Appends `bytes` to `pending`, then checks whether the accumulated buffer
/// contains the complete end sequence. If so, the paste content (everything
/// before the end sequence) is returned and `pending` is cleared.
///
/// If the sequence is not complete, all bytes are retained in `pending` so
/// that split reads are handled correctly.
///
/// On success, returns `(content, consumed)` where `consumed` is the number of
/// bytes from `bytes` that belong to the completed paste (including any bytes
/// that complete the end sequence). Any trailing bytes in `bytes` after the
/// end sequence are not counted and can be re-parsed as normal input.
pub(crate) fn process_paste_bytes(bytes: &[u8], pending: &mut Vec<u8>) -> Option<(String, usize)> {
    let prior_len = pending.len();
    pending.extend_from_slice(bytes);

    if let Some(end_pos) = find_subsequence(pending, PASTE_END_SEQ) {
        let content = String::from_utf8_lossy(&pending[..end_pos]).into_owned();
        let consumed_from_chunk = (end_pos + PASTE_END_SEQ.len()).saturating_sub(prior_len);
        pending.clear();
        return Some((content, consumed_from_chunk));
    }

    None
}

#[cfg(test)]
mod tests {
    use super::*;

    fn content(result: Option<(String, usize)>) -> Option<String> {
        result.map(|(s, _)| s)
    }

    #[test]
    fn test_paste_state_enum() {
        assert_ne!(PasteState::Idle, PasteState::Collecting);
    }

    #[test]
    fn test_complete_paste_in_single_chunk() {
        let mut pending = Vec::new();
        let bytes = b"hello world\x1b[201~";
        assert_eq!(
            content(process_paste_bytes(bytes, &mut pending)),
            Some("hello world".to_string())
        );
        assert!(pending.is_empty());
    }

    #[test]
    fn test_complete_paste_reports_consumed_bytes() {
        let mut pending = Vec::new();
        let bytes = b"hello\x1b[201~trailing";
        assert_eq!(
            process_paste_bytes(bytes, &mut pending),
            Some(("hello".to_string(), 11))
        );
        assert!(pending.is_empty());
    }

    #[test]
    fn test_paste_split_across_two_chunks() {
        let mut pending = Vec::new();

        // First chunk: content + start of end sequence
        let chunk1 = b"hello\x1b[20";
        assert_eq!(content(process_paste_bytes(chunk1, &mut pending)), None);
        // All bytes kept pending
        assert_eq!(pending, b"hello\x1b[20");

        // Second chunk: completes the end sequence
        let chunk2 = b"1~";
        assert_eq!(
            content(process_paste_bytes(chunk2, &mut pending)),
            Some("hello".to_string())
        );
        assert!(pending.is_empty());
    }

    #[test]
    fn test_paste_with_partial_match_then_complete() {
        let mut pending = Vec::new();

        // First chunk ends with partial match
        let chunk1 = b"abc\x1b[";
        assert_eq!(content(process_paste_bytes(chunk1, &mut pending)), None);
        assert_eq!(pending, b"abc\x1b[");

        // Second chunk has another partial match
        let chunk2 = b"20";
        assert_eq!(content(process_paste_bytes(chunk2, &mut pending)), None);
        assert_eq!(pending, b"abc\x1b[20");

        // Third chunk completes it and has trailing input
        let chunk3 = b"1~extra";
        assert_eq!(
            process_paste_bytes(chunk3, &mut pending),
            Some(("abc".to_string(), 2))
        );
        // After finding the end sequence, pending is cleared
        assert!(pending.is_empty());
    }

    #[test]
    fn test_paste_no_end_sequence() {
        let mut pending = Vec::new();
        let bytes = b"just some text";
        assert_eq!(content(process_paste_bytes(bytes, &mut pending)), None);
        assert_eq!(pending, b"just some text");
    }

    #[test]
    fn test_paste_with_empty_chunks() {
        let mut pending = Vec::new();
        assert_eq!(content(process_paste_bytes(b"", &mut pending)), None);
        assert_eq!(
            content(process_paste_bytes(b"hi\x1b[201~", &mut pending)),
            Some("hi".to_string())
        );
    }

    #[test]
    fn test_paste_with_multiple_reads_before_end() {
        let mut pending = Vec::new();
        assert_eq!(content(process_paste_bytes(b"part1 ", &mut pending)), None);
        assert_eq!(content(process_paste_bytes(b"part2 ", &mut pending)), None);
        assert_eq!(
            content(process_paste_bytes(b"part3\x1b[201~", &mut pending)),
            Some("part1 part2 part3".to_string())
        );
    }

    #[test]
    fn test_paste_utf8_content() {
        let mut pending = Vec::new();
        let bytes = "héllo 世界\x1b[201~".as_bytes();
        assert_eq!(
            content(process_paste_bytes(bytes, &mut pending)),
            Some("héllo 世界".to_string())
        );
    }

    #[test]
    fn test_paste_split_inside_end_sequence() {
        let mut pending = Vec::new();
        // End sequence split as: "\x1b[" | "20" | "1~"
        assert_eq!(
            content(process_paste_bytes(b"content\x1b[", &mut pending)),
            None
        );
        assert_eq!(content(process_paste_bytes(b"20", &mut pending)), None);
        assert_eq!(
            content(process_paste_bytes(b"1~", &mut pending)),
            Some("content".to_string())
        );
    }

    #[test]
    fn test_paste_split_at_single_byte_boundary() {
        let mut pending = Vec::new();

        // Feed "content" one byte at a time
        for byte in b"content" {
            assert_eq!(
                content(process_paste_bytes(
                    std::slice::from_ref(byte),
                    &mut pending
                )),
                None
            );
        }

        // Feed end sequence one byte at a time (except the last)
        let end_seq = b"\x1b[201~";
        for i in 0..end_seq.len() - 1 {
            assert_eq!(
                content(process_paste_bytes(&end_seq[i..i + 1], &mut pending)),
                None
            );
        }

        // Final byte completes the end sequence
        assert_eq!(
            content(process_paste_bytes(
                &end_seq[end_seq.len() - 1..],
                &mut pending
            )),
            Some("content".to_string())
        );
        assert!(pending.is_empty());
    }

    #[test]
    fn test_paste_content_with_embedded_escape() {
        let mut pending = Vec::new();
        // Content contains an escape sequence that is NOT the end sequence
        let bytes = b"hello \x1b[31mworld\x1b[0m\x1b[201~";
        assert_eq!(
            content(process_paste_bytes(bytes, &mut pending)),
            Some("hello \x1b[31mworld\x1b[0m".to_string())
        );
    }

    #[test]
    fn test_paste_multiple_end_sequences_takes_first() {
        let mut pending = Vec::new();
        // If for some reason there are two end sequences, we stop at the first
        let bytes = b"hello\x1b[201~world\x1b[201~";
        assert_eq!(
            content(process_paste_bytes(bytes, &mut pending)),
            Some("hello".to_string())
        );
    }

    #[test]
    fn test_paste_invalid_utf8_is_replaced() {
        let mut pending = Vec::new();
        // Content contains an invalid byte sequence which from_utf8_lossy
        // replaces with the Unicode replacement character.
        let bytes = b"\xff\xfe\x1b[201~";
        assert_eq!(
            process_paste_bytes(bytes, &mut pending),
            Some(("\u{fffd}\u{fffd}".to_string(), 8))
        );
        assert!(pending.is_empty());
    }

    #[test]
    fn test_paste_empty_content() {
        let mut pending = Vec::new();
        let bytes = b"\x1b[201~";
        assert_eq!(
            process_paste_bytes(bytes, &mut pending),
            Some(("".to_string(), 6))
        );
        assert!(pending.is_empty());
    }

    #[test]
    fn test_paste_end_sequence_across_chunks_with_prior_pending() {
        let mut pending = Vec::new();
        // First chunk leaves "abc\x1b[20" pending.
        assert_eq!(
            content(process_paste_bytes(b"abc\x1b[20", &mut pending)),
            None
        );
        // Second chunk supplies only the remaining "1~".
        assert_eq!(
            process_paste_bytes(b"1~", &mut pending),
            Some(("abc".to_string(), 2))
        );
        assert!(pending.is_empty());
    }
}
