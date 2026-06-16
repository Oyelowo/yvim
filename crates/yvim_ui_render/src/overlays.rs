//! Modal overlays: popups, pickers, menus, which-key, dashboard.

use yvim_renderer::Grid;

use crate::context::RenderContext;
use crate::theme::group_colors;

/// Content area of the screen after reserving chrome rows.
#[derive(Clone, Copy, Debug)]
pub struct ContentArea {
    pub row: usize,
    pub col: usize,
    pub width: usize,
    pub height: usize,
}

/// Compute the content area between the bufferline and command line.
pub fn content_area(ctx: &RenderContext<'_>, grid: &Grid) -> ContentArea {
    let top = if ctx.show_bufferline { 1 } else { 0 };
    let bottom = if ctx.global_statusline { 2 } else { 1 };
    let height = grid.height().saturating_sub(top + bottom);
    ContentArea {
        row: top,
        col: 0,
        width: grid.width(),
        height,
    }
}

/// Draw all active overlays in the correct stacking order.
pub fn draw_overlays(ctx: &RenderContext<'_>, grid: &mut Grid, area: ContentArea) {
    // Dashboard is the bottom-most overlay and fills the content area.
    if let Some(dashboard) = ctx.dashboard {
        let (fg, bg) = group_colors(ctx.theme, yvim_colors::HighlightGroup::Normal);
        dashboard.render_to_grid(grid, area.row, area.col, area.width, area.height, fg, bg);
    }

    draw_picker(ctx, grid, area);
    draw_menu(ctx, grid, area);
    draw_popup(ctx, grid);
    draw_which_key(ctx, grid, area);
}

fn draw_picker(ctx: &RenderContext<'_>, grid: &mut Grid, area: ContentArea) {
    let Some(picker) = ctx.picker else { return };

    let height = (area.height * 2 / 3).max(3).min(area.height);
    let width = (area.width * 3 / 4).max(20).min(area.width);
    let row = area.row + (area.height.saturating_sub(height) / 2);
    let col = area.col + (area.width.saturating_sub(width) / 2);

    picker.render_to_grid(grid, row, col, width, height);
}

fn draw_menu(ctx: &RenderContext<'_>, grid: &mut Grid, area: ContentArea) {
    let Some(menu) = ctx.menu else { return };

    let height = (area.height / 2).max(5).min(area.height);
    let width = (area.width / 2).max(20).min(area.width);
    let row = area.row + (area.height.saturating_sub(height) / 2);
    let col = area.col + (area.width.saturating_sub(width) / 2);

    let (fg, bg) = group_colors(ctx.theme, yvim_colors::HighlightGroup::Pmenu);
    let (_, selected_bg) = group_colors(ctx.theme, yvim_colors::HighlightGroup::PmenuSel);

    menu.render_to_grid(grid, row, col, width, height, fg, bg, selected_bg);
}

fn draw_popup(ctx: &RenderContext<'_>, grid: &mut Grid) {
    let Some(popup) = ctx.popup else { return };

    let shadow_fg = group_colors(ctx.theme, yvim_colors::HighlightGroup::FloatBorder).0;
    let bg = group_colors(ctx.theme, yvim_colors::HighlightGroup::NormalFloat).1;
    popup.render_to_grid(
        grid,
        group_colors(ctx.theme, yvim_colors::HighlightGroup::NormalFloat).0,
        bg,
        shadow_fg,
    );
}

fn draw_which_key(ctx: &RenderContext<'_>, grid: &mut Grid, area: ContentArea) {
    let Some(popup) = ctx.which_key else { return };
    if !popup.is_visible() {
        return;
    }
    let Some(entries) = popup.current_entries() else {
        return;
    };

    let layout = yvim_ui_which_key::WhichKeyLayout::default();
    let lines = layout.render(
        &entries,
        &popup
            .pending_keys
            .iter()
            .map(|k| k.code.clone())
            .collect::<Vec<_>>(),
        None,
    );

    let width = lines
        .iter()
        .map(|line| {
            line.iter()
                .map(|(s, _)| unicode_width::UnicodeWidthStr::width(s.as_str()))
                .sum::<usize>()
        })
        .max()
        .unwrap_or(0)
        .max(10);
    let height = lines.len().min(area.height);
    let row = (area.row + area.height).saturating_sub(height + 1);
    let col = area.col + (area.width.saturating_sub(width) / 2);

    yvim_ui_which_key::WhichKeyLayout::draw_to_grid(grid, &lines, row, col);
}
