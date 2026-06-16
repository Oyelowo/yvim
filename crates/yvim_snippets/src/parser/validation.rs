//! Validation for parsed snippets.

use std::collections::HashSet;

use crate::error::{Error, Result};

use super::ast::{Element, Snippet};

/// Validate a parsed snippet.
///
/// Currently checks that no tab stop contains itself (directly or through
/// nested placeholders/variables), which would create an infinite expansion
/// loop.
pub(crate) fn validate(snippet: &Snippet) -> Result<()> {
    detect_cycles(&snippet.elements, &mut HashSet::new())
}

fn detect_cycles(elements: &[Element], ancestors: &mut HashSet<u32>) -> Result<()> {
    for el in elements {
        match el {
            Element::TabStop { id, placeholder } => {
                if !ancestors.insert(*id) {
                    return Err(Error::InvalidSyntax(
                        0,
                        format!("tab stop {id} contains itself"),
                    ));
                }
                detect_cycles(placeholder, ancestors)?;
                ancestors.remove(id);
            }
            Element::Choice { .. } => {}
            Element::Variable { default, .. } => {
                if let Some(def) = default {
                    detect_cycles(def, ancestors)?;
                }
            }
            Element::Text(_) => {}
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::super::ast::Snippet;
    use crate::Error;

    #[test]
    fn self_containing_tab_stop_is_rejected() {
        let result = Snippet::parse("${1:${1:inner}}");
        assert!(matches!(result, Err(Error::InvalidSyntax(_, _))));
    }

    #[test]
    fn direct_self_containing_tab_stop_is_rejected() {
        let result = Snippet::parse("${1:$1}");
        assert!(matches!(result, Err(Error::InvalidSyntax(_, _))));
    }

    #[test]
    fn cycle_through_nested_tab_stops_is_rejected() {
        let result = Snippet::parse("${1:${2:${1:inner}}}");
        assert!(matches!(result, Err(Error::InvalidSyntax(_, _))));
    }

    #[test]
    fn cycle_through_variable_default_is_rejected() {
        let result = Snippet::parse("${1:${TM_X:$1}}");
        assert!(matches!(result, Err(Error::InvalidSyntax(_, _))));
    }

    #[test]
    fn no_cycle_for_mirrored_tab_stops() {
        let result = Snippet::parse("${1:foo} ${1:bar}");
        assert!(result.is_ok());
    }

    #[test]
    fn no_cycle_for_reused_placeholder_id() {
        // Re-using an id inside a different placeholder branch is allowed.
        let result = Snippet::parse("${1:${2:foo}} ${1:${2:bar}}");
        assert!(result.is_ok());
    }

    #[test]
    fn sibling_tab_stops_with_same_id_allowed() {
        let result = Snippet::parse("${1:a} $1 ${1:b}");
        assert!(result.is_ok());
    }
}
