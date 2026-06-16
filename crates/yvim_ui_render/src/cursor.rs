//! Cursor placement.

use yvim_renderer::{CursorShape, CursorState, Grid};
use yvim_ui::UIManager;
use yvim_ui_terminal::TerminalManager;
use yvim_vim_engine::Mode;

use crate::buffer_text::{LINE_NUMBER_WIDTH, SIGN_COLUMN_WIDTH};

/// Place the cursor on the grid based on the active window and Vim mode.
pub fn draw_cursor(grid: &mut Grid, ui: &UIManager, terminals: &TerminalManager, vim: &Mode) {
    let tab = ui.current_tab();
    let Some(active_win) = tab.get_window(tab.current_window) else {
        return;
    };

    // Terminal mode cursor is positioned from the active emulator screen.
    if *vim == Mode::Terminal
        && let Some(term_id) = active_win.terminal_id
        && let Some(emulator) = terminals.get(term_id)
    {
        let cursor_row = active_win.content_y() + emulator.screen().cursor_row();
        let cursor_col = active_win.x + emulator.screen().cursor_col();
        grid.cursor = CursorState {
            row: cursor_row,
            col: cursor_col,
            shape: CursorShape::Block,
            blink: false,
            visible: true,
        };
        return;
    }

    let line_num_width = if active_win.options.number {
        LINE_NUMBER_WIDTH
    } else {
        0
    };
    let cursor_row = active_win.content_y()
        + active_win
            .view
            .cursor
            .line
            .saturating_sub(active_win.view.top_line);
    let cursor_col = active_win.x
        + SIGN_COLUMN_WIDTH
        + line_num_width
        + active_win
            .view
            .cursor
            .col
            .saturating_sub(active_win.view.left_col);

    let (shape, blink) = match vim {
        Mode::Insert => (CursorShape::Line, true),
        Mode::Visual(_) => (CursorShape::Block, false),
        Mode::Replace => (CursorShape::Underline, false),
        _ => (CursorShape::Block, false),
    };

    grid.cursor = CursorState {
        row: cursor_row,
        col: cursor_col,
        shape,
        blink,
        visible: true,
    };
}
