use thiserror::Error;

/// Dashboard errors.
#[derive(Debug, Error)]
pub enum Error {
    /// Generic message.
    #[error("{0}")]
    Message(String),
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_error_display() {
        let err = Error::Message("something went wrong".to_string());
        assert_eq!(err.to_string(), "something went wrong");
    }

    #[test]
    fn test_error_debug() {
        let err = Error::Message("oops".to_string());
        let debug = format!("{err:?}");
        assert!(debug.contains("Message"));
        assert!(debug.contains("oops"));
    }
}
