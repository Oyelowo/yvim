//! Global chrome: bufferline, command line, notifications, global statusline.

use yvim_core::{Cell, CellAttributes, Color};
use yvim_renderer::Grid;

use crate::buffer_text::statusline_mode;
use crate::context::RenderContext;
use crate::theme::group_colors;

/// Height of the bufferline, in rows.
pub const BUFFERLINE_HEIGHT: usize = 1;

/// Render the top bufferline using the dedicated widget crate.
pub fn draw_bufferline(ctx: &RenderContext<'_>, grid: &mut Grid) {
    let row = 0usize;
    if grid.height() <= row {
        return;
    }

    // Fill the full row with the tabline-fill background first.
    let (_, fill_bg) = group_colors(ctx.theme, yvim_colors::HighlightGroup::TabLineFill);
    fill_row(grid, row, fill_bg);

    let mut bl = yvim_ui_bufferline::Bufferline::new();
    let buffers: Vec<_> = ctx
        .buffers
        .iter()
        .map(|b| (b.id, b.name.clone(), b.is_dirty(), b.options.readonly))
        .collect();
    bl.update_buffers(&buffers);

    let (_, active_buf_id) = ctx.active_window();
    if let Some(id) = active_buf_id {
        bl.set_active(id);
    }

    let (active_fg, active_bg) = group_colors(ctx.theme, yvim_colors::HighlightGroup::TabLineSel);
    let (inactive_fg, inactive_bg) = group_colors(ctx.theme, yvim_colors::HighlightGroup::TabLine);

    bl.render_to_grid(
        grid,
        row,
        0,
        grid.width(),
        active_fg,
        active_bg,
        inactive_fg,
        inactive_bg,
    );
}

/// Render the command-line row.
pub fn draw_command_line(ctx: &RenderContext<'_>, grid: &mut Grid) {
    let cmd_row = grid.height().saturating_sub(1);
    let (msg_fg, msg_bg) = group_colors(ctx.theme, yvim_colors::HighlightGroup::ModeMsg);

    let cmd_text: Option<String> = if ctx.vim.mode.is_command_line() {
        Some(ctx.vim.command_line_buffer.clone())
    } else if !ctx.vim.key_buffer.is_empty() {
        let pending: String = ctx.vim.key_buffer.iter().cloned().collect();
        Some(format!("-- {} --", pending))
    } else {
        ctx.message.map(|s| s.to_string())
    };

    let display = cmd_text
        .as_deref()
        .and_then(|text| text.lines().next())
        .unwrap_or("");
    let display: String = display.chars().take(grid.width()).collect();

    fill_row(grid, cmd_row, msg_bg);
    grid.put_str(
        cmd_row,
        0,
        &display,
        msg_fg,
        msg_bg,
        CellAttributes::empty(),
    );
}

/// Render transient notifications at the top-right of the screen.
pub fn draw_notifications(ctx: &RenderContext<'_>, grid: &mut Grid, start_row: usize) {
    let Some(mgr) = ctx.notifications else { return };
    // Render in the rightmost 40 columns, clipped to the grid width.
    let width = 40.min(grid.width());
    let col = grid.width().saturating_sub(width);
    let max_visible = grid.height().saturating_sub(start_row);
    mgr.render_to_grid_at(grid, start_row, col, width, max_visible);
}

/// Render a single global statusline above the command line.
pub fn draw_global_statusline(ctx: &RenderContext<'_>, grid: &mut Grid, row: usize) {
    if row >= grid.height() {
        return;
    }
    let (_, active_buf_id) = ctx.active_window();
    let buf = active_buf_id.and_then(|id| ctx.resolve_buffer(id));

    let mut sl = yvim_ui_statusline::Statusline::new();
    sl.mode = statusline_mode(ctx.vim);
    sl.file_path = buf.map(|b| b.name.clone()).unwrap_or_default();
    sl.modified = buf.map(|b| b.is_dirty()).unwrap_or(false);
    sl.readonly = buf.map(|b| b.options.readonly).unwrap_or(false);
    if let Some(win) = ctx.ui.current_tab().try_current_window() {
        sl.line = win.view.cursor.line + 1;
        sl.col = win.view.cursor.col + 1;
    }
    sl.total_lines = buf.map(|b| b.line_count()).unwrap_or(0);
    if let Some(id) = active_buf_id {
        let (errors, warnings, info, hints) = ctx.diagnostic_counts(id);
        sl.diagnostics_errors = errors;
        sl.diagnostics_warnings = warnings;
        sl.diagnostics_info = info;
        sl.diagnostics_hints = hints;
    }
    sl.global_statusline = true;

    let (_, bg) = group_colors(ctx.theme, yvim_colors::HighlightGroup::StatusLine);
    fill_row(grid, row, bg);
    sl.render_to_grid(grid, row, 0, grid.width(), ctx.theme);
}

fn fill_row(grid: &mut Grid, row: usize, bg: Color) {
    let attrs = CellAttributes::empty();
    for col in 0..grid.width() {
        grid.set(
            row,
            col,
            Cell {
                ch: ' ',
                fg: Color::Default,
                bg,
                attrs,
            },
        );
    }
}
