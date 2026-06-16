//! Lua-like value parsing helpers.

use crate::error::ConfigError;
use crate::types::ConfigValue;

/// Strip Lua trailing commas and matching string quotes from a raw value.
pub(crate) fn strip_lua_value(raw: &str) -> &str {
    raw.trim_end_matches(',')
        .trim()
        .trim_matches('"')
        .trim_matches('\'')
        .trim()
}

/// Parse a boolean config value.
pub(crate) fn parse_bool(val: &str, key: &str) -> Result<bool, ConfigError> {
    match val {
        "true" | "1" | "yes" => Ok(true),
        "false" | "0" | "no" => Ok(false),
        _ => Err(ConfigError::Parse(format!(
            "expected boolean for '{key}', got '{val}'"
        ))),
    }
}

/// Parse a positive integer option value.
pub(crate) fn parse_usize(val: &str, key: &str) -> Result<usize, ConfigError> {
    val.parse::<usize>().map_err(|_| {
        ConfigError::Parse(format!(
            "expected positive integer for '{key}', got '{val}'"
        ))
    })
}

/// Parse a `u64` option value.
pub(crate) fn parse_u64(val: &str, key: &str) -> Result<u64, ConfigError> {
    val.parse::<u64>().map_err(|_| {
        ConfigError::Parse(format!(
            "expected positive integer for '{key}', got '{val}'"
        ))
    })
}

/// Parse an `isize` option value.
pub(crate) fn parse_isize(val: &str, key: &str) -> Result<isize, ConfigError> {
    val.parse::<isize>()
        .map_err(|_| ConfigError::Parse(format!("expected integer for '{key}', got '{val}'")))
}

/// Parse a `u8` option value.
pub(crate) fn parse_u8(val: &str, key: &str) -> Result<u8, ConfigError> {
    val.parse::<u8>()
        .map_err(|_| ConfigError::Parse(format!("expected small integer for '{key}', got '{val}'")))
}

/// Parse a comma-separated list of strings.
pub(crate) fn parse_csv_strings(val: &str) -> Vec<String> {
    val.split(',')
        .map(|s| s.trim().trim_matches('"').trim_matches('\'').to_string())
        .filter(|s| !s.is_empty())
        .collect()
}

/// Parse a comma-separated list of positive integers.
pub(crate) fn parse_csv_usize(val: &str, key: &str) -> Result<Vec<usize>, ConfigError> {
    let mut out = Vec::new();
    for part in val.split(',') {
        let part = part.trim();
        if part.is_empty() {
            continue;
        }
        out.push(parse_usize(part, key)?);
    }
    Ok(out)
}

/// Parse a dynamically-typed Lua-like value.
pub(crate) fn parse_value(raw: &str) -> Result<ConfigValue, ConfigError> {
    let raw = raw.trim_end_matches(',').trim();
    if raw == "true" {
        return Ok(ConfigValue::Bool(true));
    }
    if raw == "false" {
        return Ok(ConfigValue::Bool(false));
    }
    if let Ok(n) = raw.parse::<i64>() {
        return Ok(ConfigValue::Int(n));
    }
    if raw.len() >= 2
        && ((raw.starts_with('"') && raw.ends_with('"'))
            || (raw.starts_with('\'') && raw.ends_with('\'')))
    {
        return Ok(ConfigValue::String(raw[1..raw.len() - 1].to_string()));
    }
    Ok(ConfigValue::String(raw.to_string()))
}

#[cfg(test)]
mod tests {
    use super::*;
    use quickcheck::quickcheck;

    #[test]
    fn test_strip_lua_value_trims_commas_and_quotes() {
        assert_eq!(strip_lua_value("\"hello\","), "hello");
        assert_eq!(strip_lua_value("'world'"), "world");
        assert_eq!(strip_lua_value("42,"), "42");
        // The function only strips a literal trailing comma, not "  ,  ".
        assert_eq!(strip_lua_value("  42  ,  "), "42  ,");
    }

    #[test]
    fn test_strip_lua_value_no_change() {
        assert_eq!(strip_lua_value("true"), "true");
        assert_eq!(strip_lua_value(""), "");
    }

    #[test]
    fn test_parse_bool_true_variants() {
        for val in ["true", "1", "yes"] {
            assert!(parse_bool(val, "test").unwrap());
        }
    }

    #[test]
    fn test_parse_bool_false_variants() {
        for val in ["false", "0", "no"] {
            assert!(!parse_bool(val, "test").unwrap());
        }
    }

    #[test]
    fn test_parse_bool_invalid() {
        let err = parse_bool("maybe", "wrap").unwrap_err();
        assert_eq!(
            err,
            ConfigError::Parse("expected boolean for 'wrap', got 'maybe'".into())
        );
    }

    #[test]
    fn test_parse_usize_ok_and_err() {
        assert_eq!(parse_usize("0", "tabstop").unwrap(), 0);
        assert_eq!(parse_usize("123", "tabstop").unwrap(), 123);
        assert!(parse_usize("-1", "tabstop").is_err());
        assert!(parse_usize("abc", "tabstop").is_err());
    }

    #[test]
    fn test_parse_u64_ok_and_err() {
        assert_eq!(parse_u64("0", "timeoutlen").unwrap(), 0);
        assert_eq!(parse_u64("999", "timeoutlen").unwrap(), 999);
        assert!(parse_u64("-1", "timeoutlen").is_err());
    }

    #[test]
    fn test_parse_isize_ok_and_err() {
        assert_eq!(parse_isize("-1000", "undolevels").unwrap(), -1000);
        assert_eq!(parse_isize("0", "undolevels").unwrap(), 0);
        assert!(parse_isize("abc", "undolevels").is_err());
    }

    #[test]
    fn test_parse_u8_ok_and_err() {
        assert_eq!(parse_u8("0", "conceallevel").unwrap(), 0);
        assert_eq!(parse_u8("255", "conceallevel").unwrap(), 255);
        assert!(parse_u8("256", "conceallevel").is_err());
        assert!(parse_u8("-1", "conceallevel").is_err());
    }

    #[test]
    fn test_parse_csv_strings_basic() {
        assert_eq!(
            parse_csv_strings("menu,menuone,noselect"),
            vec!["menu", "menuone", "noselect"]
        );
    }

    #[test]
    fn test_parse_csv_strings_quoted_and_whitespace() {
        assert_eq!(
            parse_csv_strings("  \"menu\" , 'menuone' , noselect "),
            vec!["menu", "menuone", "noselect"]
        );
    }

    #[test]
    fn test_parse_csv_strings_empty_filtered() {
        assert_eq!(parse_csv_strings("a,,b,"), vec!["a", "b"]);
        assert!(parse_csv_strings("").is_empty());
    }

    #[test]
    fn test_parse_csv_usize_basic() {
        assert_eq!(
            parse_csv_usize("80,120", "colorcolumn").unwrap(),
            vec![80, 120]
        );
    }

    #[test]
    fn test_parse_csv_usize_empty_and_invalid() {
        assert!(parse_csv_usize("", "colorcolumn").unwrap().is_empty());
        assert!(parse_csv_usize("80,abc", "colorcolumn").is_err());
    }

    #[test]
    fn test_parse_value_bool() {
        assert_eq!(parse_value("true").unwrap(), ConfigValue::Bool(true));
        assert_eq!(parse_value("false,").unwrap(), ConfigValue::Bool(false));
    }

    #[test]
    fn test_parse_value_int() {
        assert_eq!(parse_value("-42").unwrap(), ConfigValue::Int(-42));
        assert_eq!(parse_value("0").unwrap(), ConfigValue::Int(0));
    }

    #[test]
    fn test_parse_value_quoted_string() {
        assert_eq!(
            parse_value("\"hello world\"").unwrap(),
            ConfigValue::String("hello world".into())
        );
        assert_eq!(
            parse_value("'single'").unwrap(),
            ConfigValue::String("single".into())
        );
    }

    #[test]
    fn test_parse_value_bare_string() {
        assert_eq!(
            parse_value("hello").unwrap(),
            ConfigValue::String("hello".into())
        );
    }

    #[test]
    fn test_parse_value_lone_quote_does_not_panic() {
        assert_eq!(parse_value("\"").unwrap(), ConfigValue::String("\"".into()));
        assert_eq!(parse_value("'").unwrap(), ConfigValue::String("'".into()));
    }

    quickcheck! {
        fn parse_csv_strings_never_contains_empty(input: String) -> bool {
            parse_csv_strings(&input).iter().all(|s| !s.is_empty())
        }
    }

    quickcheck! {
        fn parse_value_int_roundtrip(n: i64) -> bool {
            matches!(
                parse_value(&n.to_string()),
                Ok(ConfigValue::Int(v)) if v == n
            )
        }
    }
}
