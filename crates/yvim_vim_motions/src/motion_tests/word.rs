#![allow(non_snake_case)]
use super::{ctx, ctx_count};
use crate::word::*;

#[test]
fn motion_w_basic() {
    let lines = vec!["one two three".to_string()];
    assert_eq!(motion_w(&ctx(&lines, 0, 0)).end_col, 4);
    assert_eq!(motion_w(&ctx(&lines, 0, 4)).end_col, 8);
}

#[test]
fn motion_w_to_next_line() {
    let lines = vec!["one ".to_string(), "two".to_string()];
    assert_eq!(motion_w(&ctx(&lines, 0, 3)).end_col, 0);
    assert_eq!(motion_w(&ctx(&lines, 0, 3)).end_line, 1);
}

#[test]
fn motion_w_punctuation_boundary() {
    let lines = vec!["one,two".to_string()];
    assert_eq!(motion_w(&ctx(&lines, 0, 0)).end_col, 3);
    assert_eq!(motion_w(&ctx(&lines, 0, 3)).end_col, 4);
}

#[test]
fn motion_b_basic() {
    let lines = vec!["one two three".to_string()];
    assert_eq!(motion_b(&ctx(&lines, 0, 8)).end_col, 4);
    assert_eq!(motion_b(&ctx(&lines, 0, 4)).end_col, 0);
}

#[test]
fn motion_b_to_previous_line() {
    let lines = vec!["one".to_string(), "two".to_string()];
    assert_eq!(motion_b(&ctx(&lines, 1, 0)).end_line, 0);
    assert_eq!(motion_b(&ctx(&lines, 1, 0)).end_col, 2);
}

#[test]
fn motion_e_basic() {
    let lines = vec!["one two three".to_string()];
    assert_eq!(motion_e(&ctx(&lines, 0, 0)).end_col, 2);
    assert_eq!(motion_e(&ctx(&lines, 0, 3)).end_col, 6);
}

#[test]
fn motion_e_to_next_line() {
    let lines = vec!["one".to_string(), "two".to_string()];
    // Cursor must be past the last character to wrap to the next line.
    assert_eq!(motion_e(&ctx(&lines, 0, 3)).end_line, 1);
    assert_eq!(motion_e(&ctx(&lines, 0, 3)).end_col, 0);
}

#[test]
fn motion_w_count_overflow() {
    let lines = vec!["one two".to_string()];
    assert_eq!(motion_w(&ctx_count(&lines, 0, 0, 10)).end_col, 7);
}

#[test]
fn motion_b_count_overflow() {
    let lines = vec!["one two".to_string()];
    assert_eq!(motion_b(&ctx_count(&lines, 0, 7, 10)).end_col, 0);
}

#[test]
fn motion_W_skips_punctuation() {
    let lines = vec!["one.two,two three".to_string()];
    assert_eq!(motion_W(&ctx(&lines, 0, 0)).end_col, 12);
}

#[test]
fn motion_B_skips_punctuation() {
    let lines = vec!["one.two two".to_string()];
    // With count 2 we move over the current WORD and the whitespace to the
    // start of the previous WORD.
    assert_eq!(motion_B(&ctx_count(&lines, 0, 10, 2)).end_col, 0);
}

#[test]
fn motion_E_skips_punctuation() {
    let lines = vec!["one.two three".to_string()];
    assert_eq!(motion_E(&ctx(&lines, 0, 0)).end_col, 6);
}

#[test]
fn word_motions_on_whitespace_only_line() {
    let lines = vec!["   ".to_string()];
    assert_eq!(motion_w(&ctx(&lines, 0, 0)).end_col, 3);
    assert_eq!(motion_W(&ctx(&lines, 0, 0)).end_col, 3);
    assert_eq!(motion_b(&ctx(&lines, 0, 3)).end_col, 0);
    assert_eq!(motion_B(&ctx(&lines, 0, 3)).end_col, 0);
    assert_eq!(motion_e(&ctx(&lines, 0, 0)).end_col, 2);
    assert_eq!(motion_E(&ctx(&lines, 0, 0)).end_col, 2);
}

#[test]
fn word_motions_multibyte() {
    let lines = vec!["αβγ δεζ".to_string()];
    assert_eq!(motion_w(&ctx(&lines, 0, 0)).end_col, 4);
    assert_eq!(motion_e(&ctx(&lines, 0, 0)).end_col, 2);
    assert_eq!(motion_b(&ctx(&lines, 0, 6)).end_col, 4);
}
