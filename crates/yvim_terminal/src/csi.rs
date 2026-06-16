//! Low-level CSI (Control Sequence Introducer) parsing utilities.

/// Find the first occurrence of `needle` in `haystack`.
///
/// Returns the starting index if found, or `None` if `needle` is not present.
/// An empty `needle` is considered to match at position 0.
pub(crate) fn find_subsequence(haystack: &[u8], needle: &[u8]) -> Option<usize> {
    if needle.is_empty() {
        return Some(0);
    }
    haystack
        .windows(needle.len())
        .position(|window| window == needle)
}

/// Parse CSI numeric parameters up to the final byte.
///
/// Iterates over bytes that are ASCII digits or semicolons (`;`), building a
/// vector of `u16` parameters. Returns `None` if the buffer ends before a final
/// (non-parameter) byte is reached — this indicates an incomplete sequence.
///
/// On success, returns `(params, final_byte_index)`.
pub(crate) fn parse_csi_params(buf: &[u8]) -> Option<(Vec<u16>, usize)> {
    let mut params: Vec<u16> = Vec::new();
    let mut current = 0u16;
    let mut i = 0;

    while i < buf.len() && (buf[i].is_ascii_digit() || buf[i] == b';') {
        if buf[i] == b';' {
            params.push(current);
            current = 0;
        } else {
            // Saturate on overflow rather than wrapping or panicking. CSI
            // parameter values are not expected to exceed `u16::MAX` in real
            // terminal traffic, and saturation keeps parsing deterministic.
            current = current
                .saturating_mul(10)
                .saturating_add((buf[i] - b'0') as u16);
        }
        i += 1;
    }

    if i >= buf.len() {
        // Incomplete sequence: no final byte yet.
        return None;
    }

    params.push(current);
    Some((params, i))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_find_subsequence_basic() {
        assert_eq!(find_subsequence(b"hello world", b"world"), Some(6));
        assert_eq!(find_subsequence(b"hello world", b"o"), Some(4));
        assert_eq!(find_subsequence(b"hello world", b"xyz"), None);
    }

    #[test]
    fn test_find_subsequence_at_start_and_end() {
        assert_eq!(find_subsequence(b"abc", b"a"), Some(0));
        assert_eq!(find_subsequence(b"abc", b"c"), Some(2));
    }

    #[test]
    fn test_find_subsequence_empty() {
        assert_eq!(find_subsequence(b"abc", b""), Some(0));
    }

    #[test]
    fn test_find_subsequence_overlapping() {
        assert_eq!(find_subsequence(b"aaa", b"aa"), Some(0));
    }

    #[test]
    fn test_parse_csi_params_simple() {
        assert_eq!(parse_csi_params(b"A"), Some((vec![0], 0)));
        assert_eq!(parse_csi_params(b"1;2;3~"), Some((vec![1, 2, 3], 5)));
    }

    #[test]
    fn test_parse_csi_params_incomplete() {
        assert_eq!(parse_csi_params(b"1;2"), None);
        assert_eq!(parse_csi_params(b""), None);
    }

    #[test]
    fn test_parse_csi_params_no_params() {
        assert_eq!(parse_csi_params(b"~"), Some((vec![0], 0)));
    }

    #[test]
    fn test_parse_csi_params_single_param() {
        assert_eq!(parse_csi_params(b"200~"), Some((vec![200], 3)));
    }

    #[test]
    fn test_parse_csi_params_overflow_saturates() {
        // A pathologically long parameter should saturate, not panic or wrap.
        let huge = b"99999999999999999999~";
        let (params, _) = parse_csi_params(huge).unwrap();
        assert_eq!(params, vec![u16::MAX]);
    }

    #[test]
    fn test_parse_csi_params_leading_and_trailing_semicolons() {
        assert_eq!(parse_csi_params(b";1;~"), Some((vec![0, 1, 0], 3)));
    }

    #[test]
    fn test_parse_csi_params_empty_between_semicolons() {
        assert_eq!(parse_csi_params(b"1;;2~"), Some((vec![1, 0, 2], 4)));
    }

    #[test]
    fn test_find_subsequence_not_found() {
        assert_eq!(find_subsequence(b"abc", b"d"), None);
    }

    #[test]
    fn test_find_subsequence_full_match() {
        assert_eq!(find_subsequence(b"abc", b"abc"), Some(0));
    }
}
