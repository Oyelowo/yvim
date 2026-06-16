use crate::types::{OperatorContext, OperatorError, OperatorResult};

/// Create a fold over the selected range.
///
/// Fold state (open/closed) is not managed by this crate, so the buffer text
/// is returned unchanged and the cursor is placed at the start of the range.
pub fn op_fold(ctx: &OperatorContext<'_>) -> Result<OperatorResult, OperatorError> {
    let (sl, sc, _, _, _) = ctx.clamped();
    Ok(OperatorResult {
        new_text: ctx.lines.join("\n"),
        cursor_line: sl,
        cursor_col: sc,
        yanked_text: None,
    })
}

/// Open any fold covering the selected range.
///
/// Like [`op_fold`], this is a stub because fold state lives outside this crate.
pub fn op_fold_open(ctx: &OperatorContext<'_>) -> Result<OperatorResult, OperatorError> {
    op_fold(ctx)
}

/// Close any fold covering the selected range.
///
/// Like [`op_fold`], this is a stub because fold state lives outside this crate.
pub fn op_fold_close(ctx: &OperatorContext<'_>) -> Result<OperatorResult, OperatorError> {
    op_fold(ctx)
}
