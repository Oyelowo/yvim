//! `yvim_ui_notify` — Notification / toast system.

#![warn(missing_docs)]

mod error;
mod level;
mod manager;
mod notification;

pub use error::Error;
pub use level::NotifyLevel;
pub use manager::NotifyManager;
pub use notification::Notification;

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_show_and_dismiss() {
        let mut mgr = NotifyManager::new();
        let id = mgr.show("hello".to_string(), NotifyLevel::Info);
        assert_eq!(mgr.len(), 1);
        assert!(mgr.dismiss(id));
        assert!(mgr.is_empty());
    }

    #[test]
    fn test_dismiss_unknown() {
        let mut mgr = NotifyManager::new();
        assert!(!mgr.dismiss(999));
    }

    #[test]
    fn test_render() {
        let mut mgr = NotifyManager::new();
        mgr.show("test".to_string(), NotifyLevel::Warn);
        let lines = mgr.render(20);
        assert_eq!(lines.len(), 1);
        assert!(lines[0].contains("test"));
    }

    #[test]
    fn test_prune_expired() {
        let mut mgr = NotifyManager::new();
        mgr.show("old".to_string(), NotifyLevel::Debug);
        // Prune should run without panic even when all notifications are recent.
        mgr.prune_expired();
    }

    #[test]
    fn public_reexports_are_available() {
        let _: NotifyManager = NotifyManager::new();
        let _: NotifyLevel = NotifyLevel::Info;
        let _: Error = Error::NotFound;
        let _: Notification = Notification {
            id: 0,
            message: String::new(),
            level: NotifyLevel::Info,
            timestamp: chrono::Utc::now(),
            timeout: None,
        };
    }

    #[test]
    fn error_display_is_human_readable() {
        let err = Error::NotFound;
        assert_eq!(err.to_string(), "notification not found");
    }

    #[test]
    fn full_lifecycle_show_render_dismiss_prune() {
        let mut mgr = NotifyManager::new();
        let id_a = mgr.show("a".into(), NotifyLevel::Info);
        let id_b = mgr.show("b".into(), NotifyLevel::Warn);

        assert_eq!(mgr.render(80).len(), 2);

        assert!(mgr.dismiss(id_a));
        assert_eq!(mgr.len(), 1);
        assert!(!mgr.render(80).iter().any(|line| line.contains("a")));

        mgr.prune_expired();
        assert_eq!(mgr.len(), 1);

        assert!(mgr.dismiss(id_b));
        assert!(mgr.is_empty());
    }

    #[test]
    fn qc_manager_len_tracks_shows_and_dismissals() {
        fn prop(shows: u8, dismiss_every_other: bool) -> bool {
            let mut mgr = NotifyManager::new();
            let mut ids = Vec::new();
            for i in 0..shows {
                let id = mgr.show(format!("n{i}"), NotifyLevel::Info);
                ids.push(id);
            }
            if dismiss_every_other {
                for (idx, id) in ids.iter().enumerate() {
                    if idx % 2 == 0 {
                        mgr.dismiss(*id);
                    }
                }
            }
            let expected_dismissed = if dismiss_every_other {
                (shows as usize + 1) / 2
            } else {
                0
            };
            mgr.len() == ids.len() - expected_dismissed
        }
        quickcheck::quickcheck(prop as fn(u8, bool) -> bool);
    }
}
