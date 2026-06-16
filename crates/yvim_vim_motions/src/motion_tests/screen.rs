#![allow(non_snake_case)]
use super::{ctx, ctx_count, ctx_screen};
use crate::screen::*;

#[test]
fn motion_gg_basic() {
    let lines: Vec<String> = (0..10).map(|i| format!("line{i}")).collect();
    assert_eq!(motion_gg(&ctx(&lines, 5, 0)).end_line, 0);
    assert!(motion_gg(&ctx(&lines, 5, 0)).linewise);
}

#[test]
fn motion_gg_with_count() {
    let lines: Vec<String> = (0..10).map(|i| format!("line{i}")).collect();
    assert_eq!(motion_gg(&ctx_count(&lines, 5, 0, 3)).end_line, 2);
    assert_eq!(motion_gg(&ctx_count(&lines, 5, 0, 100)).end_line, 9);
}

#[test]
fn motion_G_basic() {
    let lines: Vec<String> = (0..10).map(|i| format!("line{i}")).collect();
    assert_eq!(motion_G(&ctx(&lines, 0, 0)).end_line, 9);
}

#[test]
fn motion_G_with_count() {
    let lines: Vec<String> = (0..10).map(|i| format!("line{i}")).collect();
    assert_eq!(motion_G(&ctx_count(&lines, 0, 0, 5)).end_line, 4);
    assert_eq!(motion_G(&ctx_count(&lines, 0, 0, 100)).end_line, 9);
}

#[test]
fn motion_H_viewport_basic() {
    let lines: Vec<String> = (0..10).map(|i| format!("line{i}")).collect();
    let c = ctx_screen(&lines, 5, 0, 4, 2);
    assert_eq!(motion_H(&c).end_line, 2);
}

#[test]
fn motion_M_viewport_basic() {
    let lines: Vec<String> = (0..10).map(|i| format!("line{i}")).collect();
    let c = ctx_screen(&lines, 5, 0, 4, 2);
    assert_eq!(motion_M(&c).end_line, 4);
}

#[test]
fn motion_L_viewport_basic() {
    let lines: Vec<String> = (0..10).map(|i| format!("line{i}")).collect();
    let c = ctx_screen(&lines, 5, 0, 4, 2);
    assert_eq!(motion_L(&c).end_line, 5);
}

#[test]
fn motion_H_without_viewport_defaults_to_top() {
    let lines: Vec<String> = (0..10).map(|i| format!("line{i}")).collect();
    assert_eq!(motion_H(&ctx(&lines, 5, 0)).end_line, 0);
}

#[test]
fn motion_L_without_viewport_defaults_to_bottom() {
    let lines: Vec<String> = (0..10).map(|i| format!("line{i}")).collect();
    assert_eq!(motion_L(&ctx(&lines, 5, 0)).end_line, 9);
}

#[test]
fn motion_percent_jumps_to_line() {
    let lines: Vec<String> = (0..100).map(|i| format!("line{i}")).collect();
    assert_eq!(motion_percent(&ctx_count(&lines, 0, 0, 50)).end_line, 49);
    assert_eq!(motion_percent(&ctx_count(&lines, 0, 0, 0)).end_line, 0);
    assert_eq!(motion_percent(&ctx_count(&lines, 0, 0, 100)).end_line, 99);
}

#[test]
fn motion_percent_matches_bracket() {
    let lines = vec!["(hello (world))".to_string()];
    // count must be 0 (or >100) to trigger bracket matching.
    assert_eq!(motion_percent(&ctx_count(&lines, 0, 0, 0)).end_col, 14);
    assert_eq!(motion_percent(&ctx_count(&lines, 0, 14, 0)).end_col, 0);
}

#[test]
fn motion_percent_nested_brackets() {
    let lines = vec!["((hello))".to_string()];
    assert_eq!(motion_percent(&ctx_count(&lines, 0, 0, 0)).end_col, 8);
    assert_eq!(motion_percent(&ctx_count(&lines, 0, 8, 0)).end_col, 0);
    assert_eq!(motion_percent(&ctx_count(&lines, 0, 1, 0)).end_col, 7);
}

#[test]
fn motion_percent_no_bracket_stays() {
    let lines = vec!["hello".to_string()];
    let r = motion_percent(&ctx_count(&lines, 0, 2, 0));
    assert_eq!(r.end_col, 2);
    assert!(!r.inclusive);
}

#[test]
fn motion_percent_unmatched_bracket() {
    let lines = vec!["(hello".to_string()];
    let r = motion_percent(&ctx(&lines, 0, 0));
    assert_eq!(r.end_col, 0);
    assert!(!r.inclusive);
}

#[test]
fn screen_motions_empty_buffer() {
    let lines: Vec<String> = vec![];
    assert_eq!(motion_gg(&ctx(&lines, 0, 0)).end_line, 0);
    assert_eq!(motion_G(&ctx(&lines, 0, 0)).end_line, 0);
    assert_eq!(motion_H(&ctx(&lines, 0, 0)).end_line, 0);
    assert_eq!(motion_M(&ctx(&lines, 0, 0)).end_line, 0);
    assert_eq!(motion_L(&ctx(&lines, 0, 0)).end_line, 0);
}
