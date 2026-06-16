#![allow(non_snake_case)]
use super::{ctx, ctx_count};
use crate::paragraph::*;

#[test]
fn motion_paragraph_forward_basic() {
    let lines = vec![
        "first".to_string(),
        "para".to_string(),
        "".to_string(),
        "second".to_string(),
        "para".to_string(),
    ];
    assert_eq!(motion_paragraph_forward(&ctx(&lines, 0, 0)).end_line, 3);
}

#[test]
fn motion_paragraph_forward_count() {
    let lines = vec![
        "a".to_string(),
        "".to_string(),
        "b".to_string(),
        "".to_string(),
        "c".to_string(),
    ];
    assert_eq!(
        motion_paragraph_forward(&ctx_count(&lines, 0, 0, 2)).end_line,
        4
    );
}

#[test]
fn motion_paragraph_forward_at_end() {
    let lines = vec!["a".to_string(), "".to_string(), "b".to_string()];
    assert_eq!(motion_paragraph_forward(&ctx(&lines, 2, 0)).end_line, 2);
    assert_eq!(motion_paragraph_forward(&ctx(&lines, 2, 0)).end_col, 0);
}

#[test]
fn motion_paragraph_backward_basic() {
    let lines = vec![
        "first".to_string(),
        "para".to_string(),
        "".to_string(),
        "second".to_string(),
    ];
    assert_eq!(motion_paragraph_backward(&ctx(&lines, 3, 0)).end_line, 1);
    assert_eq!(
        motion_paragraph_backward(&ctx_count(&lines, 3, 0, 2)).end_line,
        0
    );
}

#[test]
fn motion_paragraph_backward_count() {
    let lines = vec![
        "a".to_string(),
        "".to_string(),
        "b".to_string(),
        "".to_string(),
        "c".to_string(),
    ];
    assert_eq!(
        motion_paragraph_backward(&ctx_count(&lines, 4, 0, 2)).end_line,
        0
    );
}

#[test]
fn motion_sentence_forward_basic() {
    let lines = vec!["First. Second. Third.".to_string()];
    assert_eq!(motion_sentence_forward(&ctx(&lines, 0, 0)).end_col, 7);
    assert_eq!(motion_sentence_forward(&ctx(&lines, 0, 7)).end_col, 15);
}

#[test]
fn motion_sentence_forward_multiline() {
    let lines = vec!["First.".to_string(), "Second.".to_string()];
    assert_eq!(motion_sentence_forward(&ctx(&lines, 0, 5)).end_line, 1);
    assert_eq!(motion_sentence_forward(&ctx(&lines, 0, 5)).end_col, 0);
}

#[test]
fn motion_sentence_backward_basic() {
    let lines = vec!["First. Second. Third.".to_string()];
    // Cursor inside the second sentence: moves back to the end of the first.
    assert_eq!(motion_sentence_backward(&ctx(&lines, 0, 12)).end_col, 5);
    // Cursor at the start of the second sentence: moves back to the end of the first.
    assert_eq!(motion_sentence_backward(&ctx(&lines, 0, 7)).end_col, 5);
    // Cursor inside the third sentence: moves back to the end of the second.
    assert_eq!(motion_sentence_backward(&ctx(&lines, 0, 17)).end_col, 13);
}

#[test]
fn motion_sentence_backward_from_start() {
    let lines = vec!["First. Second.".to_string()];
    assert_eq!(motion_sentence_backward(&ctx(&lines, 0, 0)).end_col, 0);
}

#[test]
fn paragraph_motions_empty_buffer() {
    let lines: Vec<String> = vec![];
    assert_eq!(motion_paragraph_forward(&ctx(&lines, 0, 0)).end_line, 0);
    assert_eq!(motion_paragraph_backward(&ctx(&lines, 0, 0)).end_line, 0);
    assert_eq!(motion_sentence_forward(&ctx(&lines, 0, 0)).end_line, 0);
    assert_eq!(motion_sentence_backward(&ctx(&lines, 0, 0)).end_line, 0);
}
