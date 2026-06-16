//! Buffer text rendering: line numbers, sign column, and content.

use yvim_buffer::Buffer;
use yvim_core::{Cell, CellAttributes, Color, DiagnosticSeverity};
use yvim_renderer::Grid;
use yvim_ui::Window;
use yvim_vim_engine::{Mode, VimState, VisualMode, VisualSelection};
use yvim_vim_search::SearchState;

use crate::context::RenderContext;
use crate::theme::group_bg;

/// Width reserved for the sign column, in cells.
pub const SIGN_COLUMN_WIDTH: usize = 2;

/// Default width for absolute line numbers, in cells.
pub const LINE_NUMBER_WIDTH: usize = 4;

/// Compute the byte offset at the start of a buffer line.
pub fn byte_offset_for_line_start(buf: &Buffer, line: usize) -> usize {
    (0..line).map(|i| buf.line(i).len() + 1).sum()
}

/// Find search match ranges that intersect a single buffer line.
pub fn line_search_ranges(
    search_state: &SearchState,
    buf: &Buffer,
    line: usize,
) -> Vec<(usize, usize)> {
    let text = buf.to_string();
    let matches = search_state.find_all(&text);
    let mut ranges = Vec::new();
    for m in matches {
        let (start_line, start_col) = buf.char_to_line_col(m.start);
        let (end_line, end_col) = buf.char_to_line_col(m.end);
        if start_line == end_line && start_line == line {
            ranges.push((start_col, end_col));
        } else if start_line != end_line {
            if line == start_line {
                ranges.push((start_col, buf.line(line).chars().count()));
            } else if line == end_line {
                ranges.push((0, end_col));
            } else if line > start_line && line < end_line {
                ranges.push((0, buf.line(line).chars().count()));
            }
        }
    }
    ranges
}

/// Draw the sign column for a window.
pub fn draw_sign_column(
    grid: &mut Grid,
    win: &Window,
    content_y: usize,
    content_h: usize,
    diagnostics: Option<&[(usize, usize, DiagnosticSeverity, String)]>,
    fg: Color,
) {
    for i in 0..content_h {
        let line = win.view.top_line + i;
        let row = content_y + i;
        let sign = diagnostic_sign_for_line(diagnostics, line);
        grid.put_str(
            row,
            win.x,
            sign,
            if sign.trim().is_empty() {
                Color::Default
            } else {
                fg
            },
            Color::Default,
            CellAttributes::empty(),
        );
    }
}

/// Draw line numbers for a window.
#[allow(clippy::too_many_arguments)]
pub fn draw_line_numbers(
    grid: &mut Grid,
    win: &Window,
    content_y: usize,
    content_h: usize,
    signcol_width: usize,
    line_num_width: usize,
    normal_fg: Color,
    cursor_fg: Color,
) {
    for i in 0..content_h {
        let line = win.view.top_line + i;
        let num = if win.options.relativenumber {
            if line == win.view.cursor.line {
                line + 1
            } else {
                line.abs_diff(win.view.cursor.line)
            }
        } else {
            line + 1
        }
        .to_string();
        let fg = if line == win.view.cursor.line {
            cursor_fg
        } else {
            normal_fg
        };
        let display = if num.len() > line_num_width {
            num.chars()
                .skip(num.len().saturating_sub(line_num_width))
                .collect()
        } else {
            format!("{:>width$}", num, width = line_num_width)
        };
        grid.put_str(
            content_y + i,
            win.x + signcol_width,
            &display,
            fg,
            Color::Default,
            CellAttributes::empty(),
        );
    }
}

/// Draw the actual buffer text for a window.
#[allow(clippy::too_many_arguments)]
pub fn draw_buffer_text(
    ctx: &RenderContext<'_>,
    grid: &mut Grid,
    win: &Window,
    buf: Option<&Buffer>,
    line_count: usize,
    visual_range: Option<&(usize, usize, usize, usize)>,
    text_x: usize,
    content_y: usize,
    content_h: usize,
) {
    let search_bg = group_bg(ctx.theme, yvim_colors::HighlightGroup::Search);

    for i in 0..content_h {
        let line = win.view.top_line + i;
        let row = content_y + i;
        if line >= line_count {
            grid.put_str(
                row,
                text_x,
                "~",
                ctx.end_of_buffer_fg(),
                Color::Default,
                CellAttributes::empty(),
            );
            continue;
        }

        let Some(b) = buf else { continue };
        let text = b.line(line);
        let skip = win.view.left_col;
        let chars: Vec<char> = text.chars().collect();
        let search_ranges = ctx.line_search_ranges(b, line);

        let mut byte_offset_for_line = byte_offset_for_line_start(b, line);
        let mut prev_col_idx = 0usize;
        for (col_idx, ch) in chars.iter().enumerate().skip(skip) {
            let screen_col = text_x + (col_idx - skip);
            if screen_col >= win.x + win.width {
                break;
            }

            if col_idx > prev_col_idx {
                byte_offset_for_line += chars[prev_col_idx..col_idx]
                    .iter()
                    .map(|c| c.len_utf8())
                    .sum::<usize>();
                prev_col_idx = col_idx;
            }

            let mut attrs = CellAttributes::empty();
            let mut bg = Color::Default;
            let mut fg = Color::Default;

            if let Some(color) = ctx.syntax_color(b.id, byte_offset_for_line) {
                fg = color;
            }

            if let Some(&(sl, el, sc, ec)) = visual_range {
                let in_selection = match ctx.vim.visual_selection.as_ref().map(|s| s.mode) {
                    Some(VisualMode::Line) => line >= sl && line <= el,
                    Some(VisualMode::Block) => {
                        line >= sl && line <= el && col_idx >= sc && col_idx <= ec
                    }
                    _ => {
                        if sl == el {
                            line == sl && col_idx >= sc && col_idx <= ec
                        } else if line == sl {
                            col_idx >= sc
                        } else if line == el {
                            col_idx <= ec
                        } else {
                            line > sl && line < el
                        }
                    }
                };
                if in_selection {
                    attrs |= CellAttributes::REVERSE;
                }
            }

            if !attrs.contains(CellAttributes::REVERSE) {
                for &(match_start, match_end) in &search_ranges {
                    if col_idx >= match_start && col_idx < match_end {
                        bg = search_bg;
                        break;
                    }
                }
            }

            grid.set(
                row,
                screen_col,
                Cell {
                    ch: *ch,
                    fg,
                    bg,
                    attrs,
                },
            );
        }
    }
}

/// Compute the visual selection range for a window.
pub fn visual_range_for_window(
    vim: &VimState,
    win: &Window,
    active_win_id: yvim_ui::WindowId,
) -> Option<(usize, usize, usize, usize)> {
    if win.id != active_win_id {
        return None;
    }
    vim.visual_selection
        .as_ref()
        .map(VisualSelection::normalized)
}

fn severity_rank(severity: DiagnosticSeverity) -> u8 {
    match severity {
        DiagnosticSeverity::Error => 0,
        DiagnosticSeverity::Warning => 1,
        DiagnosticSeverity::Information => 2,
        DiagnosticSeverity::Hint => 3,
    }
}

fn diagnostic_sign_for_line(
    diagnostics: Option<&[(usize, usize, DiagnosticSeverity, String)]>,
    line: usize,
) -> &'static str {
    let Some(diagnostics) = diagnostics else {
        return "  ";
    };
    let mut best: Option<DiagnosticSeverity> = None;
    for (dline, _, severity, _) in diagnostics {
        if *dline == line {
            best = match best {
                None => Some(*severity),
                Some(current) if severity_rank(*severity) < severity_rank(current) => {
                    Some(*severity)
                }
                _ => best,
            };
        }
    }
    match best {
        Some(DiagnosticSeverity::Error) => "E ",
        Some(DiagnosticSeverity::Warning) => "W ",
        Some(DiagnosticSeverity::Information) => "I ",
        Some(DiagnosticSeverity::Hint) => "H ",
        None => "  ",
    }
}

/// Return the statusline mode corresponding to the current Vim mode.
pub fn statusline_mode(vim: &VimState) -> yvim_ui_statusline::StatuslineMode {
    use yvim_ui_statusline::StatuslineMode;
    match vim.mode {
        Mode::Normal => StatuslineMode::Normal,
        Mode::Insert | Mode::InsertNormal => StatuslineMode::Insert,
        Mode::Replace => StatuslineMode::Replace,
        Mode::Visual(_) | Mode::Select(_) => StatuslineMode::Visual,
        Mode::CommandLine | Mode::Ex => StatuslineMode::Command,
        Mode::Terminal => StatuslineMode::Terminal,
        Mode::OperatorPending => StatuslineMode::OperatorPending,
    }
}
