//! Key sequence parsing.

use yvim_core::KeyModifiers;

use crate::error::KeymapError;
use crate::types::Key;

/// Parse a key string like `<C-x>` or `<leader>ff` into keys.
///
/// # Errors
///
/// Returns [`KeymapError::UnclosedSpecial`] if a `<` is not closed.
pub fn parse_key_sequence(s: &str, leader: &str) -> Result<Vec<Key>, KeymapError> {
    let mut keys = Vec::new();
    let chars = s.chars().peekable();
    let mut pending_special = String::new();
    let mut in_special = false;

    for ch in chars {
        if in_special {
            if ch == '>' {
                keys.push(parse_special_key(&pending_special, leader)?);
                pending_special.clear();
                in_special = false;
            } else {
                pending_special.push(ch);
            }
            continue;
        }

        if ch == '<' {
            in_special = true;
            pending_special.clear();
        } else {
            keys.push(Key {
                code: ch.to_string(),
                modifiers: KeyModifiers::NONE,
            });
        }
    }

    if in_special {
        return Err(KeymapError::UnclosedSpecial(format!("<{pending_special}")));
    }

    Ok(keys)
}

fn parse_special_key(s: &str, leader: &str) -> Result<Key, KeymapError> {
    let lower = s.to_lowercase();
    if lower == "leader" {
        let leader_keys = parse_key_sequence(leader, "")?;
        return leader_keys
            .into_iter()
            .next()
            .ok_or_else(|| KeymapError::UnknownKey("leader resolved to empty sequence".into()));
    }

    if lower == "space" {
        return Ok(Key {
            code: " ".to_string(),
            modifiers: KeyModifiers::NONE,
        });
    }
    if lower == "cr" || lower == "return" || lower == "enter" {
        return Ok(Key {
            code: "CR".to_string(),
            modifiers: KeyModifiers::NONE,
        });
    }
    if lower == "esc" || lower == "escape" {
        return Ok(Key {
            code: "Esc".to_string(),
            modifiers: KeyModifiers::NONE,
        });
    }
    if lower == "tab" {
        return Ok(Key {
            code: "Tab".to_string(),
            modifiers: KeyModifiers::NONE,
        });
    }
    if lower == "bs" || lower == "backspace" {
        return Ok(Key {
            code: "BS".to_string(),
            modifiers: KeyModifiers::NONE,
        });
    }
    if lower == "del" || lower == "delete" {
        return Ok(Key {
            code: "Del".to_string(),
            modifiers: KeyModifiers::NONE,
        });
    }
    if lower == "insert" {
        return Ok(Key {
            code: "Insert".to_string(),
            modifiers: KeyModifiers::NONE,
        });
    }
    if lower == "home" {
        return Ok(Key {
            code: "Home".to_string(),
            modifiers: KeyModifiers::NONE,
        });
    }
    if lower == "end" {
        return Ok(Key {
            code: "End".to_string(),
            modifiers: KeyModifiers::NONE,
        });
    }
    if lower == "pageup" || lower == "page_up" || lower == "pgup" {
        return Ok(Key {
            code: "PageUp".to_string(),
            modifiers: KeyModifiers::NONE,
        });
    }
    if lower == "pagedown" || lower == "page_down" || lower == "pgdown" {
        return Ok(Key {
            code: "PageDown".to_string(),
            modifiers: KeyModifiers::NONE,
        });
    }

    // Arrow keys.
    if lower == "up" {
        return Ok(Key {
            code: "Up".to_string(),
            modifiers: KeyModifiers::NONE,
        });
    }
    if lower == "down" {
        return Ok(Key {
            code: "Down".to_string(),
            modifiers: KeyModifiers::NONE,
        });
    }
    if lower == "left" {
        return Ok(Key {
            code: "Left".to_string(),
            modifiers: KeyModifiers::NONE,
        });
    }
    if lower == "right" {
        return Ok(Key {
            code: "Right".to_string(),
            modifiers: KeyModifiers::NONE,
        });
    }

    // Function keys <F1> .. <F12>.
    if let Some(rest) = lower.strip_prefix('f')
        && let Ok(n) = rest.parse::<u8>()
    {
        if (1..=12).contains(&n) {
            return Ok(Key {
                code: format!("F{n}"),
                modifiers: KeyModifiers::NONE,
            });
        }
        return Err(KeymapError::UnknownKey(format!("<F{n}>")));
    }

    // Mouse buttons.
    if lower == "leftmouse" || lower == "left" {
        return Ok(Key {
            code: "LeftMouse".to_string(),
            modifiers: KeyModifiers::NONE,
        });
    }
    if lower == "rightmouse" || lower == "right" {
        return Ok(Key {
            code: "RightMouse".to_string(),
            modifiers: KeyModifiers::NONE,
        });
    }
    if lower == "middlemouse" || lower == "middle" {
        return Ok(Key {
            code: "MiddleMouse".to_string(),
            modifiers: KeyModifiers::NONE,
        });
    }
    if lower == "scrollwheelup" || lower == "scrollup" {
        return Ok(Key {
            code: "ScrollWheelUp".to_string(),
            modifiers: KeyModifiers::NONE,
        });
    }
    if lower == "scrollwheeldown" || lower == "scrolldown" {
        return Ok(Key {
            code: "ScrollWheelDown".to_string(),
            modifiers: KeyModifiers::NONE,
        });
    }

    let (mods, code) = if let Some(dash) = lower.rfind('-') {
        let m = &lower[..dash];
        let c = &lower[dash + 1..];
        let mut modifiers = KeyModifiers::NONE;
        if m.contains('c') {
            modifiers |= KeyModifiers::CONTROL;
        }
        if m.contains('s') {
            modifiers |= KeyModifiers::SHIFT;
        }
        if m.contains('a') {
            modifiers |= KeyModifiers::ALT;
        }
        if m.contains('d') {
            modifiers |= KeyModifiers::SUPER;
        }
        (modifiers, c.to_string())
    } else {
        (KeyModifiers::NONE, lower)
    };

    Ok(Key {
        code,
        modifiers: mods,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_parse_keys() {
        let keys = parse_key_sequence("<C-x><C-f>", " ").unwrap();
        assert_eq!(keys[0].code, "x");
        assert!(keys[0].modifiers.contains(KeyModifiers::CONTROL));
        assert_eq!(keys[1].code, "f");
        assert!(keys[1].modifiers.contains(KeyModifiers::CONTROL));
    }

    #[test]
    fn test_leader() {
        let keys = parse_key_sequence("<leader>ff", " ").unwrap();
        assert_eq!(keys[0].code, " ");
        assert_eq!(keys[1].code, "f");
        assert_eq!(keys[2].code, "f");
    }

    #[test]
    fn test_parse_key_sequence_simple() {
        let keys = parse_key_sequence("abc", "").unwrap();
        assert_eq!(keys.len(), 3);
        assert_eq!(keys[0].code, "a");
        assert_eq!(keys[1].code, "b");
        assert_eq!(keys[2].code, "c");
    }

    #[test]
    fn test_parse_special_key_shift() {
        let key = parse_special_key("s-x", "").unwrap();
        assert_eq!(key.code, "x");
        assert!(key.modifiers.contains(KeyModifiers::SHIFT));
    }

    #[test]
    fn test_parse_special_key_alt() {
        let key = parse_special_key("a-x", "").unwrap();
        assert_eq!(key.code, "x");
        assert!(key.modifiers.contains(KeyModifiers::ALT));
    }

    #[test]
    fn test_parse_special_key_combined() {
        let key = parse_special_key("c-a-x", "").unwrap();
        assert_eq!(key.code, "x");
        assert!(key.modifiers.contains(KeyModifiers::CONTROL));
        assert!(key.modifiers.contains(KeyModifiers::ALT));
    }

    #[test]
    fn test_parse_special_key_no_dash() {
        let key = parse_special_key("escape", "").unwrap();
        assert_eq!(key.code, "Esc");
        assert!(!key.modifiers.contains(KeyModifiers::CONTROL));
    }

    #[test]
    fn test_unclosed_special() {
        let err = parse_key_sequence("<C-x", "").unwrap_err();
        assert!(matches!(err, KeymapError::UnclosedSpecial(_)));
    }

    #[test]
    fn test_canonical_special_keys() {
        assert_eq!(parse_special_key("Space", "").unwrap().code, " ");
        assert_eq!(parse_special_key("CR", "").unwrap().code, "CR");
        assert_eq!(parse_special_key("Tab", "").unwrap().code, "Tab");
        assert_eq!(parse_special_key("BS", "").unwrap().code, "BS");
    }

    #[test]
    fn test_parse_control_key() {
        let key = parse_special_key("C-x", "").unwrap();
        assert_eq!(key.code, "x");
        assert!(key.modifiers.contains(KeyModifiers::CONTROL));
        assert!(!key.modifiers.contains(KeyModifiers::SHIFT));
        assert!(!key.modifiers.contains(KeyModifiers::ALT));
    }

    #[test]
    fn test_parse_alt_key() {
        let key = parse_special_key("A-x", "").unwrap();
        assert_eq!(key.code, "x");
        assert!(key.modifiers.contains(KeyModifiers::ALT));
    }

    #[test]
    fn test_parse_shift_key() {
        let key = parse_special_key("S-x", "").unwrap();
        assert_eq!(key.code, "x");
        assert!(key.modifiers.contains(KeyModifiers::SHIFT));
    }

    #[test]
    fn test_parse_super_key() {
        let key = parse_special_key("D-x", "").unwrap();
        assert_eq!(key.code, "x");
        assert!(key.modifiers.contains(KeyModifiers::SUPER));
    }

    #[test]
    fn test_parse_combined_modifiers() {
        let key = parse_special_key("C-A-S-D-x", "").unwrap();
        assert_eq!(key.code, "x");
        assert!(key.modifiers.contains(KeyModifiers::CONTROL));
        assert!(key.modifiers.contains(KeyModifiers::ALT));
        assert!(key.modifiers.contains(KeyModifiers::SHIFT));
        assert!(key.modifiers.contains(KeyModifiers::SUPER));
    }

    #[test]
    fn test_parse_leader() {
        let keys = parse_key_sequence("<leader>ff", " ").unwrap();
        assert_eq!(keys.len(), 3);
        assert_eq!(keys[0].code, " ");
        assert_eq!(keys[1].code, "f");
        assert_eq!(keys[2].code, "f");
    }

    #[test]
    fn test_parse_space_tab_cr_esc() {
        let keys = parse_key_sequence("<Space><Tab><CR><Esc>", "").unwrap();
        assert_eq!(keys[0].code, " ");
        assert_eq!(keys[1].code, "Tab");
        assert_eq!(keys[2].code, "CR");
        assert_eq!(keys[3].code, "Esc");
    }

    #[test]
    fn test_parse_arrow_keys() {
        let keys = parse_key_sequence("<Up><Down><Left><Right>", "").unwrap();
        assert_eq!(keys[0].code, "Up");
        assert_eq!(keys[1].code, "Down");
        assert_eq!(keys[2].code, "Left");
        assert_eq!(keys[3].code, "Right");
    }

    #[test]
    fn test_parse_function_keys() {
        for n in 1..=12 {
            let keys = parse_key_sequence(&format!("<F{n}>"), "").unwrap();
            assert_eq!(keys.len(), 1);
            assert_eq!(keys[0].code, format!("F{n}"));
        }
    }

    #[test]
    fn test_parse_invalid_function_key() {
        assert!(parse_key_sequence("<F0>", "").is_err());
        assert!(parse_key_sequence("<F13>", "").is_err());
    }

    #[test]
    fn test_parse_mouse_buttons() {
        let keys = parse_key_sequence(
            "<LeftMouse><RightMouse><MiddleMouse><ScrollWheelUp><ScrollWheelDown>",
            "",
        )
        .unwrap();
        assert_eq!(keys[0].code, "LeftMouse");
        assert_eq!(keys[1].code, "RightMouse");
        assert_eq!(keys[2].code, "MiddleMouse");
        assert_eq!(keys[3].code, "ScrollWheelUp");
        assert_eq!(keys[4].code, "ScrollWheelDown");
    }

    #[test]
    fn test_parse_special_keys() {
        let keys =
            parse_key_sequence("<Del><Insert><Home><End><PageUp><PageDown><BS>", "").unwrap();
        assert_eq!(keys[0].code, "Del");
        assert_eq!(keys[1].code, "Insert");
        assert_eq!(keys[2].code, "Home");
        assert_eq!(keys[3].code, "End");
        assert_eq!(keys[4].code, "PageUp");
        assert_eq!(keys[5].code, "PageDown");
        assert_eq!(keys[6].code, "BS");
    }

    #[test]
    fn test_parse_mixed_sequence() {
        let keys = parse_key_sequence("a<C-x><F1><Space>b", "").unwrap();
        assert_eq!(keys.len(), 5);
        assert_eq!(keys[0].code, "a");
        assert_eq!(keys[1].code, "x");
        assert!(keys[1].modifiers.contains(KeyModifiers::CONTROL));
        assert_eq!(keys[2].code, "F1");
        assert_eq!(keys[3].code, " ");
        assert_eq!(keys[4].code, "b");
    }

    #[test]
    fn test_parse_empty_string() {
        let keys = parse_key_sequence("", "").unwrap();
        assert!(keys.is_empty());
    }

    #[test]
    fn test_parse_unknown_function_key() {
        let err = parse_key_sequence("<F99>", "").unwrap_err();
        assert!(matches!(err, KeymapError::UnknownKey(_)));
    }

    #[test]
    fn test_parse_unrecognised_special_becomes_literal_key() {
        // The parser is permissive: any <foo> that is not a known special name
        // is treated as a literal key named "foo" with no modifiers.
        let keys = parse_key_sequence("<NotAKey>", "").unwrap();
        assert_eq!(keys.len(), 1);
        assert_eq!(keys[0].code, "notakey");
        assert!(keys[0].modifiers.is_empty());
    }

    #[test]
    fn test_parse_unclosed_special_at_end() {
        let err = parse_key_sequence("abc<", "").unwrap_err();
        assert!(matches!(err, KeymapError::UnclosedSpecial(_)));
    }

    #[test]
    fn test_parse_unclosed_special_with_content() {
        let err = parse_key_sequence("<C-x", "").unwrap_err();
        assert_eq!(err, KeymapError::UnclosedSpecial("<C-x".into()));
    }

    #[test]
    fn test_parse_leader_empty_error() {
        let err = parse_key_sequence("<leader>x", "").unwrap_err();
        assert!(matches!(err, KeymapError::UnknownKey(_)));
    }

    #[test]
    fn test_parse_leader_recursive() {
        let keys = parse_key_sequence("<leader>x", "<Space>").unwrap();
        assert_eq!(keys.len(), 2);
        assert_eq!(keys[0].code, " ");
        assert_eq!(keys[1].code, "x");
    }

    #[test]
    fn test_parse_leader_multi_key() {
        // Only the first key of a multi-key leader is used.
        let keys = parse_key_sequence("<leader>x", "ab").unwrap();
        assert_eq!(keys.len(), 2);
        assert_eq!(keys[0].code, "a");
        assert_eq!(keys[1].code, "x");
    }

    #[test]
    fn test_parse_modifiers_case_insensitive() {
        let a = parse_key_sequence("<C-x>", "").unwrap();
        let b = parse_key_sequence("<c-X>", "").unwrap();
        let c = parse_key_sequence("<C-X>", "").unwrap();
        assert_eq!(a, b);
        assert_eq!(a, c);
    }

    #[test]
    fn test_parse_modifier_order_invariant() {
        let a = parse_key_sequence("<C-A-S-x>", "").unwrap();
        let b = parse_key_sequence("<S-A-C-x>", "").unwrap();
        assert_eq!(a, b);
    }

    #[test]
    fn test_parse_modifier_alone_preserves_code() {
        let key = parse_special_key("C-x", "").unwrap();
        assert_eq!(key.code, "x");
        assert!(key.modifiers.contains(KeyModifiers::CONTROL));
        assert!(!key.modifiers.contains(KeyModifiers::SHIFT));
    }

    #[test]
    fn test_parse_empty_special_code() {
        // <C-> resolves to an empty code string with CONTROL modifier.
        let key = parse_special_key("C-", "").unwrap();
        assert_eq!(key.code, "");
        assert!(key.modifiers.contains(KeyModifiers::CONTROL));
    }

    #[test]
    fn test_parse_special_key_empty() {
        let key = parse_special_key("", "").unwrap();
        assert_eq!(key.code, "");
        assert!(key.modifiers.is_empty());
    }

    #[test]
    fn test_parse_function_key_bounds() {
        assert!(parse_key_sequence("<F0>", "").is_err());
        assert!(parse_key_sequence("<F13>", "").is_err());
        assert!(parse_key_sequence("<F255>", "").is_err());
    }

    #[test]
    fn test_parse_unicode_literal() {
        let keys = parse_key_sequence("αβγ", "").unwrap();
        assert_eq!(keys.len(), 3);
        assert_eq!(keys[0].code, "α");
        assert_eq!(keys[1].code, "β");
        assert_eq!(keys[2].code, "γ");
    }

    #[test]
    fn test_parse_cr_variants() {
        for s in ["<CR>", "<cr>", "<Return>", "<Enter>"] {
            let keys = parse_key_sequence(s, "").unwrap();
            assert_eq!(keys.len(), 1);
            assert_eq!(keys[0].code, "CR");
        }
    }

    #[test]
    fn test_parse_tab_variants() {
        for s in ["<Tab>", "<tab>", "<TAB>"] {
            let keys = parse_key_sequence(s, "").unwrap();
            assert_eq!(keys.len(), 1);
            assert_eq!(keys[0].code, "Tab");
        }
    }

    #[test]
    fn test_parse_esc_variants() {
        for s in ["<Esc>", "<esc>", "<Escape>"] {
            let keys = parse_key_sequence(s, "").unwrap();
            assert_eq!(keys.len(), 1);
            assert_eq!(keys[0].code, "Esc");
        }
    }

    #[test]
    fn test_parse_del_variants() {
        for s in ["<Del>", "<del>", "<Delete>"] {
            let keys = parse_key_sequence(s, "").unwrap();
            assert_eq!(keys.len(), 1);
            assert_eq!(keys[0].code, "Del");
        }
    }

    #[test]
    fn test_parse_pageup_variants() {
        for s in ["<PageUp>", "<pageup>", "<Page_Up>", "<PgUp>", "<pgup>"] {
            let keys = parse_key_sequence(s, "").unwrap();
            assert_eq!(keys.len(), 1);
            assert_eq!(keys[0].code, "PageUp");
        }
    }

    #[test]
    fn test_parse_pagedown_variants() {
        for s in [
            "<PageDown>",
            "<pagedown>",
            "<Page_Down>",
            "<PgDown>",
            "<pgdown>",
        ] {
            let keys = parse_key_sequence(s, "").unwrap();
            assert_eq!(keys.len(), 1);
            assert_eq!(keys[0].code, "PageDown");
        }
    }

    #[test]
    fn test_parse_mouse_variants() {
        let keys = parse_key_sequence("<LeftMouse><RightMouse><MiddleMouse>", "").unwrap();
        assert_eq!(keys[0].code, "LeftMouse");
        assert_eq!(keys[1].code, "RightMouse");
        assert_eq!(keys[2].code, "MiddleMouse");
    }

    #[test]
    fn test_parse_scrollwheel_variants() {
        let keys = parse_key_sequence("<ScrollWheelUp><ScrollWheelDown>", "").unwrap();
        assert_eq!(keys[0].code, "ScrollWheelUp");
        assert_eq!(keys[1].code, "ScrollWheelDown");
    }

    #[test]
    fn test_parse_multiple_less_than_signs() {
        // A lone '<' starts a special sequence; "<<" is unclosed.
        let err = parse_key_sequence("<<", "").unwrap_err();
        assert!(matches!(err, KeymapError::UnclosedSpecial(_)));
    }

    use quickcheck::{TestResult, quickcheck};

    #[test]
    fn prop_parse_never_panics() {
        fn prop(s: String) -> TestResult {
            let _ = parse_key_sequence(&s, "");
            TestResult::passed()
        }
        quickcheck(prop as fn(String) -> TestResult);
    }

    #[test]
    fn prop_parse_simple_sequence_round_trip() {
        fn prop(s: String) -> TestResult {
            // Only ASCII letters/digits without '<' are parsed as literal keys.
            if s.is_empty() || s.contains('<') {
                return TestResult::discard();
            }
            if !s.chars().all(|c| {
                c.is_ascii_alphanumeric() || " !@#$%^&*()_+-=[]{}|;':\",./<>?`~".contains(c)
            }) {
                return TestResult::discard();
            }
            let keys = parse_key_sequence(&s, "").unwrap();
            let reconstructed: String = keys.iter().map(|k| k.code.as_str()).collect();
            TestResult::from_bool(reconstructed == s)
        }
        quickcheck(prop as fn(String) -> TestResult);
    }
}
