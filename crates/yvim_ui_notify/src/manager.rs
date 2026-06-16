use crate::{Notification, NotifyLevel};
use chrono::Utc;
use std::time::Duration;
use yvim_core::{CellAttributes, Color};
use yvim_renderer::Grid;

/// Queue of notifications with auto-dismiss support.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct NotifyManager {
    notifications: Vec<Notification>,
    next_id: u64,
}

impl NotifyManager {
    /// Create an empty manager.
    pub fn new() -> Self {
        Self::default()
    }

    /// Show a new notification.
    ///
    /// Returns the assigned notification ID.
    #[tracing::instrument(level = "debug", skip(self, msg))]
    pub fn show(&mut self, msg: String, level: NotifyLevel) -> u64 {
        let id = self.next_id;
        self.next_id += 1;
        let notification = Notification {
            id,
            message: msg,
            level,
            timestamp: Utc::now(),
            timeout: default_timeout(level),
        };
        tracing::info!(%id, ?level, "showing notification");
        self.notifications.push(notification);
        id
    }

    /// Dismiss a notification by ID.
    pub fn dismiss(&mut self, id: u64) -> bool {
        let before = self.notifications.len();
        self.notifications.retain(|n| n.id != id);
        let removed = before != self.notifications.len();
        if removed {
            tracing::debug!(%id, "dismissed notification");
        }
        removed
    }

    /// Remove all expired notifications.
    pub fn prune_expired(&mut self) {
        let now = Utc::now();
        self.notifications.retain(|n| match n.timeout {
            Some(t) => {
                let elapsed = now.signed_duration_since(n.timestamp);
                let max = chrono::Duration::from_std(t).unwrap_or(chrono::Duration::MAX);
                elapsed < max
            }
            None => true,
        });
    }

    /// Render visible notifications into strings.
    pub fn render(&self, width: usize) -> Vec<String> {
        self.notifications
            .iter()
            .map(|n| {
                let prefix = level_prefix(n.level);
                let text = format!("{} {}", prefix, n.message);
                truncate(&text, width)
            })
            .collect()
    }

    /// Render visible notifications directly into a [`Grid`].
    ///
    /// Notifications are drawn starting at `start_row` and stacked downward.
    /// At most `max_visible` notifications are rendered so they cannot overflow
    /// the screen. Returns the number of rows drawn.
    pub fn render_to_grid(
        &self,
        grid: &mut Grid,
        start_row: usize,
        width: usize,
        max_visible: usize,
    ) -> usize {
        self.render_to_grid_at(grid, start_row, 0, width, max_visible)
    }

    /// Render visible notifications at a specific column.
    ///
    /// This is useful for placing notifications in the top-right corner while
    /// still clipping them to the grid.
    pub fn render_to_grid_at(
        &self,
        grid: &mut Grid,
        start_row: usize,
        start_col: usize,
        width: usize,
        max_visible: usize,
    ) -> usize {
        let visible: Vec<_> = self.notifications.iter().rev().take(max_visible).collect();
        for (i, n) in visible.iter().enumerate() {
            let row = start_row + i;
            if row >= grid.height() {
                break;
            }
            let prefix = level_prefix(n.level);
            let text = format!("{} {}", prefix, n.message);
            let (fg, bg) = level_colors(n.level);
            grid.put_str(
                row,
                start_col,
                &truncate(&text, width),
                fg,
                bg,
                CellAttributes::empty(),
            );
        }
        visible.len().min(grid.height().saturating_sub(start_row))
    }

    /// Current number of notifications.
    pub fn len(&self) -> usize {
        self.notifications.len()
    }

    /// Whether there are no notifications.
    pub fn is_empty(&self) -> bool {
        self.notifications.is_empty()
    }
}

fn default_timeout(level: NotifyLevel) -> Option<Duration> {
    match level {
        NotifyLevel::Info => Some(Duration::from_secs(5)),
        NotifyLevel::Warn => Some(Duration::from_secs(10)),
        NotifyLevel::Error => None,
        NotifyLevel::Debug => Some(Duration::from_secs(3)),
    }
}

fn level_prefix(level: NotifyLevel) -> &'static str {
    match level {
        NotifyLevel::Info => "●",
        NotifyLevel::Warn => "▲",
        NotifyLevel::Error => "■",
        NotifyLevel::Debug => "◆",
    }
}

fn level_colors(level: NotifyLevel) -> (Color, Color) {
    match level {
        NotifyLevel::Info => (Color::CYAN, Color::BLACK),
        NotifyLevel::Warn => (Color::YELLOW, Color::BLACK),
        NotifyLevel::Error => (Color::RED, Color::BLACK),
        NotifyLevel::Debug => (Color::GRAY, Color::BLACK),
    }
}

fn truncate(text: &str, width: usize) -> String {
    let mut len = 0;
    let mut result = String::new();
    for ch in text.chars() {
        let w = unicode_width::UnicodeWidthChar::width(ch).unwrap_or(1);
        if len + w > width {
            break;
        }
        result.push(ch);
        len += w;
    }
    result
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn default_manager_is_empty() {
        let mgr = NotifyManager::default();
        assert_eq!(mgr.len(), 0);
        assert!(mgr.is_empty());
    }

    #[test]
    fn new_manager_is_empty() {
        let mgr = NotifyManager::new();
        assert_eq!(mgr.len(), 0);
        assert!(mgr.is_empty());
    }

    #[test]
    fn show_assigns_unique_ids() {
        let mut mgr = NotifyManager::new();
        let id1 = mgr.show("a".into(), NotifyLevel::Info);
        let id2 = mgr.show("b".into(), NotifyLevel::Warn);
        let id3 = mgr.show("c".into(), NotifyLevel::Error);
        assert_ne!(id1, id2);
        assert_ne!(id2, id3);
        assert_eq!(mgr.len(), 3);
    }

    #[test]
    fn dismiss_removes_only_target() {
        let mut mgr = NotifyManager::new();
        let id1 = mgr.show("a".into(), NotifyLevel::Info);
        let id2 = mgr.show("b".into(), NotifyLevel::Warn);
        assert!(mgr.dismiss(id1));
        assert_eq!(mgr.len(), 1);
        assert!(!mgr.notifications.iter().any(|n| n.id == id1));
        assert!(mgr.notifications.iter().any(|n| n.id == id2));
    }

    #[test]
    fn dismiss_unknown_returns_false() {
        let mut mgr = NotifyManager::new();
        mgr.show("a".into(), NotifyLevel::Info);
        assert!(!mgr.dismiss(999));
        assert_eq!(mgr.len(), 1);
    }

    #[test]
    fn len_and_is_empty_consistency() {
        let mut mgr = NotifyManager::new();
        assert!(mgr.is_empty());
        mgr.show("a".into(), NotifyLevel::Info);
        assert!(!mgr.is_empty());
        assert_eq!(mgr.len(), 1);
        mgr.dismiss(0);
        assert!(mgr.is_empty());
        assert_eq!(mgr.len(), 0);
    }

    #[test]
    fn prune_expired_removes_old_notifications() {
        let mut mgr = NotifyManager::new();
        mgr.notifications.push(Notification {
            id: 0,
            message: "old".into(),
            level: NotifyLevel::Info,
            timestamp: Utc::now() - chrono::Duration::seconds(10),
            timeout: Some(Duration::from_secs(5)),
        });
        mgr.prune_expired();
        assert!(mgr.is_empty());
    }

    #[test]
    fn prune_expired_keeps_recent_notifications() {
        let mut mgr = NotifyManager::new();
        mgr.notifications.push(Notification {
            id: 0,
            message: "fresh".into(),
            level: NotifyLevel::Info,
            timestamp: Utc::now(),
            timeout: Some(Duration::from_secs(5)),
        });
        mgr.prune_expired();
        assert_eq!(mgr.len(), 1);
    }

    #[test]
    fn prune_expired_keeps_notifications_without_timeout() {
        let mut mgr = NotifyManager::new();
        mgr.notifications.push(Notification {
            id: 0,
            message: "sticky".into(),
            level: NotifyLevel::Error,
            timestamp: Utc::now() - chrono::Duration::seconds(1_000_000),
            timeout: None,
        });
        mgr.prune_expired();
        assert_eq!(mgr.len(), 1);
    }

    #[test]
    fn prune_expired_respects_exact_boundary() {
        let mut mgr = NotifyManager::new();
        // Elapsed exactly equals timeout: should be considered expired
        // (strict less-than in the retain condition).
        let now = Utc::now();
        mgr.notifications.push(Notification {
            id: 0,
            message: "borderline".into(),
            level: NotifyLevel::Info,
            timestamp: now - chrono::Duration::seconds(5),
            timeout: Some(Duration::from_secs(5)),
        });
        mgr.prune_expired();
        assert!(mgr.is_empty());
    }

    #[test]
    fn render_empty_manager_returns_empty_vec() {
        let mgr = NotifyManager::new();
        assert!(mgr.render(80).is_empty());
    }

    #[test]
    fn render_preserves_insertion_order() {
        let mut mgr = NotifyManager::new();
        mgr.show("first".into(), NotifyLevel::Info);
        mgr.show("second".into(), NotifyLevel::Info);
        let lines = mgr.render(80);
        assert_eq!(lines.len(), 2);
        assert!(lines[0].contains("first"));
        assert!(lines[1].contains("second"));
    }

    #[test]
    fn render_width_zero_returns_empty_strings() {
        let mut mgr = NotifyManager::new();
        mgr.show("hello".into(), NotifyLevel::Info);
        let lines = mgr.render(0);
        assert_eq!(lines.len(), 1);
        assert_eq!(lines[0], "");
    }

    #[test]
    fn render_truncates_to_width() {
        let mut mgr = NotifyManager::new();
        mgr.show("abcdef".into(), NotifyLevel::Info);
        let lines = mgr.render(5);
        let display_width: usize = lines[0]
            .chars()
            .map(|c| unicode_width::UnicodeWidthChar::width(c).unwrap_or(1))
            .sum();
        assert_eq!(display_width, 5);
        assert!(lines[0].starts_with("● ab"));
    }

    #[test]
    fn render_handles_wide_characters() {
        let mut mgr = NotifyManager::new();
        // '中' has display width 2.
        mgr.show("中".into(), NotifyLevel::Info);
        // Width 4 fits prefix + space + wide char (1 + 1 + 2).
        let lines = mgr.render(4);
        assert_eq!(lines[0], "● 中");
        // Width 3 only fits prefix + space.
        let lines = mgr.render(3);
        assert_eq!(lines[0], "● ");
    }

    #[test]
    fn render_prefix_matches_level() {
        let mut mgr = NotifyManager::new();
        let info_id = mgr.show("info".into(), NotifyLevel::Info);
        let warn_id = mgr.show("warn".into(), NotifyLevel::Warn);
        let err_id = mgr.show("err".into(), NotifyLevel::Error);
        let dbg_id = mgr.show("dbg".into(), NotifyLevel::Debug);
        let ids = [info_id, warn_id, err_id, dbg_id];
        let expected = ["●", "▲", "■", "◆"];
        for (id, prefix) in ids.iter().zip(expected.iter()) {
            let n = mgr.notifications.iter().find(|n| n.id == *id).unwrap();
            let line = mgr
                .render(80)
                .into_iter()
                .find(|l| l.contains(&n.message))
                .unwrap();
            assert!(line.starts_with(prefix));
        }
    }

    #[test]
    fn render_to_grid_empty_manager_draws_nothing() {
        let mgr = NotifyManager::new();
        let mut grid = Grid::new(10, 5);
        assert_eq!(mgr.render_to_grid(&mut grid, 0, 10, 10), 0);
    }

    #[test]
    fn test_render_to_grid() {
        let mut mgr = NotifyManager::new();
        mgr.show("saved".to_string(), NotifyLevel::Info);
        mgr.show("warning".to_string(), NotifyLevel::Warn);

        let mut grid = Grid::new(40, 4);
        let drawn = mgr.render_to_grid(&mut grid, 0, 40, 10);
        assert_eq!(drawn, 2);

        let row0: String = (0..40)
            .filter_map(|c| grid.get(0, c).map(|cell| cell.ch))
            .collect();
        assert!(row0.contains("warning"));
        let row1: String = (0..40)
            .filter_map(|c| grid.get(1, c).map(|cell| cell.ch))
            .collect();
        assert!(row1.contains("saved"));
    }

    #[test]
    fn test_render_to_grid_respects_max_visible() {
        let mut mgr = NotifyManager::new();
        mgr.show("one".to_string(), NotifyLevel::Info);
        mgr.show("two".to_string(), NotifyLevel::Info);
        mgr.show("three".to_string(), NotifyLevel::Info);

        let mut grid = Grid::new(40, 4);
        let drawn = mgr.render_to_grid(&mut grid, 0, 40, 2);
        assert_eq!(drawn, 2);
        let row0: String = (0..40)
            .filter_map(|c| grid.get(0, c).map(|cell| cell.ch))
            .collect();
        assert!(row0.contains("three"));
        let row1: String = (0..40)
            .filter_map(|c| grid.get(1, c).map(|cell| cell.ch))
            .collect();
        assert!(row1.contains("two"));
        let row2: String = (0..40)
            .filter_map(|c| grid.get(2, c).map(|cell| cell.ch))
            .collect();
        assert!(!row2.contains("one"));
    }

    #[test]
    fn test_render_to_grid_level_colors() {
        let mut mgr = NotifyManager::new();
        mgr.show("error".to_string(), NotifyLevel::Error);

        let mut grid = Grid::new(40, 1);
        mgr.render_to_grid(&mut grid, 0, 40, 10);
        let cell = grid.get(0, 0).unwrap();
        assert_eq!(cell.fg, Color::RED);
    }

    #[test]
    fn render_to_grid_start_row_beyond_height_draws_nothing() {
        let mut mgr = NotifyManager::new();
        mgr.show("x".into(), NotifyLevel::Info);
        let mut grid = Grid::new(10, 5);
        assert_eq!(mgr.render_to_grid(&mut grid, 5, 10, 10), 0);
    }

    #[test]
    fn render_to_grid_max_visible_zero_draws_nothing() {
        let mut mgr = NotifyManager::new();
        mgr.show("x".into(), NotifyLevel::Info);
        let mut grid = Grid::new(10, 5);
        assert_eq!(mgr.render_to_grid(&mut grid, 0, 10, 0), 0);
    }

    #[test]
    fn render_to_grid_width_zero_does_not_panic() {
        let mut mgr = NotifyManager::new();
        mgr.show("x".into(), NotifyLevel::Info);
        let mut grid = Grid::new(10, 5);
        assert_eq!(mgr.render_to_grid(&mut grid, 0, 0, 10), 1);
    }

    #[test]
    fn render_to_grid_bounds_by_grid_height() {
        let mut mgr = NotifyManager::new();
        for i in 0..10 {
            mgr.show(format!("msg{i}"), NotifyLevel::Info);
        }
        let mut grid = Grid::new(20, 3);
        let drawn = mgr.render_to_grid(&mut grid, 1, 20, 10);
        assert_eq!(drawn, 2);
        // Row 0 should remain untouched.
        let row0: String = (0..20)
            .filter_map(|c| grid.get(0, c).map(|cell| cell.ch))
            .collect();
        assert!(!row0.contains("msg"));
    }

    #[test]
    fn render_to_grid_sets_background_color() {
        let mut mgr = NotifyManager::new();
        mgr.show("x".into(), NotifyLevel::Warn);
        let mut grid = Grid::new(10, 1);
        mgr.render_to_grid(&mut grid, 0, 10, 10);
        let cell = grid.get(0, 0).unwrap();
        assert_eq!(cell.fg, Color::YELLOW);
        assert_eq!(cell.bg, Color::BLACK);
    }

    #[test]
    fn render_to_grid_all_levels_set_expected_foreground() {
        let cases = [
            (NotifyLevel::Info, Color::CYAN),
            (NotifyLevel::Warn, Color::YELLOW),
            (NotifyLevel::Error, Color::RED),
            (NotifyLevel::Debug, Color::GRAY),
        ];
        for (level, expected_fg) in cases {
            let mut mgr = NotifyManager::new();
            mgr.show("x".into(), level);
            let mut grid = Grid::new(10, 1);
            mgr.render_to_grid(&mut grid, 0, 10, 10);
            assert_eq!(
                grid.get(0, 0).unwrap().fg,
                expected_fg,
                "wrong fg for {level:?}"
            );
        }
    }

    #[test]
    fn render_to_grid_does_not_clobber_unrelated_rows() {
        let mut grid = Grid::new(10, 3);
        grid.put_str(
            0,
            0,
            "keep",
            Color::Default,
            Color::Default,
            CellAttributes::empty(),
        );
        let mgr = NotifyManager::new();
        mgr.render_to_grid(&mut grid, 1, 10, 10);
        let row0: String = (0..10)
            .filter_map(|c| grid.get(0, c).map(|cell| cell.ch))
            .collect();
        assert!(row0.contains("keep"));
    }

    #[test]
    fn clone_preserves_state() {
        let mut mgr = NotifyManager::new();
        mgr.show("a".into(), NotifyLevel::Info);
        let cloned = mgr.clone();
        assert_eq!(mgr, cloned);
        // Mutating the original should not affect the clone.
        mgr.show("b".into(), NotifyLevel::Warn);
        assert_ne!(mgr.len(), cloned.len());
    }

    #[test]
    fn default_timeouts_match_levels() {
        assert_eq!(
            default_timeout(NotifyLevel::Info),
            Some(Duration::from_secs(5))
        );
        assert_eq!(
            default_timeout(NotifyLevel::Warn),
            Some(Duration::from_secs(10))
        );
        assert_eq!(default_timeout(NotifyLevel::Error), None);
        assert_eq!(
            default_timeout(NotifyLevel::Debug),
            Some(Duration::from_secs(3))
        );
    }

    #[test]
    fn level_prefixes_match_levels() {
        assert_eq!(level_prefix(NotifyLevel::Info), "●");
        assert_eq!(level_prefix(NotifyLevel::Warn), "▲");
        assert_eq!(level_prefix(NotifyLevel::Error), "■");
        assert_eq!(level_prefix(NotifyLevel::Debug), "◆");
    }

    #[test]
    fn level_colors_match_levels() {
        assert_eq!(level_colors(NotifyLevel::Info), (Color::CYAN, Color::BLACK));
        assert_eq!(
            level_colors(NotifyLevel::Warn),
            (Color::YELLOW, Color::BLACK)
        );
        assert_eq!(level_colors(NotifyLevel::Error), (Color::RED, Color::BLACK));
        assert_eq!(
            level_colors(NotifyLevel::Debug),
            (Color::GRAY, Color::BLACK)
        );
    }

    #[test]
    fn truncate_empty_string_is_empty() {
        assert_eq!(truncate("", 10), "");
    }

    #[test]
    fn truncate_zero_width_is_empty() {
        assert_eq!(truncate("hello", 0), "");
    }

    #[test]
    fn truncate_fits_entire_string_when_width_allows() {
        assert_eq!(truncate("hello", 10), "hello");
    }

    #[test]
    fn truncate_stops_before_exceeding_width() {
        assert_eq!(truncate("abcdef", 4), "abcd");
    }

    #[test]
    fn truncate_respects_display_width() {
        // '中' is width 2, 'a' is width 1.
        assert_eq!(truncate("中a", 2), "中");
        assert_eq!(truncate("中a", 3), "中a");
    }

    #[test]
    fn qc_show_then_dismiss_all_leaves_empty() {
        fn prop(count: u8) -> bool {
            let mut mgr = NotifyManager::new();
            let mut ids = Vec::new();
            for i in 0..count {
                let id = mgr.show(format!("msg{i}"), NotifyLevel::Info);
                ids.push(id);
            }
            for id in ids {
                assert!(mgr.dismiss(id));
            }
            mgr.is_empty()
        }
        quickcheck::quickcheck(prop as fn(u8) -> bool);
    }

    #[test]
    fn qc_render_line_count_equals_manager_len() {
        fn prop(count: u8, width: u8) -> bool {
            let mut mgr = NotifyManager::new();
            for i in 0..count {
                mgr.show(format!("msg{i}"), NotifyLevel::Info);
            }
            mgr.render(width as usize).len() == mgr.len()
        }
        quickcheck::quickcheck(prop as fn(u8, u8) -> bool);
    }

    #[test]
    fn qc_render_to_grid_drawn_count_within_bounds() {
        fn prop(count: u8, grid_height: u8, start_row: u8, max_visible: u8) -> bool {
            let mut mgr = NotifyManager::new();
            for i in 0..count {
                mgr.show(format!("msg{i}"), NotifyLevel::Info);
            }
            let grid_height = grid_height.max(1) as usize;
            let mut grid = Grid::new(80, grid_height);
            let drawn = mgr.render_to_grid(&mut grid, start_row as usize, 80, max_visible as usize);
            let available_rows = grid_height.saturating_sub(start_row as usize);
            drawn <= available_rows && drawn <= max_visible as usize && drawn <= mgr.len()
        }
        quickcheck::quickcheck(prop as fn(u8, u8, u8, u8) -> bool);
    }

    #[test]
    fn qc_ids_are_unique_after_many_shows() {
        fn prop(count: u8) -> bool {
            let mut mgr = NotifyManager::new();
            let mut ids = std::collections::HashSet::new();
            for i in 0..count {
                let id = mgr.show(format!("msg{i}"), NotifyLevel::Info);
                ids.insert(id);
            }
            ids.len() == mgr.len()
        }
        quickcheck::quickcheck(prop as fn(u8) -> bool);
    }

    #[test]
    fn qc_truncate_never_exceeds_width() {
        fn prop(text: String, width: u8) -> bool {
            let width = width as usize;
            let trimmed = truncate(&text, width);
            let display_width: usize = trimmed
                .chars()
                .map(|c| unicode_width::UnicodeWidthChar::width(c).unwrap_or(1))
                .sum();
            display_width <= width
        }
        quickcheck::quickcheck(prop as fn(String, u8) -> bool);
    }
}
