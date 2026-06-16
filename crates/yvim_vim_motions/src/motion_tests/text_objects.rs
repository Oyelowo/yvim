#![allow(non_snake_case)]
use super::ctx;
use crate::text_object::*;
use crate::text_object_paragraph::*;

#[test]
fn text_object_word_inner() {
    let lines = vec!["hello world".to_string()];
    let r = text_object_word(&ctx(&lines, 0, 2), true);
    assert_eq!(r.start_col, 0);
    assert_eq!(r.end_col, 4);
    assert!(r.inclusive);
}

#[test]
fn text_object_word_around() {
    let lines = vec!["hello world".to_string()];
    let r = text_object_word(&ctx(&lines, 0, 2), false);
    assert_eq!(r.start_col, 0);
    // Includes one trailing whitespace.
    assert_eq!(r.end_col, 5);
}

#[test]
fn text_object_word_on_punctuation() {
    let lines = vec!["one,two".to_string()];
    let r = text_object_word(&ctx(&lines, 0, 3), true);
    assert_eq!(r.start_col, 3);
    assert_eq!(r.end_col, 3);
}

#[test]
fn text_object_big_word_inner() {
    let lines = vec!["one.two three".to_string()];
    let r = text_object_big_word(&ctx(&lines, 0, 2), true);
    assert_eq!(r.start_col, 0);
    assert_eq!(r.end_col, 6);
}

#[test]
fn text_object_big_word_around() {
    let lines = vec!["one.two three".to_string()];
    let r = text_object_big_word(&ctx(&lines, 0, 2), false);
    assert_eq!(r.start_col, 0);
    assert_eq!(r.end_col, 7);
}

#[test]
fn text_object_line_inner() {
    let lines = vec!["  hello  ".to_string()];
    let r = text_object_line(&ctx(&lines, 0, 4), true);
    assert_eq!(r.start_col, 2);
    assert_eq!(r.end_col, 6);
}

#[test]
fn text_object_line_around() {
    let lines = vec!["  hello  ".to_string()];
    let r = text_object_line(&ctx(&lines, 0, 4), false);
    assert_eq!(r.start_col, 0);
    assert_eq!(r.end_col, 8);
}

#[test]
fn text_object_line_inner_whitespace_only() {
    let lines = vec!["   ".to_string()];
    let r = text_object_line(&ctx(&lines, 0, 1), true);
    assert_eq!(r.start_col, 0);
    assert_eq!(r.end_col, 0);
}

#[test]
fn text_object_line_empty() {
    let lines = vec!["".to_string()];
    let r = text_object_line(&ctx(&lines, 0, 0), true);
    assert_eq!(r.start_col, 0);
    assert_eq!(r.end_col, 0);
}

#[test]
fn text_object_sentence_inner() {
    let lines = vec!["First. Second. Third.".to_string()];
    let r = text_object_sentence(&ctx(&lines, 0, 10), true);
    assert!(r.start_col >= 7);
    assert!(r.end_col <= 12);
}

#[test]
fn text_object_sentence_around() {
    let lines = vec!["First. Second. Third.".to_string()];
    let r = text_object_sentence(&ctx(&lines, 0, 10), false);
    assert_eq!(r.start_col, 7);
    // Includes trailing whitespace/punctuation up to the next sentence start.
    assert_eq!(r.end_col, 14);
}

#[test]
fn text_object_bracket_around() {
    let lines = vec!["(hello world)".to_string()];
    let r = text_object_bracket(&ctx(&lines, 0, 5), '(', ')', false);
    assert_eq!(r.start_col, 0);
    assert_eq!(r.end_col, 12);
}

#[test]
fn text_object_bracket_inner() {
    let lines = vec!["(hello world)".to_string()];
    let r = text_object_bracket(&ctx(&lines, 0, 5), '(', ')', true);
    assert_eq!(r.start_col, 1);
    assert_eq!(r.end_col, 11);
}

#[test]
fn text_object_bracket_adjacent_empty() {
    let lines = vec!["()".to_string()];
    let r = text_object_bracket(&ctx(&lines, 0, 1), '(', ')', true);
    assert_eq!(r.start_col, 1);
    assert_eq!(r.end_col, 1);
}

#[test]
fn text_object_bracket_no_match() {
    let lines = vec!["hello".to_string()];
    let r = text_object_bracket(&ctx(&lines, 0, 2), '(', ')', true);
    assert_eq!(r.start_col, 2);
    assert!(!r.inclusive);
}

#[test]
fn text_object_quote_inner() {
    let lines = vec!["let x = \"hello\";".to_string()];
    let r = text_object_quote(&ctx(&lines, 0, 10), '"', true);
    assert_eq!(r.start_col, 9);
    assert_eq!(r.end_col, 13);
}

#[test]
fn text_object_quote_around() {
    let lines = vec!["let x = \"hello\";".to_string()];
    let r = text_object_quote(&ctx(&lines, 0, 10), '"', false);
    assert_eq!(r.start_col, 8);
    assert_eq!(r.end_col, 14);
}

#[test]
fn text_object_quote_on_opening_quote() {
    let lines = vec!["let x = \"hello\";".to_string()];
    let r = text_object_quote(&ctx(&lines, 0, 8), '"', true);
    assert_eq!(r.start_col, 9);
    assert_eq!(r.end_col, 13);
}

#[test]
fn text_object_quote_no_match() {
    let lines = vec!["hello".to_string()];
    let r = text_object_quote(&ctx(&lines, 0, 2), '"', true);
    assert_eq!(r.start_col, 2);
    assert!(!r.inclusive);
}

#[test]
fn text_object_tag_inner() {
    let lines = vec!["<div>hello world</div>".to_string()];
    let r = text_object_tag(&ctx(&lines, 0, 8), true);
    assert_eq!(r.start_col, 5);
    assert_eq!(r.end_col, 15);
}

#[test]
fn text_object_tag_around() {
    let lines = vec!["<div>hello world</div>".to_string()];
    let r = text_object_tag(&ctx(&lines, 0, 8), false);
    assert_eq!(r.start_col, 0);
    assert_eq!(r.end_col, 21);
}

#[test]
fn text_object_tag_no_match() {
    let lines = vec!["no tags here".to_string()];
    let r = text_object_tag(&ctx(&lines, 0, 5), true);
    assert_eq!(r.start_col, 5);
    assert!(!r.inclusive);
}

#[test]
fn text_object_paragraph_inner() {
    let lines = vec![
        "first".to_string(),
        "second".to_string(),
        "".to_string(),
        "third".to_string(),
    ];
    let r = text_object_paragraph(&ctx(&lines, 1, 0), true);
    assert_eq!(r.start_line, 0);
    assert_eq!(r.end_line, 1);
    assert!(r.linewise);
}

#[test]
fn text_object_paragraph_around() {
    let lines = vec![
        "".to_string(),
        "first".to_string(),
        "second".to_string(),
        "".to_string(),
        "third".to_string(),
    ];
    let r = text_object_paragraph(&ctx(&lines, 2, 0), false);
    assert_eq!(r.start_line, 0);
    assert_eq!(r.end_line, 3);
}

#[test]
fn text_object_multibyte_word() {
    let lines = vec!["αβγ δεζ".to_string()];
    let r = text_object_word(&ctx(&lines, 0, 1), true);
    assert_eq!(r.start_col, 0);
    assert_eq!(r.end_col, 2);
}
