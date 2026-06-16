//! Error types for the profiler.

use thiserror::Error;

/// Errors that can occur during profiling operations.
#[derive(Debug, Error, Clone, PartialEq, Eq)]
pub enum Error {
    /// A timer with this name was already started and not yet ended.
    #[error("timer '{0}' is already active")]
    TimerAlreadyActive(String),
    /// Attempted to end a timer that was never started.
    #[error("timer '{0}' was not started")]
    TimerNotStarted(String),
}

/// Convenience type alias for profiler results.
pub type Result<T> = std::result::Result<T, Error>;

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_error_clone_and_eq() {
        let a = Error::TimerAlreadyActive("x".into());
        let b = Error::TimerNotStarted("x".into());
        assert_eq!(a.clone(), a);
        assert_eq!(b.clone(), b);
        assert_ne!(a, b);

        let a2 = Error::TimerAlreadyActive("x".into());
        assert_eq!(a, a2);

        let a3 = Error::TimerAlreadyActive("y".into());
        assert_ne!(a, a3);
    }

    #[test]
    fn test_error_display() {
        let e = Error::TimerAlreadyActive("foo".into());
        assert_eq!(e.to_string(), "timer 'foo' is already active");

        let e = Error::TimerNotStarted("bar".into());
        assert_eq!(e.to_string(), "timer 'bar' was not started");
    }
}
