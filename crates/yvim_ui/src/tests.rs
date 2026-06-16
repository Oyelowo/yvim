use quickcheck::{Arbitrary, Gen, TestResult, quickcheck};
use std::collections::HashSet;

use super::*;

// ---------------------------------------------------------------------------
// Existing coverage (preserved from the inline test module)
// ---------------------------------------------------------------------------

#[test]
fn test_window_split() {
    let mut tab = Tabpage::new(TabpageId(1), 80, 24);
    tab.split(SplitDirection::Horizontal, 0.5);
    assert_eq!(tab.windows.len(), 2);
    let w1 = tab.current_window();
    assert_eq!(w1.width, 40);
}

#[test]
fn test_tab_navigation() {
    let mut ui = UIManager::new();
    ui.new_tab(80, 24);
    ui.new_tab(80, 24);
    assert_eq!(ui.tabpages.len(), 3);
    assert_eq!(ui.current_tab, 2); // new_tab switches to the new tab
    ui.next_tab();
    assert_eq!(ui.current_tab, 0); // wraps around
    ui.prev_tab();
    assert_eq!(ui.current_tab, 2); // wraps backward
}

#[test]
fn test_float_window() {
    let mut tab = Tabpage::new(TabpageId(1), 80, 24);
    let id = tab.add_float(
        FloatConfig {
            row: 5,
            col: 10,
            width: 20,
            height: 10,
            anchor: Anchor::NorthWest,
            border: BorderStyle::Rounded,
            zindex: 50,
        },
        2,
    );
    assert!(tab.windows.get(&id).unwrap().float_config.is_some());
}

#[test]
fn test_split_ratio_validation() {
    let mut tab = Tabpage::new(TabpageId(1), 80, 24);
    tab.split(SplitDirection::Horizontal, 0.0);
    let w1 = tab.current_window().width;
    let w2 = tab.windows.values().map(|w| w.width).min().unwrap();
    assert!(w1 >= 4, "clamped ratio prevents zero-width windows");
    assert!(w2 >= 4, "clamped ratio prevents zero-width windows");
}

#[test]
fn test_resize_layout_math() {
    let mut tab = Tabpage::new(TabpageId(1), 80, 24);
    tab.split(SplitDirection::Horizontal, 0.5);
    tab.resize(100, 30);
    let total_width: usize = tab.windows.values().map(|w| w.width).sum();
    assert_eq!(total_width, 100);
}

#[test]
fn test_close_window_lifecycle() {
    let mut tab = Tabpage::new(TabpageId(1), 80, 24);
    let original = tab.current_window;
    tab.split(SplitDirection::Horizontal, 0.5);
    tab.close_window(original);
    assert!(!tab.windows.contains_key(&original));
    assert!(tab.windows.contains_key(&tab.current_window));
}

#[test]
fn test_cursor_visible_after_resize() {
    let mut tab = Tabpage::new(TabpageId(1), 80, 24);
    tab.current_window_mut().move_cursor_to(100, 0);
    tab.resize(80, 10);
    let win = tab.current_window();
    assert!(win.view.top_line <= win.view.cursor.line);
}

#[test]
fn test_manager_tab_lifecycle() {
    let mut ui = UIManager::new();
    let _t1 = ui.new_tab(80, 24);
    let _t2 = ui.new_tab(80, 24);
    assert_eq!(ui.tabpages.len(), 3);
    ui.close_tab(0);
    assert_eq!(ui.tabpages.len(), 2);
    assert!(ui.current_tab < ui.tabpages.len());
    ui.goto_tab(0);
    assert_eq!(ui.current_tab, 0);
}

// ---------------------------------------------------------------------------
// Window-level unit tests
// ---------------------------------------------------------------------------

#[test]
fn window_default_options() {
    let opts = WindowOptions::default();
    assert!(opts.number);
    assert!(opts.cursorline);
    assert!(opts.foldenable);
    assert!(!opts.wrap);
    assert!(!opts.relativenumber);
}

#[test]
fn window_default_terminal_id_is_none() {
    let win = Window::new(WindowId(1), 1, 0, 0, 80, 24);
    assert_eq!(win.terminal_id, None);
}

#[test]
fn window_content_height_accounts_for_decorations() {
    let mut win = Window::new(WindowId(1), 1, 0, 0, 80, 24);
    assert_eq!(win.content_height(), 23); // 24 - statusline_height(1)

    win.winbar_height = 2;
    assert_eq!(win.content_height(), 21);

    win.statusline_height = 0;
    win.winbar_height = 0;
    assert_eq!(win.content_height(), 24);

    win.statusline_height = 100;
    assert_eq!(win.content_height(), 0); // saturating
}

#[test]
fn window_content_y() {
    let mut win = Window::new(WindowId(1), 1, 5, 10, 80, 24);
    assert_eq!(win.content_y(), 10);
    win.winbar_height = 2;
    assert_eq!(win.content_y(), 12);
}

#[test]
fn window_move_cursor_ensures_visibility() {
    let mut win = Window::new(WindowId(1), 1, 0, 0, 80, 24);
    win.move_cursor_to(0, 0);
    assert_eq!(win.view.cursor.line, 0);
    assert_eq!(win.view.top_line, 0);

    win.move_cursor_to(50, 7);
    assert_eq!(win.view.cursor.line, 50);
    assert!(win.view.top_line > 0);
    // Cursor must be on the visible screen.
    let bottom = win.view.top_line + win.content_height();
    assert!(
        win.view.cursor.line >= win.view.top_line && win.view.cursor.line < bottom,
        "cursor should be inside the visible range"
    );
}

#[test]
fn window_scroll_up_saturates() {
    let mut win = Window::new(WindowId(1), 1, 0, 0, 80, 24);
    win.view.top_line = 5;
    win.scroll_up(10);
    assert_eq!(win.view.top_line, 0);
}

#[test]
fn window_scroll_down_clamps() {
    let mut win = Window::new(WindowId(1), 1, 0, 0, 80, 24);
    win.scroll_down(1_000, 30);
    let max_top = 30usize.saturating_sub(win.content_height());
    assert_eq!(win.view.top_line, max_top);
}

#[test]
fn window_scroll_down_with_small_buffer() {
    let mut win = Window::new(WindowId(1), 1, 0, 0, 80, 24);
    win.view.top_line = 0;
    win.scroll_down(5, 3);
    assert_eq!(win.view.top_line, 0);
}

// ---------------------------------------------------------------------------
// Tabpage unit tests
// ---------------------------------------------------------------------------

#[test]
fn tabpage_new_has_full_screen_window() {
    let tab = Tabpage::new(TabpageId(7), 80, 24);
    assert_eq!(tab.id, TabpageId(7));
    assert_eq!(tab.width, 80);
    assert_eq!(tab.height, 24);
    assert_eq!(tab.windows.len(), 1);

    let win = tab.current_window();
    assert_eq!(win.x, 0);
    assert_eq!(win.y, 0);
    assert_eq!(win.width, 80);
    assert_eq!(win.height, 24);
}

#[test]
fn tabpage_split_vertical_updates_heights() {
    let mut tab = Tabpage::new(TabpageId(1), 80, 24);
    tab.split(SplitDirection::Vertical, 0.5);
    let total_height: usize = tab.windows.values().map(|w| w.height).sum();
    assert_eq!(total_height, 24);
    assert_eq!(tab.windows.len(), 2);
}

#[test]
fn tabpage_split_switches_current_to_new_window() {
    let mut tab = Tabpage::new(TabpageId(1), 80, 24);
    let old = tab.current_window;
    tab.split(SplitDirection::Horizontal, 0.5);
    assert_ne!(tab.current_window, old);
    assert!(tab.windows.contains_key(&tab.current_window));
}

#[test]
fn tabpage_split_clamps_extreme_ratios() {
    let mut tab = Tabpage::new(TabpageId(1), 100, 24);
    tab.split(SplitDirection::Horizontal, -10.0);
    let min_w = tab.windows.values().map(|w| w.width).min().unwrap();
    assert!(min_w >= 5, "ratio clamped to 0.05");

    let mut tab = Tabpage::new(TabpageId(2), 100, 24);
    tab.split(SplitDirection::Horizontal, 10.0);
    let min_w = tab.windows.values().map(|w| w.width).min().unwrap();
    assert!(min_w >= 5, "ratio clamped to 0.95");
}

#[test]
fn tabpage_multiple_splits_layout_consistent() {
    let mut tab = Tabpage::new(TabpageId(1), 80, 24);
    tab.split(SplitDirection::Horizontal, 0.5);
    tab.split(SplitDirection::Vertical, 0.5);
    tab.split(SplitDirection::Horizontal, 0.5);

    assert_layout_matches_windows(&tab);
    assert!(area_sum_equals_viewport(&tab));
    assert!(all_windows_in_bounds(&tab));
}

#[test]
fn tabpage_close_window_updates_layout_tree() {
    let mut tab = Tabpage::new(TabpageId(1), 80, 24);
    tab.split(SplitDirection::Horizontal, 0.5);
    let to_close = tab.current_window;
    tab.close_window(to_close);

    assert!(!tab.windows.contains_key(&to_close));
    assert_eq!(tab.windows.len(), 1);
    assert_layout_matches_windows(&tab);
}

#[test]
fn tabpage_close_only_window_is_noop() {
    let mut tab = Tabpage::new(TabpageId(1), 80, 24);
    let only = tab.current_window;
    tab.close_window(only);
    assert_eq!(tab.windows.len(), 1);
    assert_eq!(tab.current_window, only);
}

#[test]
fn tabpage_close_invalid_window_is_noop() {
    let mut tab = Tabpage::new(TabpageId(1), 80, 24);
    tab.close_window(WindowId(999));
    assert_eq!(tab.windows.len(), 1);
}

#[test]
fn tabpage_get_window_missing_returns_none() {
    let mut tab = Tabpage::new(TabpageId(1), 80, 24);
    assert!(tab.get_window(WindowId(42)).is_none());
    assert!(tab.get_window_mut(WindowId(42)).is_none());
}

#[test]
fn tabpage_current_window_fallback_when_current_removed_externally() {
    let mut tab = Tabpage::new(TabpageId(1), 80, 24);
    // Simulate an external mutation by clearing the map, then restoring one window
    // with a different id. `current_window_mut` must fall back gracefully.
    tab.windows.clear();
    let fallback = WindowId(99);
    tab.windows
        .insert(fallback, Window::new(fallback, 1, 0, 0, 80, 24));

    let win = tab.current_window_mut();
    assert_eq!(win.id, fallback);
    assert_eq!(tab.current_window, fallback);
}

#[test]
fn tabpage_add_float_isolated_from_layout_tree() {
    let mut tab = Tabpage::new(TabpageId(1), 80, 24);
    let float = tab.add_float(
        FloatConfig {
            row: 2,
            col: 3,
            width: 20,
            height: 10,
            anchor: Anchor::Center,
            border: BorderStyle::Single,
            zindex: 10,
        },
        5,
    );

    assert!(tab.windows.contains_key(&float));
    let win = tab.windows.get(&float).unwrap();
    assert_eq!(win.x, 3);
    assert_eq!(win.y, 2);
    assert_eq!(win.width, 20);
    assert_eq!(win.height, 10);
    assert!(win.float_config.is_some());

    // Floats are not part of the tiled layout tree.
    let leaves = collect_leaf_ids(&tab.root);
    assert!(!leaves.contains(&float));
}

#[test]
fn tabpage_resize_preserves_float_position() {
    let mut tab = Tabpage::new(TabpageId(1), 80, 24);
    let float = tab.add_float(
        FloatConfig {
            row: 2,
            col: 3,
            width: 20,
            height: 10,
            anchor: Anchor::NorthWest,
            border: BorderStyle::None,
            zindex: 1,
        },
        5,
    );

    tab.resize(120, 40);
    let win = tab.windows.get(&float).unwrap();
    assert_eq!(win.x, 3);
    assert_eq!(win.y, 2);
    assert_eq!(win.width, 20);
    assert_eq!(win.height, 10);
}

#[test]
fn tabpage_resize_maintains_layout_invariants() {
    let mut tab = Tabpage::new(TabpageId(1), 80, 24);
    tab.split(SplitDirection::Horizontal, 0.33);
    tab.split(SplitDirection::Vertical, 0.66);
    tab.resize(120, 40);

    assert_layout_matches_windows(&tab);
    assert!(area_sum_equals_viewport(&tab));
    assert!(all_windows_in_bounds(&tab));
}

#[test]
fn tabpage_resize_zero_dimensions_does_not_panic() {
    let mut tab = Tabpage::new(TabpageId(1), 80, 24);
    tab.split(SplitDirection::Horizontal, 0.5);
    tab.resize(0, 0);
    assert!(tab.windows.values().all(|w| w.width == 0 && w.height == 0));
}

#[test]
fn tabpage_cursor_visible_after_split_and_resize() {
    let mut tab = Tabpage::new(TabpageId(1), 80, 24);
    tab.current_window_mut().move_cursor_to(100, 0);
    tab.split(SplitDirection::Horizontal, 0.5);
    tab.resize(80, 10);
    let win = tab.current_window();
    assert!(win.view.top_line <= win.view.cursor.line);
}

// ---------------------------------------------------------------------------
// UIManager unit tests
// ---------------------------------------------------------------------------

#[test]
fn manager_default_equals_new() {
    let a = UIManager::new();
    let b = UIManager::default();
    assert_eq!(a.tabpages.len(), b.tabpages.len());
    assert_eq!(a.current_tab, b.current_tab);
}

#[test]
fn manager_new_has_one_tab() {
    let ui = UIManager::new();
    assert_eq!(ui.tabpages.len(), 1);
    assert_eq!(ui.current_tab, 0);
}

#[test]
fn manager_new_tab_ids_and_switching() {
    let mut ui = UIManager::new();
    assert_eq!(ui.new_tab(80, 24), TabpageId(2));
    assert_eq!(ui.new_tab(80, 24), TabpageId(3));
    assert_eq!(ui.current_tab, 2);
    assert_eq!(ui.current_tab().id, TabpageId(3));
}

#[test]
fn manager_close_tab_adjusts_current() {
    let mut ui = UIManager::new();
    ui.new_tab(80, 24); // tab 2, current=1
    ui.new_tab(80, 24); // tab 3, current=2
    ui.goto_tab(0);
    ui.close_tab(0);
    assert_eq!(ui.tabpages.len(), 2);
    assert_eq!(ui.current_tab, 0);
}

#[test]
fn manager_close_tab_last_preserved() {
    let mut ui = UIManager::new();
    ui.close_tab(0);
    assert_eq!(ui.tabpages.len(), 1);
}

#[test]
fn manager_close_tab_out_of_bounds_is_noop() {
    let mut ui = UIManager::new();
    ui.close_tab(5);
    assert_eq!(ui.tabpages.len(), 1);
}

#[test]
fn manager_next_prev_wrap_with_one_tab() {
    let mut ui = UIManager::new();
    ui.next_tab();
    assert_eq!(ui.current_tab, 0);
    ui.prev_tab();
    assert_eq!(ui.current_tab, 0);
}

#[test]
fn manager_goto_tab_out_of_bounds_is_noop() {
    let mut ui = UIManager::new();
    ui.goto_tab(100);
    assert_eq!(ui.current_tab, 0);
}

#[test]
fn manager_resize_all_updates_every_tab() {
    let mut ui = UIManager::new();
    ui.new_tab(80, 24);
    ui.new_tab(100, 30);
    ui.resize_all(200, 60);
    assert!(ui.tabpages.iter().all(|t| t.width == 200 && t.height == 60));
}

#[test]
fn manager_set_next_tab_id() {
    let mut ui = UIManager::new();
    ui.set_next_tab_id(100);
    assert_eq!(ui.new_tab(80, 24), TabpageId(100));
    assert_eq!(ui.new_tab(80, 24), TabpageId(101));
}

// ---------------------------------------------------------------------------
// Layout tree helpers and property tests
// ---------------------------------------------------------------------------

fn collect_leaf_ids(node: &LayoutNode) -> Vec<WindowId> {
    match node {
        LayoutNode::Leaf(id) => vec![*id],
        LayoutNode::Split { left, right, .. } => {
            let mut ids = collect_leaf_ids(left);
            ids.extend(collect_leaf_ids(right));
            ids
        }
    }
}

fn assert_layout_matches_windows(tab: &Tabpage) {
    let leaves: HashSet<_> = collect_leaf_ids(&tab.root).into_iter().collect();
    let windows: HashSet<_> = tab.windows.keys().copied().collect();
    assert_eq!(
        leaves, windows,
        "layout leaves must exactly match the window set"
    );
}

fn all_windows_in_bounds(tab: &Tabpage) -> bool {
    tab.windows.values().all(|w| {
        w.width > 0 && w.height > 0 && w.x + w.width <= tab.width && w.y + w.height <= tab.height
    })
}

fn area_sum_equals_viewport(tab: &Tabpage) -> bool {
    let total: usize = tab.windows.values().map(|w| w.width * w.height).sum();
    total == tab.width * tab.height
}

#[derive(Clone, Debug)]
enum TabOp {
    SplitHorizontal(f64),
    SplitVertical(f64),
    Close(u8),
    Resize(u8, u8),
}

impl Arbitrary for TabOp {
    fn arbitrary(g: &mut Gen) -> Self {
        match u8::arbitrary(g) % 4 {
            0 => TabOp::SplitHorizontal(ratio(g)),
            1 => TabOp::SplitVertical(ratio(g)),
            2 => TabOp::Close(u8::arbitrary(g)),
            _ => TabOp::Resize(u8::arbitrary(g), u8::arbitrary(g)),
        }
    }
}

fn ratio(g: &mut Gen) -> f64 {
    let n: u8 = u8::arbitrary(g);
    f64::from(n) / 255.0
}

fn apply_tab_ops(tab: &mut Tabpage, ops: &[TabOp]) {
    for op in ops {
        match *op {
            TabOp::SplitHorizontal(r) => tab.split(SplitDirection::Horizontal, r),
            TabOp::SplitVertical(r) => tab.split(SplitDirection::Vertical, r),
            TabOp::Close(idx) => {
                let len = tab.windows.len();
                if len > 1 {
                    let ids: Vec<_> = tab.windows.keys().copied().collect();
                    let id = ids[usize::from(idx) % len];
                    tab.close_window(id);
                }
            }
            TabOp::Resize(w, h) => {
                tab.resize(usize::from(w) + 20, usize::from(h) + 10);
            }
        }
    }
}

fn check_tab_invariants(tab: &Tabpage) -> bool {
    if tab.windows.is_empty() {
        return false;
    }
    if !tab.windows.contains_key(&tab.current_window) {
        return false;
    }
    let leaves = collect_leaf_ids(&tab.root);
    let leaf_set: HashSet<_> = leaves.iter().copied().collect();
    let window_set: HashSet<_> = tab.windows.keys().copied().collect();
    if leaf_set != window_set {
        return false;
    }
    if leaf_set.len() != leaves.len() {
        return false;
    }
    if !all_windows_in_bounds(tab) {
        return false;
    }
    if !area_sum_equals_viewport(tab) {
        return false;
    }
    true
}

fn tab_invariants_hold(tab: &Tabpage) -> TestResult {
    if check_tab_invariants(tab) {
        TestResult::passed()
    } else {
        TestResult::failed()
    }
}

#[test]
fn prop_tabpage_random_ops() {
    fn property(w: u8, h: u8, ops: Vec<TabOp>) -> TestResult {
        let mut tab = Tabpage::new(TabpageId(1), usize::from(w) + 20, usize::from(h) + 10);
        // Keep sequences short so the tab is always large enough for the
        // generated number of windows.
        apply_tab_ops(&mut tab, &ops.into_iter().take(8).collect::<Vec<_>>());
        tab_invariants_hold(&tab)
    }
    quickcheck(property as fn(u8, u8, Vec<TabOp>) -> TestResult);
}

#[test]
fn prop_tabpage_resize_preserves_invariants() {
    fn property(w1: u8, h1: u8, w2: u8, h2: u8, ops: Vec<TabOp>) -> TestResult {
        let mut tab = Tabpage::new(TabpageId(1), usize::from(w1) + 20, usize::from(h1) + 10);
        apply_tab_ops(&mut tab, &ops.into_iter().take(8).collect::<Vec<_>>());
        tab.resize(usize::from(w2) + 20, usize::from(h2) + 10);
        tab_invariants_hold(&tab)
    }
    quickcheck(property as fn(u8, u8, u8, u8, Vec<TabOp>) -> TestResult);
}

#[test]
fn prop_window_ensure_cursor_visible() {
    fn property(line: u32, col: u32, height: u8, _cursor_offset: u8) -> TestResult {
        // Keep dimensions small but non-zero.
        let height = usize::from(height % 50) + 5;
        let mut win = Window::new(WindowId(1), 1, 0, 0, 80, height);
        let line = usize::try_from(line).unwrap_or(usize::MAX);
        let col = usize::try_from(col).unwrap_or(usize::MAX);
        win.move_cursor_to(line, col);

        let ch = win.content_height();
        if ch == 0 {
            return TestResult::discard();
        }
        let visible = win.view.cursor.line >= win.view.top_line
            && win.view.cursor.line < win.view.top_line + ch;
        if visible {
            TestResult::passed()
        } else {
            TestResult::failed()
        }
    }
    quickcheck(property as fn(u32, u32, u8, u8) -> TestResult);
}
