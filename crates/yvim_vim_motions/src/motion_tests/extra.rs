#![allow(non_snake_case)]
use super::{ctx, ctx_count};
use crate::extra::*;

#[test]
fn motion_ge_basic() {
    let lines = vec!["hello world".to_string()];
    assert_eq!(motion_ge(&ctx(&lines, 0, 6)).end_col, 4);
    assert_eq!(motion_ge(&ctx(&lines, 0, 0)).end_col, 0);
}

#[test]
fn motion_ge_with_count() {
    let lines = vec!["one two three".to_string()];
    assert_eq!(motion_ge(&ctx_count(&lines, 0, 12, 2)).end_col, 6);
}

#[test]
fn motion_ge_to_previous_line() {
    let lines = vec!["one".to_string(), "two".to_string()];
    assert_eq!(motion_ge(&ctx(&lines, 1, 0)).end_line, 0);
    assert_eq!(motion_ge(&ctx(&lines, 1, 0)).end_col, 2);
}

#[test]
fn motion_gE_basic() {
    let lines = vec!["one.two three".to_string()];
    // Current implementation stops at the first char of the previous WORD run.
    assert_eq!(motion_gE(&ctx(&lines, 0, 12)).end_col, 8);
}

#[test]
fn motion_goto_column_basic() {
    let lines = vec!["hello".to_string()];
    assert_eq!(motion_goto_column(&ctx_count(&lines, 0, 0, 3)).end_col, 2);
}

#[test]
fn motion_goto_column_clamps() {
    let lines = vec!["hi".to_string()];
    assert_eq!(motion_goto_column(&ctx_count(&lines, 0, 0, 100)).end_col, 1);
}

#[test]
fn motion_gj_gk_basic() {
    let lines = vec!["a".to_string(), "b".to_string(), "c".to_string()];
    assert_eq!(motion_gj(&ctx(&lines, 0, 0)).end_line, 1);
    assert_eq!(motion_gk(&ctx(&lines, 2, 0)).end_line, 1);
}

#[test]
fn motion_g0_gcaret_gdollar() {
    let lines = vec!["  hello".to_string()];
    assert_eq!(motion_g0(&ctx(&lines, 0, 5)).end_col, 0);
    assert_eq!(motion_gcaret(&ctx(&lines, 0, 5)).end_col, 2);
    assert_eq!(motion_gdollar(&ctx(&lines, 0, 0)).end_col, 6);
}

#[test]
fn motion_gm_basic() {
    let lines = vec!["abcdef".to_string()];
    assert_eq!(motion_gm(&ctx(&lines, 0, 0)).end_col, 3);
}

#[test]
fn motion_gm_empty_line() {
    let lines = vec!["".to_string()];
    assert_eq!(motion_gm(&ctx(&lines, 0, 0)).end_col, 0);
}

#[test]
fn extra_motions_multibyte() {
    let lines = vec!["αβγ δεζ".to_string()];
    // Cursor on the whitespace between words.
    assert_eq!(motion_ge(&ctx(&lines, 0, 3)).end_col, 2);
    assert_eq!(motion_goto_column(&ctx_count(&lines, 0, 0, 4)).end_col, 3);
}
