use thiserror::Error;

/// Popup errors.
#[derive(Debug, Error)]
pub enum Error {
    /// Invalid dimensions.
    #[error("invalid popup dimensions")]
    InvalidDimensions,
}
