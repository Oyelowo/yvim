//! Naive parser for `vim.keymap.set(...)` declarations.

use crate::types::KeymapConfig;

/// Parse a single `vim.keymap.set(mode, keys, action, opts)` line.
pub(crate) fn parse_keymap_line(line: &str) -> Option<KeymapConfig> {
    let inner = line.strip_prefix("vim.keymap.set(")?;
    let inner = inner.trim_end_matches(')');
    let parts = split_top_level(inner);
    if parts.len() < 3 {
        return None;
    }

    let mode = strip_quotes(parts[0]);
    let keys = strip_quotes(parts[1]);
    let action = strip_quotes(parts[2]);
    let (description, silent, noremap, nowait) = parts
        .get(3)
        .map(|s| parse_keymap_opts(s))
        .unwrap_or((None, false, true, false));

    Some(KeymapConfig {
        mode,
        keys,
        action,
        description,
        silent,
        noremap,
        nowait,
    })
}

fn parse_keymap_opts(s: &str) -> (Option<String>, bool, bool, bool) {
    let mut description = None;
    let mut silent = false;
    let mut noremap = true;
    let mut nowait = false;
    let s = s.trim().trim_start_matches('{').trim_end_matches('}');
    for part in split_top_level(s) {
        let part = part.trim().trim_end_matches(',');
        if let Some((k, v)) = part.split_once('=') {
            let k = k.trim();
            let v = v.trim();
            match k {
                "desc" | "description" => description = Some(strip_quotes(v)),
                "silent" => silent = v == "true",
                "noremap" => noremap = v == "true",
                "nowait" => nowait = v == "true",
                _ => {}
            }
        }
    }
    (description, silent, noremap, nowait)
}

/// Split a string at top-level commas, ignoring commas inside strings or
/// bracketed expressions.
fn split_top_level(s: &str) -> Vec<&str> {
    let mut out = Vec::new();
    let mut depth = 0;
    let mut start = 0;
    let mut in_string = false;
    let mut string_char = '\0';
    let chars: Vec<char> = s.chars().collect();
    for (i, ch) in chars.iter().enumerate() {
        if in_string {
            if *ch == string_char {
                in_string = false;
            }
            continue;
        }
        match ch {
            '"' | '\'' => {
                in_string = true;
                string_char = *ch;
            }
            '{' | '(' | '[' => depth += 1,
            '}' | ')' | ']' => depth -= 1,
            ',' if depth == 0 => {
                out.push(&s[start..i]);
                start = i + 1;
            }
            _ => {}
        }
    }
    if start < s.len() {
        out.push(&s[start..]);
    }
    out
}

/// Remove surrounding single or double quotes from a string.
pub(crate) fn strip_quotes(s: &str) -> String {
    s.trim()
        .trim_matches('"')
        .trim_matches('\'')
        .trim()
        .to_string()
}

#[cfg(test)]
mod tests {
    use super::*;
    use quickcheck::quickcheck;

    #[test]
    fn test_parse_keymap_line() {
        let line = r#"vim.keymap.set("n", "<leader>ff", ":Telescope find_files<CR>", { desc = "Find files", silent = true })"#;
        let km = parse_keymap_line(line).unwrap();
        assert_eq!(km.mode, "n");
        assert_eq!(km.keys, "<leader>ff");
        assert_eq!(km.action, ":Telescope find_files<CR>");
        assert_eq!(km.description, Some("Find files".into()));
        assert!(km.silent);
        assert!(km.noremap);
        assert!(!km.nowait);
    }

    #[test]
    fn test_parse_keymap_line_no_opts() {
        let line = r#"vim.keymap.set("n", "gd", "lua vim.lsp.buf.definition()")"#;
        let km = parse_keymap_line(line).unwrap();
        assert_eq!(km.mode, "n");
        assert_eq!(km.keys, "gd");
        assert_eq!(km.action, "lua vim.lsp.buf.definition()");
        assert_eq!(km.description, None);
        assert!(!km.silent);
        assert!(km.noremap);
        assert!(!km.nowait);
    }

    #[test]
    fn test_parse_keymap_line_with_all_opts() {
        let line = r#"vim.keymap.set("i", "<C-l>", "<cmd>lua print('hi')<cr>", { desc = 'Say hi', silent = false, noremap = true, nowait = true })"#;
        let km = parse_keymap_line(line).unwrap();
        assert_eq!(km.mode, "i");
        assert_eq!(km.keys, "<C-l>");
        assert_eq!(km.action, "<cmd>lua print('hi')<cr>");
        assert_eq!(km.description, Some("Say hi".into()));
        assert!(!km.silent);
        assert!(km.noremap);
        assert!(km.nowait);
    }

    #[test]
    fn test_parse_keymap_line_noremap_false() {
        let line = r#"vim.keymap.set("n", "a", "b", { noremap = false })"#;
        let km = parse_keymap_line(line).unwrap();
        assert!(!km.noremap);
    }

    #[test]
    fn test_parse_keymap_line_nowait_true() {
        let line = r#"vim.keymap.set("n", "a", "b", { nowait = true })"#;
        let km = parse_keymap_line(line).unwrap();
        assert!(km.nowait);
    }

    #[test]
    fn test_parse_keymap_line_nested_parens_and_commas() {
        let line = r#"vim.keymap.set("n", "gd", "lua vim.lsp.buf.definition({a = 'x,y'})<CR>")"#;
        let km = parse_keymap_line(line).unwrap();
        assert_eq!(km.action, "lua vim.lsp.buf.definition({a = 'x,y'})<CR>");
    }

    #[test]
    fn test_parse_keymap_line_description_alias() {
        let line = r#"vim.keymap.set("n", "x", "y", { description = "Alias works" })"#;
        let km = parse_keymap_line(line).unwrap();
        assert_eq!(km.description, Some("Alias works".into()));
    }

    #[test]
    fn test_parse_keymap_line_malformed() {
        assert!(parse_keymap_line("vim.keymap.set(\"n\", \"a\")").is_none());
        assert!(parse_keymap_line("not.a.keymap.set(\"n\", \"a\", \"b\")").is_none());
        assert!(parse_keymap_line("").is_none());
    }

    #[test]
    fn test_split_top_level_empty() {
        assert!(split_top_level("").is_empty());
    }

    #[test]
    fn test_split_top_level_nested() {
        let parts = split_top_level("a, {b, c}, d");
        assert_eq!(parts, vec!["a", " {b, c}", " d"]);
    }

    #[test]
    fn test_split_top_level_strings_with_commas() {
        let parts = split_top_level(r#""a,b", 'c,d', e"#);
        assert_eq!(parts, vec![r#""a,b""#, " 'c,d'", " e"]);
    }

    #[test]
    fn test_strip_quotes_basic() {
        assert_eq!(strip_quotes(r#""hello""#), "hello");
        assert_eq!(strip_quotes("'hello'"), "hello");
    }

    #[test]
    fn test_strip_quotes_mixed_and_unmatched() {
        // Current implementation strips any combination of leading/trailing " or '.
        assert_eq!(strip_quotes(r#""'hello'""#), "hello");
        assert_eq!(strip_quotes("\"hello'"), "hello");
        assert_eq!(strip_quotes("hello"), "hello");
    }

    quickcheck! {
        fn strip_quotes_idempotent(s: String) -> bool {
            let once = strip_quotes(&s);
            let twice = strip_quotes(&once);
            once == twice
        }
    }
}
