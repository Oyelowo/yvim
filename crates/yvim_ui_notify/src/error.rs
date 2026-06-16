use thiserror::Error;

/// Notify errors.
#[derive(Debug, Error)]
pub enum Error {
    /// Notification not found.
    #[error("notification not found")]
    NotFound,
}
