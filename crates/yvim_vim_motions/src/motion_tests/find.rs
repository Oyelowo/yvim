#![allow(non_snake_case)]
use super::{ctx, ctx_count};
use crate::find::*;

#[test]
fn motion_f_basic() {
    let lines = vec!["hello world".to_string()];
    assert_eq!(motion_f(&ctx(&lines, 0, 0), 'o').end_col, 4);
    assert_eq!(motion_f(&ctx(&lines, 0, 0), 'z').end_col, 0);
}

#[test]
fn motion_f_count() {
    let lines = vec!["abacabad".to_string()];
    assert_eq!(motion_f(&ctx_count(&lines, 0, 0, 2), 'a').end_col, 4);
    assert_eq!(motion_f(&ctx_count(&lines, 0, 0, 3), 'a').end_col, 6);
}

#[test]
fn motion_f_multibyte_target() {
    let lines = vec!["αβγ αβγ".to_string()];
    assert_eq!(motion_f(&ctx(&lines, 0, 0), 'β').end_col, 1);
}

#[test]
fn motion_F_basic() {
    let lines = vec!["hello world".to_string()];
    assert_eq!(motion_F(&ctx(&lines, 0, 7), 'o').end_col, 4);
    assert_eq!(motion_F(&ctx(&lines, 0, 7), 'z').end_col, 7);
}

#[test]
fn motion_F_count() {
    let lines = vec!["abacabad".to_string()];
    assert_eq!(motion_F(&ctx_count(&lines, 0, 7, 2), 'a').end_col, 4);
}

#[test]
fn motion_t_basic() {
    let lines = vec!["hello world".to_string()];
    assert_eq!(motion_t(&ctx(&lines, 0, 0), 'o').end_col, 3);
    assert_eq!(motion_t(&ctx(&lines, 0, 0), 'h').end_col, 0);
}

#[test]
fn motion_t_count() {
    let lines = vec!["abacabad".to_string()];
    assert_eq!(motion_t(&ctx_count(&lines, 0, 0, 2), 'a').end_col, 3);
}

#[test]
fn motion_T_basic() {
    let lines = vec!["hello world".to_string()];
    assert_eq!(motion_T(&ctx(&lines, 0, 7), 'o').end_col, 5);
    assert_eq!(motion_T(&ctx(&lines, 0, 0), 'h').end_col, 0);
}

#[test]
fn motion_T_count() {
    let lines = vec!["abacabad".to_string()];
    assert_eq!(motion_T(&ctx_count(&lines, 0, 7, 2), 'a').end_col, 5);
}

#[test]
fn find_motions_on_empty_line() {
    let lines = vec!["".to_string()];
    assert_eq!(motion_f(&ctx(&lines, 0, 0), 'x').end_col, 0);
    assert_eq!(motion_F(&ctx(&lines, 0, 0), 'x').end_col, 0);
    assert_eq!(motion_t(&ctx(&lines, 0, 0), 'x').end_col, 0);
    assert_eq!(motion_T(&ctx(&lines, 0, 0), 'x').end_col, 0);
}

#[test]
fn find_motions_preserve_inclusive_flags() {
    let lines = vec!["hello".to_string()];
    assert!(motion_f(&ctx(&lines, 0, 0), 'l').inclusive);
    assert!(!motion_F(&ctx(&lines, 0, 0), 'l').inclusive);
    assert!(motion_t(&ctx(&lines, 0, 0), 'l').inclusive);
    assert!(!motion_T(&ctx(&lines, 0, 0), 'l').inclusive);
}
