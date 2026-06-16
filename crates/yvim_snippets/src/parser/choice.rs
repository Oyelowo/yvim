//! Choice option parsing.

use crate::error::{Error, Result};

use super::tokenize::Parser;

pub(crate) trait ChoiceParser {
    /// Parse the comma-separated options inside `${id|...|}`.
    fn parse_choice_options(&mut self, start: usize) -> Result<Vec<String>>;
}

impl ChoiceParser for Parser<'_> {
    fn parse_choice_options(&mut self, start: usize) -> Result<Vec<String>> {
        let mut options = Vec::new();
        let mut current = String::new();

        while !self.at_end() {
            match self.peek() {
                Some('\\') => {
                    self.advance();
                    if let Some(ch) = self.advance() {
                        match ch {
                            '\\' | '|' | ',' => current.push(ch),
                            _ => {
                                current.push('\\');
                                current.push(ch);
                            }
                        }
                    }
                }
                Some(',') => {
                    self.advance();
                    options.push(current);
                    current = String::new();
                }
                Some('|') => {
                    self.advance();
                    options.push(current);
                    if self.peek() == Some('}') {
                        self.advance();
                    } else {
                        return Err(Error::InvalidSyntax(
                            self.pos,
                            "expected '}' after choice options".into(),
                        ));
                    }
                    if options.iter().all(|o| o.is_empty()) {
                        return Err(Error::EmptyChoice(start));
                    }
                    return Ok(options);
                }
                Some(ch) => {
                    self.advance();
                    current.push(ch);
                }
                None => break,
            }
        }

        Err(Error::UnexpectedEof(start))
    }
}
