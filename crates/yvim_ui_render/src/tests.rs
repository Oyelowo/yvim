//! Tests for the UI compositor.

use std::collections::HashMap;

use yvim_buffer::Buffer;
use yvim_colors::Theme;
use yvim_renderer::Grid;
use yvim_ui::UIManager;
use yvim_ui_terminal::TerminalManager;
use yvim_vim_engine::VimState;
use yvim_vim_search::SearchState;

use crate::{Compositor, RenderContext};

fn build_ctx<'a>(
    ui: &'a UIManager,
    vim: &'a VimState,
    buffers: &'a [Buffer],
    theme: &'a Theme,
    search_state: &'a SearchState,
    diagnostics: &'a HashMap<u64, Vec<(usize, usize, yvim_core::DiagnosticSeverity, String)>>,
    syntax_spans: &'a HashMap<u64, Vec<yvim_syntax::HighlightSpan>>,
    oil_trees: &'a HashMap<u64, yvim_ui_tree::FileTree>,
    terminals: &'a TerminalManager,
) -> RenderContext<'a> {
    RenderContext {
        ui,
        vim,
        buffers,
        diagnostics,
        syntax_spans,
        theme,
        oil_trees,
        search_state,
        message: None,
        popup: None,
        picker: None,
        menu: None,
        which_key: None,
        dashboard: None,
        notifications: None,
        terminals,
        show_bufferline: true,
        global_statusline: false,
        show_sign_column: true,
    }
}

fn setup() -> (UIManager, VimState, Theme, SearchState) {
    let mut ui = UIManager::new();
    ui.resize_all(80, 23);
    let vim = VimState::new();
    let theme = yvim_colors::default_dark();
    let search = SearchState::new();
    (ui, vim, theme, search)
}

#[test]
fn render_empty_editor_does_not_panic() {
    let (ui, vim, theme, search) = setup();
    let mut grid = Grid::new(80, 24);
    let buffers: Vec<Buffer> = Vec::new();
    let diagnostics = HashMap::new();
    let syntax_spans = HashMap::new();
    let oil_trees = HashMap::new();
    let terminals = TerminalManager::new();
    let ctx = build_ctx(
        &ui,
        &vim,
        &buffers,
        &theme,
        &search,
        &diagnostics,
        &syntax_spans,
        &oil_trees,
        &terminals,
    );
    Compositor::new().render(&ctx, &mut grid);
    assert_eq!(grid.height(), 24);
}

#[test]
fn render_single_window_with_buffer() {
    let (mut ui, vim, theme, search) = setup();
    let mut buf = Buffer::new(1);
    buf.set_text("hello world");
    let buffers = vec![buf];

    {
        let tab = ui.current_tab_mut();
        let win = tab.current_window_mut();
        win.buffer_id = 1;
    }

    let mut grid = Grid::new(80, 24);
    let diagnostics = HashMap::new();
    let syntax_spans = HashMap::new();
    let oil_trees = HashMap::new();
    let terminals = TerminalManager::new();
    let mut ctx = build_ctx(
        &ui,
        &vim,
        &buffers,
        &theme,
        &search,
        &diagnostics,
        &syntax_spans,
        &oil_trees,
        &terminals,
    );
    // Disable the bufferline so the first buffer line is not overwritten.
    ctx.show_bufferline = false;
    Compositor::new().render(&ctx, &mut grid);

    // The sign column is two cells wide, line numbers four cells wide.
    let cell = grid.get(0, 6).expect("cell exists");
    assert_eq!(cell.ch, 'h');
}

#[test]
fn render_bufferline_highlights_active_buffer() {
    let (mut ui, vim, theme, search) = setup();
    let mut a = Buffer::new(1);
    a.name = "a.rs".to_string();
    let mut b = Buffer::new(2);
    b.name = "b.rs".to_string();
    let buffers = vec![a, b];

    {
        let tab = ui.current_tab_mut();
        let win = tab.current_window_mut();
        win.buffer_id = 2;
    }

    let mut grid = Grid::new(80, 24);
    let diagnostics = HashMap::new();
    let syntax_spans = HashMap::new();
    let oil_trees = HashMap::new();
    let terminals = TerminalManager::new();
    let ctx = build_ctx(
        &ui,
        &vim,
        &buffers,
        &theme,
        &search,
        &diagnostics,
        &syntax_spans,
        &oil_trees,
        &terminals,
    );
    Compositor::new().render(&ctx, &mut grid);

    // Row 0 should contain the active buffer name.
    let row: String = (0..grid.width())
        .map(|c| grid.get(0, c).map(|cell| cell.ch).unwrap_or(' '))
        .collect();
    assert!(row.contains("b.rs"));
}

#[test]
fn render_float_overlays_tiled_window() {
    let (mut ui, vim, theme, search) = setup();
    let mut buf = Buffer::new(1);
    buf.set_text("underneath");
    let buffers = vec![buf];

    {
        let tab = ui.current_tab_mut();
        let win = tab.current_window_mut();
        win.buffer_id = 1;

        let float_id = tab.add_float(
            yvim_ui::FloatConfig {
                row: 1,
                col: 1,
                width: 20,
                height: 5,
                anchor: yvim_ui::Anchor::NorthWest,
                border: yvim_ui::BorderStyle::Single,
                zindex: 100,
            },
            1,
        );
        if let Some(float) = tab.windows.get_mut(&float_id) {
            float.buffer_id = 1;
        }
    }

    let mut grid = Grid::new(80, 24);
    let diagnostics = HashMap::new();
    let syntax_spans = HashMap::new();
    let oil_trees = HashMap::new();
    let terminals = TerminalManager::new();
    let ctx = build_ctx(
        &ui,
        &vim,
        &buffers,
        &theme,
        &search,
        &diagnostics,
        &syntax_spans,
        &oil_trees,
        &terminals,
    );
    Compositor::new().render(&ctx, &mut grid);

    // The float should have drawn something at its top-left corner.
    let top_left = grid.get(1, 1).expect("float top-left exists");
    assert_ne!(top_left.ch, ' ');
}

#[test]
fn render_dashboard_centered() {
    let (ui, vim, theme, search) = setup();
    let mut dashboard = yvim_ui_dashboard::Dashboard::new();
    dashboard.header = "YVIM".to_string();
    let mut grid = Grid::new(80, 24);

    let buffers: Vec<Buffer> = Vec::new();
    let diagnostics = HashMap::new();
    let syntax_spans = HashMap::new();
    let oil_trees = HashMap::new();
    let terminals = TerminalManager::new();
    let ctx = RenderContext {
        ui: &ui,
        vim: &vim,
        buffers: &buffers,
        diagnostics: &diagnostics,
        syntax_spans: &syntax_spans,
        theme: &theme,
        oil_trees: &oil_trees,
        search_state: &search,
        message: None,
        popup: None,
        picker: None,
        menu: None,
        which_key: None,
        dashboard: Some(&dashboard),
        notifications: None,
        terminals: &terminals,
        show_bufferline: true,
        global_statusline: false,
        show_sign_column: true,
    };

    Compositor::new().render(&ctx, &mut grid);

    // The header should appear somewhere in the content area.
    let found = (1..grid.height().saturating_sub(1)).any(|row| {
        let line: String = (0..grid.width())
            .map(|c| grid.get(row, c).map(|cell| cell.ch).unwrap_or(' '))
            .collect();
        line.contains("YVIM")
    });
    assert!(found);
}

#[test]
fn render_popup_clipped_at_grid_edge() {
    let (ui, vim, theme, search) = setup();
    let mut popup = yvim_ui_popup::Popup::new(
        vec!["hello".to_string()],
        yvim_ui_popup::PopupSize::new(100, 3),
    );
    popup.position = yvim_ui_popup::PopupPosition::new(0, 0);

    let buffers: Vec<Buffer> = Vec::new();
    let diagnostics = HashMap::new();
    let syntax_spans = HashMap::new();
    let oil_trees = HashMap::new();
    let terminals = TerminalManager::new();
    let ctx = RenderContext {
        ui: &ui,
        vim: &vim,
        buffers: &buffers,
        diagnostics: &diagnostics,
        syntax_spans: &syntax_spans,
        theme: &theme,
        oil_trees: &oil_trees,
        search_state: &search,
        message: None,
        popup: Some(&popup),
        picker: None,
        menu: None,
        which_key: None,
        dashboard: None,
        notifications: None,
        terminals: &terminals,
        show_bufferline: false,
        global_statusline: false,
        show_sign_column: true,
    };

    let mut grid = Grid::new(10, 10);
    Compositor::new().render(&ctx, &mut grid);

    // The popup content should be clipped but still drawn.
    let cell = grid.get(0, 0).expect("popup cell exists");
    assert_ne!(cell.ch, ' ');
}

#[test]
fn render_tiny_grid_does_not_panic() {
    let (ui, vim, theme, search) = setup();
    let mut grid = Grid::new(1, 1);
    let buffers: Vec<Buffer> = Vec::new();
    let diagnostics = HashMap::new();
    let syntax_spans = HashMap::new();
    let oil_trees = HashMap::new();
    let terminals = TerminalManager::new();
    let ctx = build_ctx(
        &ui,
        &vim,
        &buffers,
        &theme,
        &search,
        &diagnostics,
        &syntax_spans,
        &oil_trees,
        &terminals,
    );
    Compositor::new().render(&ctx, &mut grid);
    assert_eq!(grid.height(), 1);
}

#[test]
fn render_zero_width_grid_does_not_panic() {
    let (ui, vim, theme, search) = setup();
    let mut grid = Grid::new(0, 5);
    let buffers: Vec<Buffer> = Vec::new();
    let diagnostics = HashMap::new();
    let syntax_spans = HashMap::new();
    let oil_trees = HashMap::new();
    let terminals = TerminalManager::new();
    let ctx = build_ctx(
        &ui,
        &vim,
        &buffers,
        &theme,
        &search,
        &diagnostics,
        &syntax_spans,
        &oil_trees,
        &terminals,
    );
    Compositor::new().render(&ctx, &mut grid);
    assert_eq!(grid.width(), 0);
}

#[test]
fn syntax_color_lookup_within_span() {
    let mut theme = Theme::new("test");
    theme.add_highlight(
        yvim_colors::HighlightGroup::Comment,
        yvim_colors::HighlightStyle::new().with_fg(yvim_colors::Color::Rgb(255, 0, 0)),
    );

    let mut buf = Buffer::new(1);
    buf.set_text("// comment");
    buf.name = "test.rs".to_string();

    let highlighter = yvim_syntax::SyntaxHighlighter::new(yvim_syntax::rust());
    let spans = highlighter.highlight(&buf.to_string());
    let mut syntax_spans = HashMap::new();
    syntax_spans.insert(1, spans);

    let (ui, vim, _, search) = setup();
    let diagnostics = HashMap::new();
    let oil_trees = HashMap::new();
    let terminals = TerminalManager::new();
    let ctx = RenderContext {
        ui: &ui,
        vim: &vim,
        buffers: &[buf],
        diagnostics: &diagnostics,
        syntax_spans: &syntax_spans,
        theme: &theme,
        oil_trees: &oil_trees,
        search_state: &search,
        message: None,
        popup: None,
        picker: None,
        menu: None,
        which_key: None,
        dashboard: None,
        notifications: None,
        terminals: &terminals,
        show_bufferline: true,
        global_statusline: false,
        show_sign_column: true,
    };

    // The first two characters are inside the Comment span.
    assert!(ctx.syntax_color(1, 0).is_some());
}

#[test]
fn line_search_ranges_match_across_lines() {
    let mut search = SearchState::new();
    search.set_pattern(yvim_vim_search::SearchPattern {
        pattern: "cd".to_string(),
        direction: yvim_vim_search::SearchDirection::Forward,
        ..Default::default()
    });

    let mut buf = Buffer::new(1);
    buf.set_text("ab\ncd\nef");
    let ranges = crate::buffer_text::line_search_ranges(&search, &buf, 1);
    assert_eq!(ranges, vec![(0, 2)]);
}

#[test]
fn command_line_shows_message() {
    let (ui, vim, theme, search) = setup();
    let buffers: Vec<Buffer> = Vec::new();
    let mut grid = Grid::new(80, 24);
    let diagnostics = HashMap::new();
    let syntax_spans = HashMap::new();
    let oil_trees = HashMap::new();
    let terminals = TerminalManager::new();
    let ctx = RenderContext {
        ui: &ui,
        vim: &vim,
        buffers: &buffers,
        diagnostics: &diagnostics,
        syntax_spans: &syntax_spans,
        theme: &theme,
        oil_trees: &oil_trees,
        search_state: &search,
        message: Some("hello"),
        popup: None,
        picker: None,
        menu: None,
        which_key: None,
        dashboard: None,
        notifications: None,
        terminals: &terminals,
        show_bufferline: true,
        global_statusline: false,
        show_sign_column: true,
    };

    Compositor::new().render(&ctx, &mut grid);

    let last_row: String = (0..grid.width())
        .map(|c| {
            grid.get(grid.height() - 1, c)
                .map(|cell| cell.ch)
                .unwrap_or(' ')
        })
        .collect();
    assert!(last_row.contains("hello"));
}

#[test]
fn render_terminal_window_displays_emulator_screen() {
    let (mut ui, mut vim, theme, search) = setup();
    let mut terminals = TerminalManager::new();
    let term_id = terminals.create("/tmp", 80, 22);
    terminals
        .get_mut(term_id)
        .unwrap()
        .process_output(b"hello terminal\r\n");

    {
        let tab = ui.current_tab_mut();
        let win = tab.current_window_mut();
        win.terminal_id = Some(term_id);
    }
    vim.mode = yvim_vim_engine::Mode::Terminal;

    let buffers: Vec<Buffer> = Vec::new();
    let diagnostics = HashMap::new();
    let syntax_spans = HashMap::new();
    let oil_trees = HashMap::new();
    let ctx = build_ctx(
        &ui,
        &vim,
        &buffers,
        &theme,
        &search,
        &diagnostics,
        &syntax_spans,
        &oil_trees,
        &terminals,
    );

    let mut grid = Grid::new(80, 24);
    // Disable the bufferline so terminal content starts at row 0.
    let mut ctx = ctx;
    ctx.show_bufferline = false;
    Compositor::new().render(&ctx, &mut grid);

    // Terminal windows start at the left edge (no sign column/line numbers).
    let row: String = (0..grid.width())
        .map(|c| grid.get(0, c).map(|cell| cell.ch).unwrap_or(' '))
        .collect();
    assert!(row.contains("hello terminal"));

    // Cursor should be placed from the terminal emulator.
    assert_eq!(grid.cursor.row, 1);
    assert_eq!(grid.cursor.col, 0);
    assert_eq!(grid.cursor.shape, yvim_renderer::CursorShape::Block);
}
