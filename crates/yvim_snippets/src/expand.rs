//! Snippet expansion: render parsed snippets to text with tracked tab stops.

use regex::RegexBuilder;

use crate::error::{Error, Result};
use crate::parser::{Element, Snippet, Transform};

/// Information about a single tab stop in the expanded text.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TabStop {
    /// Tab stop id (0 = final cursor position).
    pub id: u32,
    /// Start byte offset in the expanded text.
    pub start: usize,
    /// End byte offset in the expanded text.
    ///
    /// For a tab stop that mirrors another, this range is one of possibly
    /// several ranges sharing the same id.
    pub end: usize,
    /// The placeholder text that occupies this range.
    pub placeholder: String,
}

/// The result of expanding a snippet.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ExpandedSnippet {
    /// Final text to insert.
    pub text: String,
    /// Tab stops sorted by id (except 0 which comes last). Mirrored tab stops
    /// share the same id and appear in document order.
    pub tab_stops: Vec<TabStop>,
}

/// A function that resolves variable names to their values.
pub type VariableResolver = dyn Fn(&str) -> Option<String>;

impl ExpandedSnippet {
    /// Expand a parsed snippet into text and tab stop metadata.
    ///
    /// The `resolver` is called for every variable (e.g. `TM_FILENAME`).
    /// If it returns `None`, the variable's default value (if any) is used,
    /// otherwise the variable reference is left as-is.
    ///
    /// # Errors
    ///
    /// Returns [`Error::InvalidRegex`] if a transform contains an invalid regex.
    pub fn expand(snippet: &Snippet, resolver: &VariableResolver) -> Result<Self> {
        let mut ctx = ExpandCtx::new(resolver);
        ctx.expand_elements(&snippet.elements)?;
        ctx.finish()
    }

    /// Convenience: parse and expand in one step.
    ///
    /// # Errors
    ///
    /// Propagates parse or expansion errors.
    pub fn parse_and_expand(input: &str, resolver: &VariableResolver) -> Result<Self> {
        let snippet = Snippet::parse(input)?;
        Self::expand(&snippet, resolver)
    }
}

struct ExpandCtx<'a> {
    text: String,
    tab_stops: Vec<TabStop>,
    resolver: &'a VariableResolver,
}

impl<'a> ExpandCtx<'a> {
    fn new(resolver: &'a VariableResolver) -> Self {
        Self {
            text: String::new(),
            tab_stops: Vec::new(),
            resolver,
        }
    }

    fn expand_elements(&mut self, elements: &[Element]) -> Result<()> {
        for el in elements {
            self.expand_element(el)?;
        }
        Ok(())
    }

    fn expand_element(&mut self, element: &Element) -> Result<()> {
        match element {
            Element::Text(t) => self.text.push_str(t),
            Element::TabStop { id, placeholder } => {
                let start = self.text.len();
                self.expand_elements(placeholder)?;
                let end = self.text.len();
                let placeholder_text = self.text[start..end].to_string();
                self.tab_stops.push(TabStop {
                    id: *id,
                    start,
                    end,
                    placeholder: placeholder_text,
                });
            }
            Element::Choice { id, options } => {
                // Default to the first option as placeholder text
                let start = self.text.len();
                let choice_text = options.first().cloned().unwrap_or_default();
                self.text.push_str(&choice_text);
                let end = self.text.len();
                self.tab_stops.push(TabStop {
                    id: *id,
                    start,
                    end,
                    placeholder: choice_text,
                });
            }
            Element::Variable {
                name,
                default,
                transform,
            } => {
                let value = (self.resolver)(name.as_str());
                let resolved = match (&value, default) {
                    (Some(v), _) => v.clone(),
                    (None, Some(def)) => {
                        let offset = self.text.len();
                        let mut sub = ExpandCtx::new(self.resolver);
                        sub.expand_elements(def)?;
                        let sub_result = sub.finish()?;
                        // A transform rewrites the resolved text, making tab stop
                        // offsets impossible to preserve trivially. Keep them only
                        // when no transform is present.
                        if transform.is_none() {
                            self.tab_stops
                                .extend(sub_result.tab_stops.into_iter().map(|ts| TabStop {
                                    id: ts.id,
                                    start: ts.start + offset,
                                    end: ts.end + offset,
                                    placeholder: ts.placeholder,
                                }));
                        }
                        sub_result.text
                    }
                    (None, None) => format!("${{{name}}}"),
                };

                let final_text = if let Some(t) = transform {
                    apply_transform(&resolved, t)?
                } else {
                    resolved
                };
                self.text.push_str(&final_text);
            }
        }
        Ok(())
    }

    fn finish(mut self) -> Result<ExpandedSnippet> {
        // Sort tab stops: by id ascending, but move id 0 to the end.
        // Preserve document order for tab stops with the same id (mirrors).
        self.tab_stops.sort_by(|a, b| {
            let key = |t: &TabStop| (t.id == 0, t.id, t.start);
            key(a).cmp(&key(b))
        });

        Ok(ExpandedSnippet {
            text: self.text,
            tab_stops: self.tab_stops,
        })
    }
}

fn apply_transform(value: &str, transform: &Transform) -> Result<String> {
    let mut builder = RegexBuilder::new(&transform.regex);
    builder.case_insensitive(transform.options.contains('i'));
    builder.multi_line(transform.options.contains('m'));
    builder.dot_matches_new_line(transform.options.contains('s'));
    let regex = builder
        .build()
        .map_err(|e| Error::InvalidRegex(e.to_string()))?;

    let global = transform.options.contains('g');
    let replacement = unescape_replacement(&transform.replacement);

    if global {
        Ok(regex.replace_all(value, replacement.as_str()).to_string())
    } else {
        Ok(regex.replace(value, replacement.as_str()).to_string())
    }
}

/// Pass the replacement string through to the regex engine.
///
/// The regex crate already understands `$n` and `${n}` capture references.
/// We keep this helper so future LSP-specific replacement escaping has a
/// single place to live.
fn unescape_replacement(s: &str) -> String {
    s.to_string()
}

#[cfg(test)]
mod tests;
