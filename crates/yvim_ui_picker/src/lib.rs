//! yvim_ui_picker — Fuzzy finder with fzf scoring algorithm.

pub mod builtins;
pub mod item;
pub mod picker;
pub mod scorer;

pub use item::{MatchHighlight, PickerItem};
pub use picker::{Picker, PickerLayout};
pub use scorer::{FzfScorer, Scorer};

#[cfg(test)]
mod tests {
    use super::*;
    use quickcheck::{TestResult, quickcheck};
    use yvim_core::Color;
    use yvim_renderer::Grid;

    #[test]
    fn test_fzf_scorer() {
        let s = FzfScorer;
        assert!(s.score("hl", "hello").is_some());
        assert!(s.score("xyz", "hello").is_none());
        let indices = s.match_indices("hl", "hello").unwrap();
        assert_eq!(indices, vec![0, 2]);
    }

    #[test]
    fn test_picker_filter() {
        let items = vec![
            PickerItem {
                id: 0,
                text: "hello.rs".into(),
                display: "hello.rs".into(),
                preview: None,
                icon: None,
                kind: None,
            },
            PickerItem {
                id: 1,
                text: "world.rs".into(),
                display: "world.rs".into(),
                preview: None,
                icon: None,
                kind: None,
            },
            PickerItem {
                id: 2,
                text: "main.py".into(),
                display: "main.py".into(),
                preview: None,
                icon: None,
                kind: None,
            },
        ];
        let mut p = Picker::new(items);
        p.set_query("rs");
        assert_eq!(p.len(), 2);
        assert_eq!(p.selected().unwrap().text, "hello.rs");
    }

    #[test]
    fn test_picker_navigation() {
        let items = (0..10)
            .map(|i| PickerItem {
                id: i,
                text: format!("item{}", i),
                display: format!("item{}", i),
                preview: None,
                icon: None,
                kind: None,
            })
            .collect();
        let mut p = Picker::new(items);
        p.move_down();
        assert_eq!(p.cursor, 1);
        p.move_up();
        assert_eq!(p.cursor, 0);
    }

    #[test]
    fn test_visible_items_indices() {
        let items = (0..20)
            .map(|i| PickerItem {
                id: i,
                text: format!("item{}", i),
                display: format!("item{}", i),
                preview: None,
                icon: None,
                kind: None,
            })
            .collect();
        let mut p = Picker::new(items);
        p.cursor = 10;
        let visible = p.visible_items(5);
        assert_eq!(visible.len(), 5);
        // Indices should be monotonically increasing filtered positions.
        for window in visible.windows(2) {
            assert!(
                window[0].0 < window[1].0,
                "visible item indices should increase"
            );
        }
    }

    #[test]
    fn test_picker_empty_query() {
        let items = vec![PickerItem {
            id: 0,
            text: "alpha".into(),
            display: "alpha".into(),
            preview: None,
            icon: None,
            kind: None,
        }];
        let mut p = Picker::new(items);
        p.set_query("");
        assert_eq!(p.len(), 1);
    }

    #[test]
    fn test_render_to_grid() {
        let items = vec![
            PickerItem {
                id: 0,
                text: "hello.rs".into(),
                display: "hello.rs".into(),
                preview: None,
                icon: None,
                kind: None,
            },
            PickerItem {
                id: 1,
                text: "world.rs".into(),
                display: "world.rs".into(),
                preview: None,
                icon: None,
                kind: None,
            },
        ];
        let p = Picker::new(items);
        let mut grid = Grid::new(40, 5);
        let drawn = p.render_to_grid(&mut grid, 0, 0, 40, 5);
        assert_eq!(drawn, 3); // query + 2 items

        let row_text: String = (0..40)
            .filter_map(|c| grid.get(0, c).map(|cell| cell.ch))
            .collect();
        assert!(row_text.contains(">"));

        let selected_text: String = (0..40)
            .filter_map(|c| grid.get(1, c).map(|cell| cell.ch))
            .collect();
        assert!(selected_text.contains("hello.rs"));
    }

    // ========================================================================
    // Scorer tests
    // ========================================================================

    #[test]
    fn scorer_empty_query_matches_everything() {
        let s = FzfScorer;
        assert_eq!(s.score("", "hello"), Some(0.0));
        assert_eq!(s.match_indices("", "hello"), Some(vec![]));
    }

    #[test]
    fn scorer_query_longer_than_candidate_returns_none() {
        let s = FzfScorer;
        assert!(s.score("hello", "hi").is_none());
        assert!(s.match_indices("hello", "hi").is_none());
    }

    #[test]
    fn scorer_case_insensitive() {
        let s = FzfScorer;
        assert!(s.score("HL", "Hello").is_some());
        let indices = s.match_indices("HL", "Hello").unwrap();
        assert_eq!(indices, vec![0, 2]);
    }

    #[test]
    fn scorer_bonus_for_word_boundaries() {
        let s = FzfScorer;
        // "fb" should match "foo_bar" at the '_' boundary.
        let score = s.score("fb", "foo_bar").unwrap();
        let plain = s.score("fb", "foobr").unwrap();
        assert!(
            score > plain,
            "separator boundary bonus should raise the score"
        );
    }

    #[test]
    fn scorer_bonus_for_camel_case() {
        let s = FzfScorer;
        let camel = s.score("gc", "getConfig").unwrap();
        let lower = s.score("gc", "getconfig").unwrap();
        assert!(
            camel > lower,
            "camelCase transition bonus should raise the score"
        );
    }

    #[test]
    fn scorer_bonus_for_consecutive_chars() {
        let s = FzfScorer;
        let consecutive = s.score("abc", "abcdef").unwrap();
        let spread = s.score("abc", "axbxc").unwrap();
        assert!(
            consecutive > spread,
            "consecutive matches should score higher than spread matches"
        );
    }

    #[test]
    fn scorer_empty_candidate_empty_query() {
        let s = FzfScorer;
        assert_eq!(s.score("", ""), Some(0.0));
        assert_eq!(s.match_indices("", ""), Some(vec![]));
    }

    #[test]
    fn scorer_non_empty_query_empty_candidate_returns_none() {
        let s = FzfScorer;
        assert!(s.score("a", "").is_none());
        assert!(s.match_indices("a", "").is_none());
    }

    #[test]
    fn scorer_unicode_candidate() {
        let s = FzfScorer;
        assert!(s.score("中", "中文").is_some());
        let indices = s.match_indices("中文", "中文测试").unwrap();
        assert_eq!(indices, vec![0, 1]);
    }

    // ========================================================================
    // Picker core tests
    // ========================================================================

    fn item(id: usize, text: &str) -> PickerItem {
        PickerItem {
            id,
            text: text.into(),
            display: text.into(),
            preview: None,
            icon: None,
            kind: None,
        }
    }

    fn item_with_display(id: usize, text: &str, display: &str) -> PickerItem {
        PickerItem {
            id,
            text: text.into(),
            display: display.into(),
            preview: None,
            icon: None,
            kind: None,
        }
    }

    #[test]
    fn empty_picker_is_empty() {
        let p = Picker::new(vec![]);
        assert!(p.is_empty());
        assert_eq!(p.len(), 0);
        assert_eq!(p.cursor, 0);
        assert!(p.selected().is_none());
        assert!(p.selected_indices().is_empty());
        assert!(p.selected_items().is_empty());
        assert!(p.current_preview().is_none());
    }

    #[test]
    fn empty_picker_navigation_is_noop() {
        let mut p = Picker::new(vec![]);
        p.move_down();
        p.move_up();
        p.move_top();
        p.move_bottom();
        assert_eq!(p.cursor, 0);
        assert!(p.is_empty());
    }

    #[test]
    fn set_query_resets_cursor() {
        let mut p = Picker::new(vec![item(0, "alpha"), item(1, "beta")]);
        p.cursor = 1;
        p.set_query("a");
        assert_eq!(p.cursor, 0);
    }

    #[test]
    fn append_query_builds_and_filters() {
        let mut p = Picker::new(vec![item(0, "apple"), item(1, "berry"), item(2, "cherry")]);
        p.append_query('a');
        assert_eq!(p.query, "a");
        assert_eq!(p.len(), 1); // apple
        p.append_query('p');
        assert_eq!(p.query, "ap");
        assert_eq!(p.len(), 1); // apple
    }

    #[test]
    fn backspace_query_and_clear_query() {
        let mut p = Picker::new(vec![item(0, "alpha"), item(1, "beta")]);
        p.set_query("alp");
        assert_eq!(p.len(), 1);
        p.backspace_query();
        assert_eq!(p.query, "al");
        assert_eq!(p.len(), 1);
        p.clear_query();
        assert_eq!(p.query, "");
        assert_eq!(p.len(), 2);
    }

    #[test]
    fn query_with_no_matches() {
        let mut p = Picker::new(vec![item(0, "alpha"), item(1, "beta")]);
        p.set_query("zzz");
        assert!(p.is_empty());
        assert_eq!(p.cursor, 0);
        assert!(p.selected().is_none());
    }

    #[test]
    fn add_item_refreshes_filter() {
        let mut p = Picker::new(vec![item(0, "alpha")]);
        p.set_query("b");
        assert_eq!(p.len(), 0);
        p.add_item(item(1, "beta"));
        assert_eq!(p.len(), 1);
        assert_eq!(p.selected().unwrap().text, "beta");
    }

    #[test]
    fn move_down_clamps_at_bottom() {
        let mut p = Picker::new(vec![item(0, "a"), item(1, "b")]);
        p.move_down();
        p.move_down();
        p.move_down();
        assert_eq!(p.cursor, 1);
    }

    #[test]
    fn move_up_clamps_at_top() {
        let mut p = Picker::new(vec![item(0, "a"), item(1, "b")]);
        p.cursor = 1;
        p.move_up();
        p.move_up();
        assert_eq!(p.cursor, 0);
    }

    #[test]
    fn move_top_and_bottom() {
        let mut p = Picker::new((0..5).map(|i| item(i, &format!("item{i}"))).collect());
        p.cursor = 2;
        p.move_bottom();
        assert_eq!(p.cursor, 4);
        p.move_top();
        assert_eq!(p.cursor, 0);
    }

    #[test]
    fn selected_and_selected_items() {
        let items = vec![item(0, "alpha"), item(1, "beta")];
        let mut p = Picker::new(items);
        p.cursor = 1;
        assert_eq!(p.selected().unwrap().text, "beta");
        assert_eq!(p.selected_indices(), vec![1]);
        assert_eq!(p.selected_items().len(), 1);
    }

    #[test]
    fn current_preview() {
        let items = vec![
            PickerItem {
                id: 0,
                text: "a.rs".into(),
                display: "a.rs".into(),
                preview: Some("fn main() {}".into()),
                icon: None,
                kind: None,
            },
            item(1, "b.rs"),
        ];
        let p = Picker::new(items);
        assert_eq!(p.current_preview(), Some("fn main() {}"));
    }

    // ========================================================================
    // Multi-select tests
    // ========================================================================

    #[test]
    fn toggle_selection_tracks_indices() {
        let mut p = Picker::new(vec![item(0, "a"), item(1, "b"), item(2, "c")]).with_multi_select();
        p.toggle_selection(); // select item 0
        p.move_down();
        p.toggle_selection(); // select item 1
        p.move_down();
        // item 2 is not selected
        let mut selected = p.selected_indices();
        selected.sort();
        assert_eq!(selected, vec![0, 1]);

        p.move_up();
        p.toggle_selection(); // deselect item 1
        let mut selected = p.selected_indices();
        selected.sort();
        assert_eq!(selected, vec![0]);
    }

    #[test]
    fn multi_select_without_any_selection_falls_back_to_cursor() {
        let mut p = Picker::new(vec![item(0, "a"), item(1, "b")]).with_multi_select();
        p.cursor = 1;
        assert_eq!(p.selected_indices(), vec![1]);
    }

    #[test]
    fn toggle_selection_outside_filtered_range_is_noop() {
        let mut p = Picker::new(vec![]).with_multi_select();
        p.toggle_selection();
        assert!(p.selection.is_empty());
    }

    // ========================================================================
    // visible_items tests
    // ========================================================================

    #[test]
    fn visible_items_bounds() {
        let mut p = Picker::new((0..20).map(|i| item(i, &format!("item{i}"))).collect());
        p.cursor = 0;
        assert_eq!(p.visible_items(5).len(), 5);

        p.cursor = 19;
        let visible = p.visible_items(5);
        // Window is centered, but clamped to the end of the list.
        assert_eq!(visible.len(), 3);
        // Last visible item should be the last filtered item.
        assert_eq!(visible.last().unwrap().0, 19);
    }

    #[test]
    fn visible_items_height_larger_than_list() {
        let p = Picker::new(vec![item(0, "a"), item(1, "b")]);
        assert_eq!(p.visible_items(10).len(), 2);
    }

    #[test]
    fn visible_items_height_zero() {
        let p = Picker::new(vec![item(0, "a")]);
        assert!(p.visible_items(0).is_empty());
    }

    #[test]
    fn visible_items_indices_increase() {
        let p = Picker::new((0..50).map(|i| item(i, &format!("item{i}"))).collect());
        let visible = p.visible_items(10);
        for window in visible.windows(2) {
            assert!(window[0].0 < window[1].0);
        }
    }

    #[test]
    fn visible_items_includes_highlights() {
        let mut p = Picker::new(vec![item(0, "hello"), item(1, "world")]);
        p.set_query("he");
        let visible = p.visible_items(5);
        assert_eq!(visible.len(), 1);
        assert_eq!(visible[0].2.as_ref().unwrap().as_slice(), &[0, 1]);
    }

    // ========================================================================
    // Layout / builder tests
    // ========================================================================

    #[test]
    fn with_layout_changes_layout() {
        let p = Picker::new(vec![item(0, "a")]).with_layout(PickerLayout::Vertical);
        assert_eq!(p.layout, PickerLayout::Vertical);
    }

    #[test]
    fn default_layout_is_horizontal() {
        let p = Picker::new(vec![item(0, "a")]);
        assert_eq!(p.layout, PickerLayout::Horizontal);
    }

    #[test]
    fn center_layout_stores_dimensions() {
        let p = Picker::new(vec![item(0, "a")]).with_layout(PickerLayout::Center {
            width: 60,
            height: 20,
        });
        assert!(matches!(
            p.layout,
            PickerLayout::Center {
                width: 60,
                height: 20
            }
        ));
    }

    // ========================================================================
    // Rendering tests
    // ========================================================================

    fn row_text(grid: &Grid, row: usize, width: usize) -> String {
        (0..width)
            .filter_map(|c| grid.get(row, c).map(|cell| cell.ch))
            .collect()
    }

    #[test]
    fn render_to_grid_returns_zero_when_row_out_of_bounds() {
        let p = Picker::new(vec![item(0, "a")]);
        let mut grid = Grid::new(10, 2);
        assert_eq!(p.render_to_grid(&mut grid, 5, 0, 10, 5), 0);
    }

    #[test]
    fn render_to_grid_returns_zero_when_height_zero() {
        let p = Picker::new(vec![item(0, "a")]);
        let mut grid = Grid::new(10, 2);
        assert_eq!(p.render_to_grid(&mut grid, 0, 0, 10, 0), 0);
    }

    #[test]
    fn render_to_grid_query_only_when_height_one() {
        let p = Picker::new(vec![item(0, "a")]);
        let mut grid = Grid::new(10, 2);
        let drawn = p.render_to_grid(&mut grid, 0, 0, 10, 1);
        assert_eq!(drawn, 1);
        assert!(row_text(&grid, 0, 10).contains('>'));
    }

    #[test]
    fn render_to_grid_uses_display_field() {
        let p = Picker::new(vec![item_with_display(0, "hello", "1 hello")]);
        let mut grid = Grid::new(40, 5);
        p.render_to_grid(&mut grid, 0, 0, 40, 5);
        let text = row_text(&grid, 1, 40);
        assert!(text.contains("1 hello"));
    }

    #[test]
    fn render_to_grid_highlights_selected_row() {
        let p = Picker::new(vec![item(0, "a"), item(1, "b")]);
        let mut grid = Grid::new(10, 5);
        p.render_to_grid(&mut grid, 0, 0, 10, 5);
        // First item is selected -> background should be WHITE.
        let selected_cell = grid.get(1, 0).unwrap();
        assert_eq!(selected_cell.bg, Color::WHITE);
        assert_eq!(selected_cell.fg, Color::BLACK);

        // Second item is not selected -> background should be BLACK.
        let unselected_cell = grid.get(2, 0).unwrap();
        assert_eq!(unselected_cell.bg, Color::BLACK);
        assert_eq!(unselected_cell.fg, Color::WHITE);
    }

    #[test]
    fn render_to_grid_truncates_wide_text() {
        let p = Picker::new(vec![item(0, "1234567890")]);
        let mut grid = Grid::new(5, 5);
        p.render_to_grid(&mut grid, 0, 0, 5, 5);
        let text = row_text(&grid, 1, 5);
        assert!(text.starts_with("12345"));
        assert!(!text.contains('6'));
    }

    #[test]
    fn render_to_grid_with_unicode_and_query() {
        let mut p = Picker::new(vec![item(0, "中文"), item(1, "hello")]);
        p.set_query("中");
        let mut grid = Grid::new(10, 5);
        let drawn = p.render_to_grid(&mut grid, 0, 0, 10, 5);
        assert_eq!(drawn, 2); // query + 1 filtered item
        let text = row_text(&grid, 1, 10);
        assert!(text.contains('中'));
    }

    #[test]
    fn render_to_grid_does_not_overflow_grid() {
        let p = Picker::new(vec![item(0, "hello world")]);
        let mut grid = Grid::new(5, 2);
        let drawn = p.render_to_grid(&mut grid, 0, 0, 10, 5);
        assert_eq!(drawn, 2);
        // The grid is only 5 wide, so text should be clipped to 5 columns.
        let text = row_text(&grid, 1, 5);
        assert!(text.starts_with("hello"));
    }

    // ========================================================================
    // Builtins tests
    // ========================================================================

    #[test]
    fn builtin_buffers() {
        let p = builtins::buffers(&[(1, "main.rs".into()), (2, "lib.rs".into())]);
        assert_eq!(p.len(), 2);
        let first = &p.items[0];
        assert_eq!(first.text, "main.rs");
        assert_eq!(first.display, "1 main.rs");
        assert_eq!(first.kind.as_deref(), Some("buffer"));
    }

    #[test]
    fn builtin_oldfiles() {
        let paths = vec!["a.txt".into(), "b.txt".into()];
        let p = builtins::oldfiles(&paths);
        assert_eq!(p.len(), 2);
        assert_eq!(p.items[0].text, "a.txt");
        assert_eq!(p.items[0].kind.as_deref(), Some("oldfile"));
    }

    #[test]
    fn builtin_find_files() {
        let dir = tempfile::tempdir().unwrap();
        std::fs::write(dir.path().join("a.txt"), "").unwrap();
        std::fs::create_dir(dir.path().join("sub")).unwrap();
        std::fs::write(dir.path().join("sub/b.txt"), "").unwrap();

        let p = builtins::find_files(dir.path());
        assert_eq!(p.len(), 3); // a.txt, sub, sub/b.txt
        let texts: std::collections::HashSet<_> = p.items.iter().map(|i| i.text.clone()).collect();
        assert!(texts.contains("a.txt"));
        assert!(texts.contains("sub"));
        assert!(texts.contains("sub/b.txt"));

        // Directory entries should have a folder icon, files a document icon.
        let sub_item = p.items.iter().find(|i| i.text == "sub").unwrap();
        assert_eq!(sub_item.icon, Some('📁'));
        let file_item = p.items.iter().find(|i| i.text == "a.txt").unwrap();
        assert_eq!(file_item.icon, Some('📄'));
        assert_eq!(file_item.kind.as_deref(), Some("file"));
    }

    // ========================================================================
    // Property tests
    // ========================================================================

    quickcheck! {
        fn prop_scorer_score_and_indices_agree(query: String, candidate: String) -> bool {
            let s = FzfScorer;
            let score = s.score(&query, &candidate);
            let indices = s.match_indices(&query, &candidate);
            match (score, indices) {
                (Some(_), Some(idx)) => idx.len() == query.chars().count(),
                (None, None) => true,
                _ => false,
            }
        }
    }

    quickcheck! {
        fn prop_scorer_score_non_negative_when_some(query: String, candidate: String) -> bool {
            let s = FzfScorer;
            s.score(&query, &candidate).map_or(true, |score| score >= 0.0)
        }
    }

    quickcheck! {
        fn prop_picker_filter_reduces_or_preserves_len(items: Vec<String>, query: String) -> bool {
            let picker_items: Vec<PickerItem> = items
                .into_iter()
                .enumerate()
                .map(|(id, text)| item(id, &text))
                .collect();
            let mut p = Picker::new(picker_items);
            p.set_query(&query);
            p.len() <= p.items.len()
        }
    }

    quickcheck! {
        fn prop_picker_cursor_stays_in_bounds(items: Vec<String>, query: String, moves: Vec<u8>) -> bool {
            let picker_items: Vec<PickerItem> = items
                .into_iter()
                .enumerate()
                .map(|(id, text)| item(id, &text))
                .collect();
            let mut p = Picker::new(picker_items);
            p.set_query(&query);
            for m in moves {
                match m % 4 {
                    0 => p.move_down(),
                    1 => p.move_up(),
                    2 => p.move_top(),
                    _ => p.move_bottom(),
                }
                if p.len() == 0 {
                    if p.cursor != 0 { return false; }
                } else if p.cursor >= p.len() {
                    return false;
                }
            }
            true
        }
    }

    quickcheck! {
        fn prop_picker_selected_indices_are_valid(items: Vec<String>, query: String) -> bool {
            let picker_items: Vec<PickerItem> = items
                .into_iter()
                .enumerate()
                .map(|(id, text)| item(id, &text))
                .collect();
            let mut p = Picker::new(picker_items);
            p.set_query(&query);
            p.selected_indices().iter().all(|&idx| idx < p.items.len())
        }
    }

    quickcheck! {
        fn prop_visible_items_bounded_by_height(items: Vec<String>, height: u8) -> bool {
            let picker_items: Vec<PickerItem> = items
                .into_iter()
                .enumerate()
                .map(|(id, text)| item(id, &text))
                .collect();
            let p = Picker::new(picker_items);
            let height = height as usize;
            let visible = p.visible_items(height);
            visible.len() <= height && visible.len() <= p.len()
        }
    }

    quickcheck! {
        fn prop_render_to_grid_draws_at_most_height(items: Vec<String>, height: u8) -> TestResult {
            let picker_items: Vec<PickerItem> = items
                .into_iter()
                .enumerate()
                .map(|(id, text)| item(id, &text))
                .collect();
            let p = Picker::new(picker_items);
            let height = height as usize;
            let mut grid = Grid::new(20, height.max(1));
            let drawn = p.render_to_grid(&mut grid, 0, 0, 20, height);
            TestResult::from_bool(drawn <= height.max(1))
        }
    }

    quickcheck! {
        fn prop_truncate_respects_width(text: String, width: u8) -> bool {
            let width = width as usize;
            let truncated = picker::truncate(&text, width);
            let display_width: usize = truncated
                .chars()
                .map(|ch| unicode_width::UnicodeWidthChar::width(ch).unwrap_or(1))
                .sum();
            display_width <= width
        }
    }
}
