//! Tokenizer / parser implementation for LSP snippets.

use crate::error::{Error, Result};

use super::ast::Element;
use super::choice::ChoiceParser;
use super::escape::unescape_text;
use super::transform::TransformParser;

pub(crate) struct Parser<'a> {
    pub(crate) input: &'a str,
    pub(crate) pos: usize,
}

impl<'a> Parser<'a> {
    pub(crate) fn new(input: &'a str) -> Self {
        Self { input, pos: 0 }
    }

    pub(crate) fn parse(mut self) -> Result<Vec<Element>> {
        self.parse_elements()
    }

    pub(crate) fn peek(&self) -> Option<char> {
        self.input[self.pos..].chars().next()
    }

    pub(crate) fn advance(&mut self) -> Option<char> {
        let ch = self.peek()?;
        self.pos += ch.len_utf8();
        Some(ch)
    }

    pub(crate) fn at_end(&self) -> bool {
        self.pos >= self.input.len()
    }

    fn parse_elements(&mut self) -> Result<Vec<Element>> {
        let mut elements = Vec::new();
        while !self.at_end() {
            elements.push(self.parse_element()?);
        }
        Ok(elements)
    }

    fn parse_element(&mut self) -> Result<Element> {
        if self.peek() == Some('$') {
            self.advance(); // consume '$'
            self.parse_dollar_element()
        } else {
            self.parse_text()
        }
    }

    fn parse_text(&mut self) -> Result<Element> {
        let start = self.pos;
        let mut escaped = false;

        while !self.at_end() {
            match self.peek() {
                Some('\\') => {
                    escaped = !escaped;
                    self.advance();
                }
                Some('$') if !escaped => break,
                Some(_) => {
                    escaped = false;
                    self.advance();
                }
                None => break,
            }
        }

        let text = &self.input[start..self.pos];
        Ok(Element::Text(unescape_text(text)))
    }

    fn parse_dollar_element(&mut self) -> Result<Element> {
        if self.peek() == Some('{') {
            self.advance(); // consume '{'
            self.parse_braced()
        } else {
            self.parse_simple_number_or_variable()
        }
    }

    fn parse_simple_number_or_variable(&mut self) -> Result<Element> {
        let start = self.pos;
        if let Some(ch) = self.peek()
            && ch.is_ascii_digit()
        {
            let id = self.parse_u32()?;
            return Ok(Element::TabStop {
                id,
                placeholder: vec![Element::Text(id.to_string())],
            });
        }

        let name = self.parse_identifier();
        if name.is_empty() {
            return Err(Error::InvalidSyntax(
                start,
                "expected number or variable name after '$'".into(),
            ));
        }
        Ok(Element::Variable {
            name,
            default: None,
            transform: None,
        })
    }

    fn parse_braced(&mut self) -> Result<Element> {
        let start = self.pos;

        if let Some(ch) = self.peek()
            && ch.is_ascii_digit()
        {
            let id = self.parse_u32()?;
            return self.parse_after_number(id, start);
        }

        let name = self.parse_identifier();
        if name.is_empty() {
            return Err(Error::InvalidSyntax(
                start,
                "expected number or variable name inside ${...}".into(),
            ));
        }
        self.parse_after_variable(name, start)
    }

    fn parse_after_number(&mut self, id: u32, start: usize) -> Result<Element> {
        match self.peek() {
            Some(':') => {
                self.advance(); // consume ':'
                let placeholder = self.parse_elements_until_brace()?;
                Ok(Element::TabStop { id, placeholder })
            }
            Some('|') => {
                self.advance(); // consume '|'
                let options = self.parse_choice_options(start)?;
                Ok(Element::Choice { id, options })
            }

            Some('}') => {
                self.advance(); // consume '}'
                Ok(Element::TabStop {
                    id,
                    placeholder: vec![Element::Text(id.to_string())],
                })
            }
            Some('/') => Err(Error::InvalidSyntax(
                self.pos,
                format!("transforms are not supported on tab stop {id}"),
            )),
            _ => Err(Error::InvalidSyntax(
                self.pos,
                format!("unexpected character after tab stop number {id}"),
            )),
        }
    }

    fn parse_after_variable(&mut self, name: String, start: usize) -> Result<Element> {
        match self.peek() {
            Some(':') => {
                self.advance(); // consume ':'
                let default = self.parse_elements_until_brace()?;
                Ok(Element::Variable {
                    name,
                    default: Some(default),
                    transform: None,
                })
            }
            Some('/') => {
                self.advance(); // consume '/'
                let transform = self.parse_transform(start)?;
                Ok(Element::Variable {
                    name,
                    default: None,
                    transform: Some(transform),
                })
            }
            Some('}') => {
                self.advance(); // consume '}'
                Ok(Element::Variable {
                    name,
                    default: None,
                    transform: None,
                })
            }
            _ => Err(Error::InvalidSyntax(
                self.pos,
                format!("unexpected character after variable '{name}'"),
            )),
        }
    }

    fn parse_elements_until_brace(&mut self) -> Result<Vec<Element>> {
        let mut elements = Vec::new();
        let mut text_buffer = String::new();
        let mut escaped = false;

        while !self.at_end() {
            match self.peek() {
                Some('}') if !escaped => {
                    if !text_buffer.is_empty() {
                        elements.push(Element::Text(unescape_text(&text_buffer)));
                        text_buffer.clear();
                    }
                    self.advance();
                    return Ok(elements);
                }
                Some('$') if !escaped => {
                    if !text_buffer.is_empty() {
                        elements.push(Element::Text(unescape_text(&text_buffer)));
                        text_buffer.clear();
                    }
                    self.advance(); // consume '$'
                    elements.push(self.parse_dollar_element()?);
                }
                Some('\\') => {
                    escaped = !escaped;
                    if let Some(ch) = self.advance() {
                        text_buffer.push(ch);
                    }
                }
                Some(ch) => {
                    escaped = false;
                    self.advance();
                    text_buffer.push(ch);
                }
                None => break,
            }
        }

        Err(Error::UnexpectedEof(self.pos))
    }

    fn parse_u32(&mut self) -> Result<u32> {
        let start = self.pos;
        let mut num = String::new();
        while let Some(ch) = self.peek() {
            if ch.is_ascii_digit() {
                num.push(ch);
                self.advance();
            } else {
                break;
            }
        }
        num.parse::<u32>()
            .map_err(|_| Error::InvalidTabStop(start, num.clone()))
    }

    fn parse_identifier(&mut self) -> String {
        let mut name = String::new();
        while let Some(ch) = self.peek() {
            if ch.is_ascii_alphanumeric() || ch == '_' {
                name.push(ch);
                self.advance();
            } else {
                break;
            }
        }
        name
    }
}

#[cfg(test)]
mod tests;
