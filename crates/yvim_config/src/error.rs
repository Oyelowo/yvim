//! Error types for configuration loading and parsing.

/// Errors that can occur while working with configuration.
#[derive(thiserror::Error, Clone, Debug, PartialEq, Eq)]
pub enum ConfigError {
    /// IO error reading a config file.
    #[error("IO error: {0}")]
    Io(String),
    /// Parse error in config content.
    #[error("Parse error: {0}")]
    Parse(String),
}

impl From<std::io::Error> for ConfigError {
    fn from(e: std::io::Error) -> Self {
        ConfigError::Io(e.to_string())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_from_io_error() {
        let io_err = std::io::Error::new(std::io::ErrorKind::NotFound, "file missing");
        let err: ConfigError = io_err.into();
        assert!(matches!(err, ConfigError::Io(_)));
        assert!(err.to_string().contains("file missing"));
    }

    #[test]
    fn test_config_error_clone_and_eq() {
        let e1 = ConfigError::Parse("oops".into());
        let e2 = e1.clone();
        assert_eq!(e1, e2);
    }
}
