//! Buffer/tab bar with vim-style tabs.

pub use crate::state::Bufferline;

#[cfg(test)]
mod tests {
    use super::*;
    use crate::BufferSort;
    use quickcheck::quickcheck;

    #[test]
    fn test_bufferline_basic() {
        let mut bl = Bufferline::new();
        bl.update_buffers(&[
            (1, "main.rs".into(), false, false),
            (2, "lib.rs".into(), true, false),
        ]);
        bl.set_active(1);
        assert!(bl.tabs[0].active);
        assert!(!bl.tabs[1].active);
        assert_eq!(bl.tabs[0].icon, Some('🦀'));
    }

    #[test]
    fn test_bufferline_close() {
        let mut bl = Bufferline::new();
        bl.update_buffers(&[
            (1, "a.rs".into(), false, false),
            (2, "b.rs".into(), false, false),
        ]);
        bl.close_buffer(1);
        assert_eq!(bl.tabs.len(), 1);
        assert_eq!(bl.tabs[0].buffer_id, 2);
    }

    #[test]
    fn test_bufferline_pin() {
        let mut bl = Bufferline::new();
        bl.update_buffers(&[(1, "a.rs".into(), false, false)]);
        bl.toggle_pin(1);
        assert!(bl.tabs[0].pinned);
        bl.toggle_pin(1);
        assert!(!bl.tabs[0].pinned);
    }

    #[test]
    fn test_bufferline_diagnostics() {
        let mut bl = Bufferline::new();
        bl.update_buffers(&[(1, "a.rs".into(), false, false)]);
        bl.set_diagnostics(1, 3, 2);
        assert_eq!(bl.tabs[0].diagnostics_errors, 3);
        assert_eq!(bl.tabs[0].diagnostics_warnings, 2);
    }

    #[test]
    fn test_bufferline_pick_mode() {
        let mut bl = Bufferline::new();
        bl.update_buffers(&[
            (1, "a.rs".into(), false, false),
            (2, "b.rs".into(), false, false),
        ]);
        bl.enter_pick_mode();
        // First tab gets 'a', second gets 's' from pick_chars
        assert_eq!(bl.pick_by_char('a'), Some(1));
        assert_eq!(bl.pick_by_char('s'), Some(2));
        assert_eq!(bl.pick_by_char('z'), None);
        bl.exit_pick_mode();
        assert_eq!(bl.pick_by_char('a'), None);
    }

    #[test]
    fn test_bufferline_visible_tabs() {
        let mut bl = Bufferline::new();
        bl.update_buffers(&[
            (1, "very_long_name.rs".into(), false, false),
            (2, "b.rs".into(), false, false),
        ]);
        // With max_width=25, only first tab should fit (name is 17 chars + 4 padding = 21)
        let visible = bl.visible_tabs(25);
        assert_eq!(visible.len(), 1);
    }

    #[test]
    fn test_bufferline_scroll() {
        let mut bl = Bufferline::new();
        bl.update_buffers(&[
            (1, "a.rs".into(), false, false),
            (2, "b.rs".into(), false, false),
            (3, "c.rs".into(), false, false),
        ]);
        bl.visible_start = 0;
        bl.scroll_right();
        assert_eq!(bl.visible_start, 1);
        bl.scroll_left();
        assert_eq!(bl.visible_start, 0);
    }

    #[test]
    fn test_bufferline_sort() {
        let mut bl = Bufferline::new();
        bl.update_buffers(&[
            (3, "c.rs".into(), false, false),
            (1, "a.rs".into(), false, false),
            (2, "b.rs".into(), false, false),
        ]);
        bl.sort_by(BufferSort::Id);
        assert_eq!(bl.tabs[0].buffer_id, 1);
        assert_eq!(bl.tabs[1].buffer_id, 2);
        assert_eq!(bl.tabs[2].buffer_id, 3);
    }

    #[test]
    fn test_bufferline_name_truncation() {
        let mut bl = Bufferline::new();
        bl.max_name_length = 5;
        bl.update_buffers(&[(1, "verylongname.rs".into(), false, false)]);
        // Truncated to max_name_length display-width total (4 chars + ellipsis)
        assert_eq!(bl.tabs[0].name, "very…");
    }

    #[test]
    fn test_bufferline_unicode_truncation() {
        let mut bl = Bufferline::new();
        bl.max_name_length = 5;
        // "文件.rs" has width 5 (2+2+1) for the CJK chars + 3 for ".rs" = 8
        bl.update_buffers(&[(1, "文件.rs".into(), false, false)]);
        let name = &bl.tabs[0].name;
        assert!(unicode_width::UnicodeWidthStr::width(name.as_str()) <= 5);
        assert!(name.ends_with('…'));
    }

    #[test]
    fn test_bufferline_visible_tabs_unicode() {
        let mut bl = Bufferline::new();
        // "🦀rs" has display width 4 (2+1+1). With padding 4 it is 8.
        bl.update_buffers(&[
            (1, "🦀rs".into(), false, false),
            (2, "b.rs".into(), false, false),
        ]);
        let visible = bl.visible_tabs(16);
        assert_eq!(visible.len(), 2);
    }

    #[test]
    fn test_bufferline_icons() {
        let mut bl = Bufferline::new();
        bl.show_buffer_icons = true;
        assert_eq!(bl.file_icon("main.rs"), Some('🦀'));
        assert_eq!(bl.file_icon("script.py"), Some('🐍'));
        assert_eq!(bl.file_icon("page.html"), Some('🌐'));
        assert_eq!(bl.file_icon("unknown.xyz"), Some('📄'));

        bl.show_buffer_icons = false;
        assert_eq!(bl.file_icon("main.rs"), None);
    }

    #[test]
    fn test_bufferline_sort_by_directory() {
        let mut bl = Bufferline::new();
        bl.update_buffers(&[
            (1, "src/main.rs".into(), false, false),
            (2, "Cargo.toml".into(), false, false),
            (3, "lib.rs".into(), false, false),
        ]);
        bl.sort_by(BufferSort::Directory);
        // Directory entries first, then alphabetical
        assert!(bl.tabs[0].name.contains('/'));
    }

    #[test]
    fn test_empty_bufferline() {
        let bl = Bufferline::new();
        assert!(bl.tabs.is_empty());
        assert_eq!(bl.visible_start, 0);
        assert!(!bl.pick_mode);
        assert!(bl.visible_tabs(80).is_empty());
    }

    #[test]
    fn test_update_buffers_preserves_pinned() {
        let mut bl = Bufferline::new();
        bl.update_buffers(&[(1, "a.rs".into(), false, false)]);
        bl.toggle_pin(1);
        bl.update_buffers(&[
            (1, "a.rs".into(), false, false),
            (2, "b.rs".into(), false, false),
        ]);
        assert!(bl.tabs.iter().find(|t| t.buffer_id == 1).unwrap().pinned);
        assert!(!bl.tabs.iter().find(|t| t.buffer_id == 2).unwrap().pinned);
    }

    #[test]
    fn test_update_buffers_resets_active() {
        let mut bl = Bufferline::new();
        bl.update_buffers(&[(1, "a.rs".into(), false, false)]);
        bl.set_active(1);
        assert!(bl.tabs[0].active);
        bl.update_buffers(&[(1, "a.rs".into(), false, false)]);
        assert!(!bl.tabs[0].active);
    }

    #[test]
    fn test_update_buffers_resets_diagnostics() {
        let mut bl = Bufferline::new();
        bl.update_buffers(&[(1, "a.rs".into(), false, false)]);
        bl.set_diagnostics(1, 5, 3);
        bl.update_buffers(&[(1, "a.rs".into(), false, false)]);
        assert_eq!(bl.tabs[0].diagnostics_errors, 0);
        assert_eq!(bl.tabs[0].diagnostics_warnings, 0);
    }

    #[test]
    fn test_set_active_nonexistent() {
        let mut bl = Bufferline::new();
        bl.update_buffers(&[(1, "a.rs".into(), false, false)]);
        bl.set_active(999);
        assert!(!bl.tabs[0].active);
    }

    #[test]
    fn test_close_buffer_nonexistent() {
        let mut bl = Bufferline::new();
        bl.update_buffers(&[(1, "a.rs".into(), false, false)]);
        bl.close_buffer(999);
        assert_eq!(bl.tabs.len(), 1);
    }

    #[test]
    fn test_close_buffer_normalizes_visible_start() {
        let mut bl = Bufferline::new();
        bl.update_buffers(&[
            (1, "a.rs".into(), false, false),
            (2, "b.rs".into(), false, false),
            (3, "c.rs".into(), false, false),
        ]);
        bl.visible_start = 2;
        bl.close_buffer(3);
        assert_eq!(bl.visible_start, 1);
    }

    #[test]
    fn test_update_buffers_normalizes_visible_start() {
        let mut bl = Bufferline::new();
        bl.update_buffers(&[
            (1, "a.rs".into(), false, false),
            (2, "b.rs".into(), false, false),
        ]);
        bl.visible_start = 1;
        bl.update_buffers(&[(1, "a.rs".into(), false, false)]);
        assert_eq!(bl.visible_start, 0);
    }

    #[test]
    fn test_toggle_pin_nonexistent() {
        let mut bl = Bufferline::new();
        bl.update_buffers(&[(1, "a.rs".into(), false, false)]);
        bl.toggle_pin(999); // must not panic
        assert!(!bl.tabs[0].pinned);
    }

    #[test]
    fn test_set_diagnostics_nonexistent() {
        let mut bl = Bufferline::new();
        bl.update_buffers(&[(1, "a.rs".into(), false, false)]);
        bl.set_diagnostics(999, 1, 1); // must not panic
        assert_eq!(bl.tabs[0].diagnostics_errors, 0);
        assert_eq!(bl.tabs[0].diagnostics_warnings, 0);
    }

    #[test]
    fn test_pick_by_char_not_in_mode() {
        let mut bl = Bufferline::new();
        bl.update_buffers(&[(1, "a.rs".into(), false, false)]);
        // Pick mode is off by default.
        assert_eq!(bl.pick_by_char('a'), None);
    }

    #[test]
    fn test_pick_by_char_out_of_range() {
        let mut bl = Bufferline::new();
        bl.update_buffers(&[(1, "a.rs".into(), false, false)]);
        bl.enter_pick_mode();
        assert_eq!(bl.pick_by_char('z'), None);
    }

    #[test]
    fn test_scroll_left_at_zero() {
        let mut bl = Bufferline::new();
        bl.update_buffers(&[
            (1, "a.rs".into(), false, false),
            (2, "b.rs".into(), false, false),
        ]);
        bl.scroll_left();
        assert_eq!(bl.visible_start, 0);
    }

    #[test]
    fn test_scroll_right_at_end() {
        let mut bl = Bufferline::new();
        bl.update_buffers(&[
            (1, "a.rs".into(), false, false),
            (2, "b.rs".into(), false, false),
        ]);
        bl.visible_start = 1;
        bl.scroll_right();
        assert_eq!(bl.visible_start, 1);
    }

    #[test]
    fn test_sort_by_name() {
        let mut bl = Bufferline::new();
        bl.update_buffers(&[
            (3, "charlie.rs".into(), false, false),
            (1, "alpha.rs".into(), false, false),
            (2, "bravo.rs".into(), false, false),
        ]);
        bl.sort_by(BufferSort::Name);
        assert_eq!(bl.tabs[0].name, "alpha.rs");
        assert_eq!(bl.tabs[1].name, "bravo.rs");
        assert_eq!(bl.tabs[2].name, "charlie.rs");
    }

    #[test]
    fn test_sort_by_last_used() {
        let mut bl = Bufferline::new();
        bl.update_buffers(&[
            (1, "a.rs".into(), false, false),
            (2, "b.rs".into(), false, false),
            (3, "c.rs".into(), false, false),
        ]);
        // Small sleep to ensure ordering by Instant is stable.
        std::thread::sleep(std::time::Duration::from_millis(10));
        bl.set_active(2);
        std::thread::sleep(std::time::Duration::from_millis(10));
        bl.set_active(3);
        bl.sort_by(BufferSort::LastUsed);
        assert_eq!(bl.tabs[0].buffer_id, 3);
        assert_eq!(bl.tabs[1].buffer_id, 2);
        assert_eq!(bl.tabs[2].buffer_id, 1);
    }

    #[test]
    fn test_sort_by_directory_detailed() {
        let mut bl = Bufferline::new();
        bl.update_buffers(&[
            (1, "z.rs".into(), false, false),
            (2, "a/b.rs".into(), false, false),
            (3, "a/c.rs".into(), false, false),
        ]);
        bl.sort_by(BufferSort::Directory);
        assert!(bl.tabs[0].name.contains('/'));
        assert!(bl.tabs[1].name.contains('/'));
        assert!(!bl.tabs[2].name.contains('/'));
        assert!(bl.tabs[0].name < bl.tabs[1].name);
    }

    #[test]
    fn test_empty_name() {
        let mut bl = Bufferline::new();
        bl.update_buffers(&[(1, "".into(), false, false)]);
        assert_eq!(bl.tabs[0].name, "");
        assert_eq!(bl.tabs[0].icon, Some('📄'));
    }

    #[test]
    fn test_truncate_name_zero_width() {
        let mut bl = Bufferline::new();
        bl.max_name_length = 0;
        bl.update_buffers(&[(1, "anything.rs".into(), false, false)]);
        assert_eq!(bl.tabs[0].name, "");
    }

    #[test]
    fn test_truncate_name_exact_width() {
        let mut bl = Bufferline::new();
        bl.max_name_length = 5;
        bl.update_buffers(&[(1, "hello".into(), false, false)]);
        assert_eq!(bl.tabs[0].name, "hello");
    }

    quickcheck! {
        fn prop_truncate_name_width_bounded(name: String, max_width: u8) -> bool {
            let max_width = max_width as usize;
            let truncated = crate::state::truncate_name_for_test(&name, max_width);
            if max_width == 0 {
                truncated.is_empty()
            } else {
                unicode_width::UnicodeWidthStr::width(truncated.as_str()) <= max_width
            }
        }
    }

    quickcheck! {
        fn prop_truncate_name_no_change_when_fits(name: String, max_width: u8) -> bool {
            let max_width = max_width as usize;
            if max_width == 0 {
                return true;
            }
            let truncated = crate::state::truncate_name_for_test(&name, max_width);
            if unicode_width::UnicodeWidthStr::width(name.as_str()) <= max_width {
                truncated == name
            } else {
                truncated.ends_with('…')
            }
        }
    }
}
