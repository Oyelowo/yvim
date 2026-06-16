#![allow(non_snake_case)]
use super::{ctx, ctx_count};
use crate::line::*;

#[test]
fn motion_0_basic() {
    let lines = vec!["  hello".to_string()];
    let r = motion_0(&ctx(&lines, 0, 5));
    assert_eq!(r.end_col, 0);
    assert!(!r.inclusive);
}

#[test]
fn motion_caret_basic() {
    let lines = vec!["  hello".to_string()];
    assert_eq!(motion_caret(&ctx(&lines, 0, 5)).end_col, 2);
    assert_eq!(motion_caret(&ctx(&lines, 0, 0)).end_col, 2);
}

#[test]
fn motion_caret_blank_line() {
    let lines = vec!["   ".to_string()];
    assert_eq!(motion_caret(&ctx(&lines, 0, 1)).end_col, 0);
}

#[test]
fn motion_dollar_basic() {
    let lines = vec!["hello".to_string()];
    assert_eq!(motion_dollar(&ctx(&lines, 0, 0)).end_col, 4);
    assert!(motion_dollar(&ctx(&lines, 0, 0)).inclusive);
}

#[test]
fn motion_dollar_empty() {
    let lines = vec!["".to_string()];
    assert_eq!(motion_dollar(&ctx(&lines, 0, 0)).end_col, 0);
}

#[test]
fn motion_g_underscore_basic() {
    let lines = vec!["hello   ".to_string()];
    assert_eq!(motion_g_(&ctx(&lines, 0, 0)).end_col, 4);
    assert!(motion_g_(&ctx(&lines, 0, 0)).inclusive);
}

#[test]
fn motion_g_underscore_whitespace_only() {
    let lines = vec!["   ".to_string()];
    assert_eq!(motion_g_(&ctx(&lines, 0, 0)).end_col, 0);
}

#[test]
fn motion_plus_basic() {
    let lines = vec!["  first".to_string(), "  second".to_string()];
    assert_eq!(motion_plus(&ctx(&lines, 0, 0)).end_line, 1);
    assert_eq!(motion_plus(&ctx(&lines, 0, 0)).end_col, 2);
}

#[test]
fn motion_plus_count() {
    let lines = vec!["a".to_string(), "  b".to_string(), "  c".to_string()];
    assert_eq!(motion_plus(&ctx_count(&lines, 0, 0, 2)).end_line, 2);
}

#[test]
fn motion_minus_basic() {
    let lines = vec!["  first".to_string(), "  second".to_string()];
    assert_eq!(motion_minus(&ctx(&lines, 1, 0)).end_line, 0);
    assert_eq!(motion_minus(&ctx(&lines, 1, 0)).end_col, 2);
}

#[test]
fn motion_underscore_basic() {
    let lines = vec![
        "  first".to_string(),
        "  second".to_string(),
        "  third".to_string(),
    ];
    assert_eq!(motion_underscore(&ctx(&lines, 0, 5)).end_line, 0);
    assert_eq!(motion_underscore(&ctx_count(&lines, 0, 5, 2)).end_line, 1);
    assert_eq!(motion_underscore(&ctx_count(&lines, 0, 5, 10)).end_line, 2);
}

#[test]
fn line_motions_multibyte() {
    let lines = vec!["  αβγ".to_string()];
    assert_eq!(motion_caret(&ctx(&lines, 0, 5)).end_col, 2);
    assert_eq!(motion_dollar(&ctx(&lines, 0, 0)).end_col, 4);
    assert_eq!(motion_0(&ctx(&lines, 0, 5)).end_col, 0);
}
