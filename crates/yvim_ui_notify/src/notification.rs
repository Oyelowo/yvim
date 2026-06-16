use crate::NotifyLevel;
use chrono::{DateTime, Utc};
use std::time::Duration;

/// A single on-screen notification.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Notification {
    /// Unique identifier.
    pub id: u64,
    /// Display message.
    pub message: String,
    /// Severity level.
    pub level: NotifyLevel,
    /// When the notification was created.
    pub timestamp: DateTime<Utc>,
    /// Optional auto-dismiss timeout.
    pub timeout: Option<Duration>,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn notification_fields_are_accessible() {
        let n = Notification {
            id: 42,
            message: "hello".into(),
            level: NotifyLevel::Warn,
            timestamp: Utc::now(),
            timeout: Some(Duration::from_secs(7)),
        };
        assert_eq!(n.id, 42);
        assert_eq!(n.message, "hello");
        assert_eq!(n.level, NotifyLevel::Warn);
        assert_eq!(n.timeout, Some(Duration::from_secs(7)));
    }

    #[test]
    fn clone_preserves_equality() {
        let n = Notification {
            id: 1,
            message: "m".into(),
            level: NotifyLevel::Info,
            timestamp: Utc::now(),
            timeout: None,
        };
        let cloned = n.clone();
        assert_eq!(n, cloned);
    }

    #[test]
    fn equality_ignores_distinct_instances() {
        let now = Utc::now();
        let a = Notification {
            id: 1,
            message: "m".into(),
            level: NotifyLevel::Info,
            timestamp: now,
            timeout: None,
        };
        let b = Notification {
            id: 2,
            message: "m".into(),
            level: NotifyLevel::Info,
            timestamp: now,
            timeout: None,
        };
        assert_ne!(a, b);
    }

    #[test]
    fn qc_notification_round_trips_through_clone() {
        fn prop(id: u64, message: String, level: u8, timeout_secs: u64) -> bool {
            let level = match level % 4 {
                0 => NotifyLevel::Info,
                1 => NotifyLevel::Warn,
                2 => NotifyLevel::Error,
                _ => NotifyLevel::Debug,
            };
            let timeout = if timeout_secs % 10 == 0 {
                None
            } else {
                Some(Duration::from_secs(timeout_secs))
            };
            let n = Notification {
                id,
                message,
                level,
                timestamp: Utc::now(),
                timeout,
            };
            n.clone() == n
        }
        quickcheck::quickcheck(prop as fn(u64, String, u8, u64) -> bool);
    }
}
