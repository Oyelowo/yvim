//! Window rendering (tiled and floating).

use yvim_core::{Cell, CellAttributes, Color};
use yvim_renderer::Grid;
use yvim_ui::{Window, WindowId};

use crate::buffer_text::{
    LINE_NUMBER_WIDTH, SIGN_COLUMN_WIDTH, draw_buffer_text, draw_line_numbers, draw_sign_column,
    statusline_mode, visual_range_for_window,
};
use crate::context::RenderContext;
use crate::theme::{group_colors, theme_color_to_core};

/// Draw a single window into the grid.
///
/// `active_win_id` is used to choose statusline colors and visual selection.
/// `is_float` disables line numbers and sign column.
pub fn draw_window(
    ctx: &RenderContext<'_>,
    grid: &mut Grid,
    win: &Window,
    active_win_id: WindowId,
    is_float: bool,
) {
    let content_h = win.content_height();
    let content_y = win.content_y();

    // Background
    let (normal_fg, normal_bg) = if is_float {
        group_colors(ctx.theme, yvim_colors::HighlightGroup::NormalFloat)
    } else {
        group_colors(ctx.theme, yvim_colors::HighlightGroup::Normal)
    };
    fill_rect(grid, win.x, content_y, win.width, content_h, normal_bg);

    // Terminal windows render the emulator screen directly.
    if win.terminal_id.is_some() {
        let text_x = win.x; // terminal windows have no sign column or line numbers
        draw_terminal(ctx, grid, win, text_x, content_y, content_h);
        draw_window_statusline(ctx, grid, win, active_win_id, None);
        return;
    }

    let buf = ctx.resolve_buffer(win.buffer_id);
    let line_count = buf.map(|b| b.line_count()).unwrap_or(0);

    let signcol_width = if ctx.show_sign_column && !is_float {
        SIGN_COLUMN_WIDTH
    } else {
        0
    };
    let line_num_width = if win.options.number && !is_float {
        LINE_NUMBER_WIDTH
    } else {
        0
    };

    if ctx.show_sign_column && !is_float {
        let sign_fg = ctx.sign_column_fg();
        let diagnostics = ctx.diagnostics_for_buffer(win.buffer_id);
        draw_sign_column(grid, win, content_y, content_h, diagnostics, sign_fg);
    }

    if win.options.number && !is_float {
        draw_line_numbers(
            grid,
            win,
            content_y,
            content_h,
            signcol_width,
            line_num_width,
            ctx.line_nr_fg(),
            ctx.cursor_line_nr_fg(),
        );
    }

    let text_x = win.x + signcol_width + line_num_width;
    let visual_range = visual_range_for_window(ctx.vim, win, active_win_id);

    if let Some(tree) = ctx.oil_trees.get(&win.buffer_id) {
        let (dir_fg, file_fg, symlink_fg) = oil_tree_colors(ctx);
        tree.render_to_grid(
            grid,
            content_y,
            text_x,
            win.x + win.width - text_x,
            content_h,
            normal_fg,
            normal_bg,
            group_colors(ctx.theme, yvim_colors::HighlightGroup::Visual).1,
            dir_fg,
            file_fg,
            symlink_fg,
        );
    } else {
        draw_buffer_text(
            ctx,
            grid,
            win,
            buf,
            line_count,
            visual_range.as_ref(),
            text_x,
            content_y,
            content_h,
        );
    }

    draw_window_statusline(ctx, grid, win, active_win_id, buf);
}

/// Draw a terminal emulator screen into a window.
fn draw_terminal(
    ctx: &RenderContext<'_>,
    grid: &mut Grid,
    win: &Window,
    text_x: usize,
    content_y: usize,
    content_h: usize,
) {
    let Some(term_id) = win.terminal_id else {
        return;
    };
    let Some(emulator) = ctx.resolve_terminal(term_id) else {
        return;
    };

    let screen = emulator.screen();
    let default_attrs = CellAttributes::empty();

    for row in 0..content_h {
        for col in 0..win.width {
            let Some(cell) = screen.cell(row, col) else {
                continue;
            };

            let mut fg = Color::Rgb(cell.style.fg.r, cell.style.fg.g, cell.style.fg.b);
            let mut bg = Color::Rgb(cell.style.bg.r, cell.style.bg.g, cell.style.bg.b);
            if cell.style.reverse {
                std::mem::swap(&mut fg, &mut bg);
            }

            let mut attrs = default_attrs;
            if cell.style.bold {
                attrs |= CellAttributes::BOLD;
            }
            if cell.style.italic {
                attrs |= CellAttributes::ITALIC;
            }
            if cell.style.underline {
                attrs |= CellAttributes::UNDERLINE;
            }
            if cell.style.reverse {
                attrs |= CellAttributes::REVERSE;
            }
            if cell.style.strikethrough {
                attrs |= CellAttributes::STRIKETHROUGH;
            }

            grid.set(
                content_y + row,
                text_x + col,
                Cell {
                    ch: cell.ch,
                    fg,
                    bg,
                    attrs,
                },
            );
        }
    }
}

/// Draw the statusline at the bottom of a window.
fn draw_window_statusline(
    ctx: &RenderContext<'_>,
    grid: &mut Grid,
    win: &Window,
    active_win_id: WindowId,
    buf: Option<&yvim_buffer::Buffer>,
) {
    let statusline_row = win.content_y() + win.content_height();
    if statusline_row >= win.y + win.height {
        return;
    }

    let is_active = win.id == active_win_id;
    let mut sl = yvim_ui_statusline::Statusline::new();
    sl.mode = statusline_mode(ctx.vim);

    if let Some(term_id) = win.terminal_id {
        if let Some(emulator) = ctx.resolve_terminal(term_id) {
            sl.file_path = emulator.title.clone();
            sl.total_lines = emulator.screen().height();
            sl.line = emulator.screen().cursor_row() + 1;
            sl.col = emulator.screen().cursor_col() + 1;
            sl.modified = false;
        } else {
            sl.file_path = "[terminal]".to_string();
            sl.total_lines = 0;
            sl.line = 1;
            sl.col = 1;
            sl.modified = false;
        }
    } else {
        sl.file_path = buf.map(|b| b.name.clone()).unwrap_or_default();
        sl.modified = buf.map(|b| b.is_dirty()).unwrap_or(false);
        sl.readonly = buf.map(|b| b.options.readonly).unwrap_or(false);
        sl.line = win.view.cursor.line + 1;
        sl.col = win.view.cursor.col + 1;
        sl.total_lines = buf.map(|b| b.line_count()).unwrap_or(0);
    }

    sl.percent = (win.view.top_line + 1)
        .min(sl.total_lines)
        .saturating_mul(100)
        .checked_div(sl.total_lines)
        .unwrap_or(0);

    let (errors, warnings, info, hints) = ctx.diagnostic_counts(win.buffer_id);
    sl.diagnostics_errors = errors;
    sl.diagnostics_warnings = warnings;
    sl.diagnostics_info = info;
    sl.diagnostics_hints = hints;

    // Map the active/inactive statusline highlight group so the widget picks
    // up the theme for this window.
    sl.global_statusline = false;

    // Fill the statusline row background first so empty areas look consistent.
    let (_, bg) = if is_active {
        group_colors(ctx.theme, yvim_colors::HighlightGroup::StatusLine)
    } else {
        group_colors(ctx.theme, yvim_colors::HighlightGroup::StatusLineNC)
    };
    fill_rect(grid, win.x, statusline_row, win.width, 1, bg);

    sl.render_to_grid(grid, statusline_row, win.x, win.width, ctx.theme);
}

/// Fill a rectangular region with a background color.
fn fill_rect(grid: &mut Grid, x: usize, y: usize, width: usize, height: usize, bg: Color) {
    let attrs = CellAttributes::empty();
    for row in y..(y + height).min(grid.height()) {
        for col in x..(x + width).min(grid.width()) {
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
}

/// Theme colors for file-tree entry types.
fn oil_tree_colors(ctx: &RenderContext<'_>) -> (Color, Color, Color) {
    (
        theme_color_to_core(&ctx.theme.foreground),
        theme_color_to_core(&ctx.theme.foreground),
        theme_color_to_core(&ctx.theme.foreground),
    )
}
