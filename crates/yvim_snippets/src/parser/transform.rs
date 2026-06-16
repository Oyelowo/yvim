//! Variable transform parsing.

use crate::error::{Error, Result};

use super::ast::Transform;
use super::tokenize::Parser;

pub(crate) trait TransformParser {
    /// Parse a variable transform of the form `regex/replacement/options}`.
    fn parse_transform(&mut self, start: usize) -> Result<Transform>;
}

impl TransformParser for Parser<'_> {
    fn parse_transform(&mut self, _start: usize) -> Result<Transform> {
        let regex = self.parse_until_unescaped('/')?;
        self.expect('/')?;

        let replacement = self.parse_until_unescaped('/')?;
        self.expect('/')?;

        let options = self.parse_until_unescaped('}')?;
        self.expect('}')?;

        Ok(Transform {
            regex,
            replacement,
            options,
        })
    }
}

pub(crate) trait ParseUntilUnescaped {
    /// Parse until an unescaped terminator and return the consumed text.
    fn parse_until_unescaped(&mut self, terminator: char) -> Result<String>;

    /// Consume the expected character or return an error.
    fn expect(&mut self, expected: char) -> Result<()>;
}

impl ParseUntilUnescaped for Parser<'_> {
    fn parse_until_unescaped(&mut self, terminator: char) -> Result<String> {
        let mut result = String::new();

        while !self.at_end() {
            match self.peek() {
                Some('\\') => {
                    self.advance();
                    if let Some(ch) = self.advance() {
                        if ch == terminator || ch == '\\' {
                            result.push(ch);
                        } else {
                            result.push('\\');
                            result.push(ch);
                        }
                    }
                }
                Some(ch) if ch == terminator => break,
                Some(ch) => {
                    self.advance();
                    result.push(ch);
                }
                None => break,
            }
        }

        Ok(result)
    }

    fn expect(&mut self, expected: char) -> Result<()> {
        if !self.at_end() && self.peek() == Some(expected) {
            self.advance();
            Ok(())
        } else {
            Err(Error::InvalidSyntax(
                self.pos,
                format!("expected '{expected}'"),
            ))
        }
    }
}
