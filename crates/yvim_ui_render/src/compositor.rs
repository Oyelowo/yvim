//! Top-level UI compositor.

use yvim_renderer::Grid;

use crate::chrome::{
    BUFFERLINE_HEIGHT, draw_bufferline, draw_command_line, draw_global_statusline,
    draw_notifications,
};
use crate::context::RenderContext;
use crate::cursor::draw_cursor;
use crate::overlays::{content_area, draw_overlays};
use crate::theme::group_bg;
use crate::window::draw_window;

/// Compositor that renders the entire UI into a grid.
#[derive(Clone, Debug, Default)]
pub struct Compositor;

impl Compositor {
    /// Create a new compositor.
    #[must_use]
    pub fn new() -> Self {
        Self
    }

    /// Render the full UI for the given context into `grid`.
    ///
    /// The grid is cleared first, then layers are drawn in order from back to
    /// front: chrome, tiled windows, floating windows, global statusline,
    /// command line, notifications, overlays, and finally the cursor.
    pub fn render(&self, ctx: &RenderContext<'_>, grid: &mut Grid) {
        // Clear to the normal background.
        let normal_bg = group_bg(ctx.theme, yvim_colors::HighlightGroup::Normal);
        for row in 0..grid.height() {
            for col in 0..grid.width() {
                grid.set(
                    row,
                    col,
                    yvim_core::Cell {
                        ch: ' ',
                        fg: yvim_core::Color::Default,
                        bg: normal_bg,
                        attrs: yvim_core::CellAttributes::empty(),
                    },
                );
            }
        }

        let (active_win_id, _) = ctx.active_window();
        let tab = ctx.ui.current_tab();

        // Draw tiled windows first, then floating windows on top.
        for win in tab.windows.values() {
            if win.float_config.is_none() {
                draw_window(ctx, grid, win, active_win_id, false);
            }
        }
        let mut floats: Vec<_> = tab
            .windows
            .values()
            .filter(|w| w.float_config.is_some())
            .collect();
        floats.sort_by_key(|w| w.float_config.as_ref().map(|c| c.zindex).unwrap_or(0));
        for win in floats {
            draw_window(ctx, grid, win, active_win_id, true);
        }

        // Global chrome is drawn on top of windows.
        if ctx.show_bufferline {
            draw_bufferline(ctx, grid);
        }

        let area = content_area(ctx, grid);
        let global_statusline_row =
            grid.height()
                .saturating_sub(if ctx.global_statusline { 2 } else { 1 });

        if ctx.global_statusline {
            draw_global_statusline(ctx, grid, global_statusline_row);
        }

        draw_command_line(ctx, grid);

        if ctx.notifications.is_some() {
            let notif_start_row = if ctx.show_bufferline {
                BUFFERLINE_HEIGHT
            } else {
                0
            };
            draw_notifications(ctx, grid, notif_start_row);
        }

        // Modal overlays are drawn above normal UI.
        draw_overlays(ctx, grid, area);

        draw_cursor(grid, ctx.ui, ctx.terminals, &ctx.vim.mode);
    }
}
