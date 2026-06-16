use crate::types::{OperatorContext, OperatorError, OperatorResult};

/// Filter the selected text through an external command (`!` in Vim).
///
/// This crate does not spawn external processes, so the function returns
/// [`OperatorError::ExternalCommandNotSupported`] regardless of the command.
pub fn op_filter(
    _ctx: &OperatorContext<'_>,
    _command: &str,
) -> Result<OperatorResult, OperatorError> {
    Err(OperatorError::ExternalCommandNotSupported)
}
