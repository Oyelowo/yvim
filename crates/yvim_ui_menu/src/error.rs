use thiserror::Error;

/// Menu errors.
#[derive(Debug, Error)]
pub enum Error {
    /// Invalid selection.
    #[error("invalid selection")]
    InvalidSelection,
}
