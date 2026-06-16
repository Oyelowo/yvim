/// Severity level of a notification.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum NotifyLevel {
    /// Informational message.
    Info,
    /// Warning message.
    Warn,
    /// Error message.
    Error,
    /// Debug message.
    Debug,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn variants_are_distinct() {
        assert_ne!(NotifyLevel::Info, NotifyLevel::Warn);
        assert_ne!(NotifyLevel::Warn, NotifyLevel::Error);
        assert_ne!(NotifyLevel::Error, NotifyLevel::Debug);
        assert_ne!(NotifyLevel::Debug, NotifyLevel::Info);
    }

    #[test]
    fn clone_copy_and_hash_work() {
        use std::collections::HashSet;
        let mut set = HashSet::new();
        set.insert(NotifyLevel::Info);
        set.insert(NotifyLevel::Warn);
        set.insert(NotifyLevel::Error);
        set.insert(NotifyLevel::Debug);
        assert_eq!(set.len(), 4);
        let copied = NotifyLevel::Info;
        assert!(set.contains(&copied));
    }

    #[test]
    fn qc_level_from_modulo_is_well_defined() {
        fn prop(level: u8) -> bool {
            let _ = match level % 4 {
                0 => NotifyLevel::Info,
                1 => NotifyLevel::Warn,
                2 => NotifyLevel::Error,
                _ => NotifyLevel::Debug,
            };
            true
        }
        quickcheck::quickcheck(prop as fn(u8) -> bool);
    }
}
