#![allow(non_snake_case)]
use super::{ctx, ctx_count};
use crate::character::*;

#[test]
fn motion_h_basic() {
    let lines = vec!["hello".to_string()];
    assert_eq!(motion_h(&ctx(&lines, 0, 4)).end_col, 3);
    assert_eq!(motion_h(&ctx(&lines, 0, 0)).end_col, 0);
}

#[test]
fn motion_h_with_count() {
    let lines = vec!["hello".to_string()];
    assert_eq!(motion_h(&ctx_count(&lines, 0, 4, 2)).end_col, 2);
    assert_eq!(motion_h(&ctx_count(&lines, 0, 1, 5)).end_col, 0);
}

#[test]
fn motion_l_basic() {
    let lines = vec!["hello".to_string()];
    assert_eq!(motion_l(&ctx(&lines, 0, 0)).end_col, 1);
    assert_eq!(motion_l(&ctx(&lines, 0, 4)).end_col, 4);
}

#[test]
fn motion_l_with_count() {
    let lines = vec!["hello".to_string()];
    assert_eq!(motion_l(&ctx_count(&lines, 0, 0, 3)).end_col, 3);
    assert_eq!(motion_l(&ctx_count(&lines, 0, 3, 5)).end_col, 4);
}

#[test]
fn motion_l_empty_line() {
    let lines = vec!["".to_string()];
    assert_eq!(motion_l(&ctx(&lines, 0, 0)).end_col, 0);
}

#[test]
fn motion_j_basic() {
    let lines = vec!["a".to_string(), "b".to_string(), "c".to_string()];
    assert_eq!(motion_j(&ctx(&lines, 0, 0)).end_line, 1);
    assert_eq!(motion_j(&ctx(&lines, 2, 0)).end_line, 2);
}

#[test]
fn motion_j_with_count() {
    let lines = vec!["a".to_string(), "b".to_string(), "c".to_string()];
    assert_eq!(motion_j(&ctx_count(&lines, 0, 0, 5)).end_line, 2);
}

#[test]
fn motion_k_basic() {
    let lines = vec!["a".to_string(), "b".to_string(), "c".to_string()];
    assert_eq!(motion_k(&ctx(&lines, 2, 0)).end_line, 1);
    assert_eq!(motion_k(&ctx(&lines, 0, 0)).end_line, 0);
}

#[test]
fn motion_k_with_count() {
    let lines = vec!["a".to_string(), "b".to_string(), "c".to_string()];
    assert_eq!(motion_k(&ctx_count(&lines, 2, 0, 5)).end_line, 0);
}

#[test]
fn motion_j_preserves_column() {
    let lines = vec!["hello world".to_string(), "x".to_string()];
    let r = motion_j(&ctx(&lines, 0, 5));
    assert_eq!(r.end_line, 1);
    assert_eq!(r.end_col, 5);
}

#[test]
fn character_motions_multibyte() {
    let lines = vec!["αβγδ".to_string()];
    assert_eq!(motion_l(&ctx(&lines, 0, 0)).end_col, 1);
    assert_eq!(motion_l(&ctx_count(&lines, 0, 0, 3)).end_col, 3);
    assert_eq!(motion_h(&ctx(&lines, 0, 3)).end_col, 2);
}
