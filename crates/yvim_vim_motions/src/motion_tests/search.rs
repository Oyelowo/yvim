#![allow(non_snake_case)]
use super::{ctx, ctx_count};
use crate::search::*;

#[test]
fn motion_search_forward_basic() {
    let lines = vec!["hello world".to_string()];
    let r = motion_search_forward(&ctx(&lines, 0, 0), "world").unwrap();
    assert_eq!(r.end_col, 6);
}

#[test]
fn motion_search_forward_wraps() {
    let lines = vec!["hello".to_string(), "world".to_string()];
    let r = motion_search_forward(&ctx(&lines, 1, 2), "hello").unwrap();
    assert_eq!(r.end_line, 0);
    assert_eq!(r.end_col, 0);
}

#[test]
fn motion_search_forward_no_match() {
    let lines = vec!["hello".to_string()];
    assert!(motion_search_forward(&ctx(&lines, 0, 0), "xyz").is_none());
}

#[test]
fn motion_search_forward_invalid_regex() {
    let lines = vec!["hello".to_string()];
    assert!(motion_search_forward(&ctx(&lines, 0, 0), "[").is_none());
}

#[test]
fn motion_search_forward_multiline() {
    let lines = vec!["alpha".to_string(), "beta".to_string(), "gamma".to_string()];
    let r = motion_search_forward(&ctx(&lines, 0, 2), "gamma").unwrap();
    assert_eq!(r.end_line, 2);
    assert_eq!(r.end_col, 0);
}

#[test]
fn motion_search_backward_basic() {
    let lines = vec!["hello world".to_string()];
    let r = motion_search_backward(&ctx(&lines, 0, 10), "hello").unwrap();
    assert_eq!(r.end_col, 0);
}

#[test]
fn motion_search_backward_wraps() {
    let lines = vec!["hello".to_string(), "world".to_string()];
    let r = motion_search_backward(&ctx(&lines, 0, 0), "world").unwrap();
    assert_eq!(r.end_line, 1);
    assert_eq!(r.end_col, 0);
}

#[test]
fn motion_search_backward_no_match() {
    let lines = vec!["hello".to_string()];
    assert!(motion_search_backward(&ctx(&lines, 0, 4), "xyz").is_none());
}

#[test]
fn motion_search_backward_invalid_regex() {
    let lines = vec!["hello".to_string()];
    assert!(motion_search_backward(&ctx(&lines, 0, 4), "(").is_none());
}

#[test]
fn motion_search_ignores_count() {
    let lines = vec!["abac".to_string()];
    let r1 = motion_search_forward(&ctx(&lines, 0, 0), "a").unwrap();
    let r2 = motion_search_forward(&ctx_count(&lines, 0, 0, 3), "a").unwrap();
    assert_eq!(r1.end_col, r2.end_col);
}
