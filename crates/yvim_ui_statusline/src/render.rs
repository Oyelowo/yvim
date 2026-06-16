//! Statusline rendering.

use crate::{Statusline, StatuslineColor, StatuslineMode, StatuslineSegment};

/// Render the statusline into segments that fit within `width` columns.
pub fn render(statusline: &Statusline, width: usize) -> Vec<StatuslineSegment> {
    // Guard against pathological widths that would require allocating impossible
    // amounts of padding. Terminal widths fit comfortably within u16.
    let width = width.min(u16::MAX as usize);
    let mut left = build_left(statusline);
    let mut right = build_right(statusline);

    fit_segments(&mut left, &mut right, width);

    // Combine with spacing using display width rather than byte length so
    // multi-byte characters (emojis, CJK, etc.) do not throw off alignment.
    let left_width = total_width(&left);
    let right_width = total_width(&right);
    let combined = left_width.saturating_add(right_width);
    let padding = width.saturating_sub(combined);

    let mut result = left;
    if padding > 0 {
        result.push(StatuslineSegment {
            text: " ".repeat(padding),
            fg: StatuslineColor::NormalNC,
            bg: StatuslineColor::NormalNC,
            bold: false,
            italic: false,
        });
    }
    result.extend(right.into_iter().rev());
    result
}

fn build_left(statusline: &Statusline) -> Vec<StatuslineSegment> {
    let mut left = Vec::new();

    // Mode indicator
    if statusline.show_mode {
        let (mode_text, mode_color) = mode_indicator(statusline.mode);
        left.push(StatuslineSegment {
            text: mode_text.to_string(),
            fg: StatuslineColor::Normal,
            bg: mode_color,
            bold: true,
            italic: false,
        });
    }

    // Macro recording
    if let Some(reg) = statusline.macro_recording {
        left.push(StatuslineSegment {
            text: format!(" recording @{} ", reg),
            fg: StatuslineColor::Custom(255, 255, 0),
            bg: StatuslineColor::NormalNC,
            bold: false,
            italic: false,
        });
    }

    // Git branch
    if statusline.show_git {
        if let Some(branch) = &statusline.git_branch {
            left.push(StatuslineSegment {
                text: format!("  {} ", branch),
                fg: StatuslineColor::Custom(255, 255, 255),
                bg: StatuslineColor::NormalNC,
                bold: false,
                italic: false,
            });
        }
        let diff_parts: Vec<String> = [
            nonzero_fmt(statusline.git_diff_added, "+"),
            nonzero_fmt(statusline.git_diff_modified, "~"),
            nonzero_fmt(statusline.git_diff_removed, "-"),
        ]
        .into_iter()
        .flatten()
        .collect();
        if !diff_parts.is_empty() {
            left.push(StatuslineSegment {
                text: format!(" {} ", diff_parts.join(" ")),
                fg: StatuslineColor::Custom(200, 200, 200),
                bg: StatuslineColor::NormalNC,
                bold: false,
                italic: false,
            });
        }
    }

    // File path
    let modified_icon = if statusline.modified { "● " } else { "" };
    let readonly_icon = if statusline.readonly { "🔒 " } else { "" };
    left.push(StatuslineSegment {
        text: format!(
            " {}{}{} ",
            readonly_icon, modified_icon, statusline.file_path
        ),
        fg: StatuslineColor::Custom(255, 255, 255),
        bg: StatuslineColor::NormalNC,
        bold: false,
        italic: false,
    });

    left
}

fn build_right(statusline: &Statusline) -> Vec<StatuslineSegment> {
    let mut right = Vec::new();

    // Right side — diagnostics (lowest priority, dropped first on overflow)
    if statusline.show_diagnostics {
        let diag_parts: Vec<String> = [
            nonzero_fmt(statusline.diagnostics_errors, "✘ "),
            nonzero_fmt(statusline.diagnostics_warnings, "▲ "),
            nonzero_fmt(statusline.diagnostics_info, "ℹ "),
            nonzero_fmt(statusline.diagnostics_hints, "💡 "),
        ]
        .into_iter()
        .flatten()
        .collect();
        if !diag_parts.is_empty() {
            right.push(StatuslineSegment {
                text: format!(" {} ", diag_parts.join(" ")),
                fg: StatuslineColor::Custom(200, 200, 200),
                bg: StatuslineColor::NormalNC,
                bold: false,
                italic: false,
            });
        }
    }

    // LSP status
    if let Some(status) = &statusline.lsp_status {
        right.push(StatuslineSegment {
            text: format!(" {} ", status),
            fg: StatuslineColor::Custom(150, 150, 150),
            bg: StatuslineColor::NormalNC,
            bold: false,
            italic: false,
        });
    }

    // Filetype
    if let Some(ft) = &statusline.file_type {
        right.push(StatuslineSegment {
            text: format!(" {} ", ft),
            fg: StatuslineColor::Custom(150, 150, 150),
            bg: StatuslineColor::NormalNC,
            bold: false,
            italic: false,
        });
    }

    // Encoding / format
    right.push(StatuslineSegment {
        text: format!(
            " {}[{}] ",
            statusline.encoding.to_uppercase(),
            statusline.file_format
        ),
        fg: StatuslineColor::Custom(150, 150, 150),
        bg: StatuslineColor::NormalNC,
        bold: false,
        italic: false,
    });

    // Position (highest priority on the right)
    if statusline.show_position {
        if let Some((cur, total)) = statusline.search_count {
            right.push(StatuslineSegment {
                text: format!(" [{}/{}] ", cur, total),
                fg: StatuslineColor::Custom(200, 200, 200),
                bg: StatuslineColor::NormalNC,
                bold: false,
                italic: false,
            });
        }
        right.push(StatuslineSegment {
            text: format!(" {}:{} ", statusline.line, statusline.col),
            fg: StatuslineColor::Custom(255, 255, 255),
            bg: StatuslineColor::NormalNC,
            bold: false,
            italic: false,
        });
        right.push(StatuslineSegment {
            text: format!(" {}% ", statusline.percent),
            fg: StatuslineColor::Custom(150, 150, 150),
            bg: StatuslineColor::NormalNC,
            bold: false,
            italic: false,
        });
    }

    right
}

/// Ensure left+right segments fit within `width` by dropping lowest-priority
/// segments and, as a last resort, truncating the file path with an ellipsis.
fn fit_segments(
    left: &mut Vec<StatuslineSegment>,
    right: &mut Vec<StatuslineSegment>,
    width: usize,
) {
    // Drop right-side segments from lowest to highest priority until we fit.
    while total_width(left) + total_width(right) > width && !right.is_empty() {
        right.remove(0);
    }

    // If still overflowing, truncate the file path segment (last left segment).
    if total_width(left) + total_width(right) > width
        && let Some(path_idx) = left.iter().rposition(|s| s.text.trim() != "")
    {
        let needed = total_width(left) + total_width(right) - width;
        let path = &left[path_idx];
        let path_width = display_width(&path.text);
        let target = path_width.saturating_sub(needed).max(3);
        left[path_idx].text = truncate_to_width(&path.text, target);
    }

    // Absolute last resort: drop non-mode left segments.
    while total_width(left) + total_width(right) > width && left.len() > 1 {
        left.pop();
    }

    // Final safety net: if a single remaining segment is still too wide
    // (e.g. the requested width is smaller than the mode indicator), truncate
    // it so the statusline never exceeds the available columns.
    if total_width(left) + total_width(right) > width
        && let Some(last) = left.last_mut()
    {
        let available = width.saturating_sub(total_width(right));
        last.text = truncate_to_width(&last.text, available);
    }
}

fn total_width(segments: &[StatuslineSegment]) -> usize {
    segments
        .iter()
        .map(|s| display_width(&s.text))
        .fold(0usize, |a, b| a.saturating_add(b))
}

fn truncate_to_width(s: &str, target: usize) -> String {
    if display_width(s) <= target {
        return s.to_string();
    }
    // Reserve space for an ellipsis.
    let ellipsis = "…";
    let ellipsis_width = display_width(ellipsis);
    if target < ellipsis_width {
        return String::new();
    }
    let target = target.saturating_sub(ellipsis_width);
    let mut out = String::new();
    let mut w = 0usize;
    for ch in s.chars() {
        let cw = unicode_width::UnicodeWidthChar::width(ch).unwrap_or(1);
        if w + cw > target {
            break;
        }
        out.push(ch);
        w += cw;
    }
    out.push('…');
    out
}

fn mode_indicator(mode: StatuslineMode) -> (&'static str, StatuslineColor) {
    match mode {
        StatuslineMode::Normal => (" NORMAL ", StatuslineColor::Normal),
        StatuslineMode::Insert => (" INSERT ", StatuslineColor::Insert),
        StatuslineMode::Visual => (" VISUAL ", StatuslineColor::Visual),
        StatuslineMode::Replace => (" REPLACE ", StatuslineColor::Replace),
        StatuslineMode::Command => (" COMMAND ", StatuslineColor::Command),
        StatuslineMode::Terminal => (" TERMINAL ", StatuslineColor::Insert),
        StatuslineMode::OperatorPending => (" OP-PENDING ", StatuslineColor::Visual),
    }
}

fn nonzero_fmt(value: usize, prefix: &str) -> Option<String> {
    if value > 0 {
        Some(format!("{}{}", prefix, value))
    } else {
        None
    }
}

fn display_width(s: &str) -> usize {
    unicode_width::UnicodeWidthStr::width(s)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sl_with_path(path: &str) -> Statusline {
        let mut sl = Statusline::new();
        sl.file_path = path.into();
        sl
    }

    fn segment_text(segments: &[StatuslineSegment]) -> String {
        segments.iter().map(|s| s.text.as_str()).collect()
    }

    #[test]
    fn render_empty_statusline_fits_width() {
        let sl = Statusline::new();
        for width in [0, 1, 5, 20, 80, 200] {
            let segments = sl.render(width);
            assert!(
                total_width(&segments) <= width,
                "width {} should not be exceeded",
                width
            );
        }
    }

    #[test]
    fn render_hides_mode_when_show_mode_false() {
        let mut sl = Statusline::new();
        sl.show_mode = false;
        let text = segment_text(&sl.render(80));
        assert!(!text.contains("NORMAL"));
        assert!(text.contains("1:1"));
    }

    #[test]
    fn render_hides_git_when_show_git_false() {
        let mut sl = Statusline::new();
        sl.git_branch = Some("main".into());
        sl.show_git = false;
        let text = segment_text(&sl.render(80));
        assert!(!text.contains("main"));
        assert!(!text.contains(''));
    }

    #[test]
    fn render_hides_diagnostics_when_show_diagnostics_false() {
        let mut sl = Statusline::new();
        sl.diagnostics_errors = 3;
        sl.show_diagnostics = false;
        let text = segment_text(&sl.render(80));
        assert!(!text.contains("✘"));
    }

    #[test]
    fn render_hides_position_when_show_position_false() {
        let mut sl = Statusline::new();
        sl.line = 42;
        sl.col = 7;
        sl.show_position = false;
        let text = segment_text(&sl.render(80));
        assert!(!text.contains("42:7"));
        assert!(!text.contains('%'));
    }

    #[test]
    fn render_git_diff_indicators() {
        let mut sl = Statusline::new();
        sl.git_branch = Some("dev".into());
        sl.git_diff_added = 2;
        sl.git_diff_modified = 5;
        sl.git_diff_removed = 1;
        let text = segment_text(&sl.render(80));
        assert!(text.contains("+2"));
        assert!(text.contains("~5"));
        assert!(text.contains("-1"));
    }

    #[test]
    fn render_all_diagnostic_severities() {
        let mut sl = Statusline::new();
        sl.diagnostics_errors = 1;
        sl.diagnostics_warnings = 2;
        sl.diagnostics_info = 3;
        sl.diagnostics_hints = 4;
        let text = segment_text(&sl.render(80));
        assert!(text.contains("✘ 1"));
        assert!(text.contains("▲ 2"));
        assert!(text.contains("ℹ 3"));
        assert!(text.contains("💡 4"));
    }

    #[test]
    fn render_lsp_status_and_filetype() {
        let mut sl = Statusline::new();
        sl.lsp_status = Some("rust-analyzer".into());
        sl.file_type = Some("rust".into());
        let text = segment_text(&sl.render(80));
        assert!(text.contains("rust-analyzer"));
        assert!(text.contains("rust"));
    }

    #[test]
    fn render_encoding_and_format_uppercased() {
        let mut sl = Statusline::new();
        sl.encoding = "utf-16".into();
        sl.file_format = "dos".into();
        let text = segment_text(&sl.render(80));
        assert!(text.contains("UTF-16[dos]"));
    }

    #[test]
    fn render_search_count_appears_beside_position() {
        let mut sl = Statusline::new();
        sl.search_count = Some((3, 10));
        let text = segment_text(&sl.render(80));
        assert!(text.contains("[3/10]"));
    }

    #[test]
    fn render_zero_width_returns_empty() {
        let sl = Statusline::new();
        let segments = sl.render(0);
        assert_eq!(total_width(&segments), 0);
    }

    #[test]
    fn render_tiny_width_keeps_mode_and_drops_rest() {
        let sl = sl_with_path("src/main.rs");
        let segments = sl.render(8);
        let text = segment_text(&segments);
        assert!(text.contains("NORMAL"));
        assert_eq!(unicode_width::UnicodeWidthStr::width(text.as_str()), 8);
    }

    #[test]
    fn render_exact_fit_no_padding() {
        let mut sl = Statusline::new();
        sl.show_mode = false;
        sl.show_position = false;
        sl.show_diagnostics = false;
        sl.show_git = false;
        // With mode/position/diagnostics/git hidden, left is " <file_path> " and right is
        // only " UTF-8[unix] " (13 columns). Choose file_path length so total is 21.
        sl.file_path = "file.rs".into(); // " file.rs " is 8 columns
        let segments = sl.render(21);
        assert_eq!(total_width(&segments), 21);
        // There should be exactly two segments: path and encoding/format.
        assert_eq!(segments.len(), 2);
    }

    #[test]
    fn render_truncates_path_with_ellipsis() {
        let sl = sl_with_path("very/long/path/to/file.rs");
        let segments = sl.render(25);
        let text = segment_text(&segments);
        assert!(text.contains('…'));
        assert_eq!(unicode_width::UnicodeWidthStr::width(text.as_str()), 25);
    }

    #[test]
    fn render_drops_right_side_first() {
        let mut sl = Statusline::new();
        sl.file_path = "file.rs".into();
        sl.lsp_status = Some("long-lsp-name".into());
        sl.diagnostics_errors = 99;

        // Use a width narrow enough that right-side extras must be dropped.
        let segments = sl.render(35);
        let text = segment_text(&segments);
        assert!(text.contains("NORMAL"));
        assert!(text.contains("file.rs"));
        assert!(!text.contains("long-lsp-name"));
        assert_eq!(unicode_width::UnicodeWidthStr::width(text.as_str()), 35);
    }

    #[test]
    fn render_keeps_right_side_priority_order() {
        let mut sl = Statusline::new();
        sl.file_path = "f.rs".into();
        sl.diagnostics_errors = 1;
        sl.lsp_status = Some("lsp".into());
        sl.file_type = Some("rust".into());

        // Narrow enough that diagnostics/lsp/filetype/encoding (lowest priorities) are
        // dropped, while position/percent (highest priority on the right) remain.
        let segments = sl.render(28);
        let text = segment_text(&segments);
        assert!(!text.contains("✘"));
        assert!(!text.contains("lsp"));
        assert!(!text.contains("rust"));
        assert!(!text.contains("UTF-8[unix]"));
        assert!(text.contains("1:1"));
    }

    #[test]
    fn render_last_resort_drops_non_mode_left_segments() {
        let mut sl = Statusline::new();
        sl.file_path = "extremely/long/path/that/cannot/fit/anywhere.rs".into();
        sl.git_branch = Some("feature".into());
        // Width smaller than the mode indicator; non-mode left segments are dropped and
        // the mode indicator itself is truncated so the result still fits.
        let segments = sl.render(6);
        let text = segment_text(&segments);
        assert_eq!(unicode_width::UnicodeWidthStr::width(text.as_str()), 6);
        assert!(!text.contains("feature"));
    }

    #[test]
    fn render_preserves_unicode_in_path() {
        let sl = sl_with_path("src/日本語.rs");
        let segments = sl.render(80);
        let text = segment_text(&segments);
        assert!(text.contains("日本語.rs"));
        assert_eq!(unicode_width::UnicodeWidthStr::width(text.as_str()), 80);
    }

    #[test]
    fn render_combining_characters_measured_by_width() {
        // "e\u{0301}" is two Unicode scalars but one displayed glyph.
        let sl = sl_with_path("cafe\u{0301}.rs");
        let segments = sl.render(80);
        let text = segment_text(&segments);
        assert!(text.contains("cafe\u{0301}.rs"));
        assert_eq!(unicode_width::UnicodeWidthStr::width(text.as_str()), 80);
    }

    #[test]
    fn mode_indicator_texts() {
        assert_eq!(mode_indicator(StatuslineMode::Normal).0, " NORMAL ");
        assert_eq!(mode_indicator(StatuslineMode::Insert).0, " INSERT ");
        assert_eq!(mode_indicator(StatuslineMode::Visual).0, " VISUAL ");
        assert_eq!(mode_indicator(StatuslineMode::Replace).0, " REPLACE ");
        assert_eq!(mode_indicator(StatuslineMode::Command).0, " COMMAND ");
        assert_eq!(mode_indicator(StatuslineMode::Terminal).0, " TERMINAL ");
        assert_eq!(
            mode_indicator(StatuslineMode::OperatorPending).0,
            " OP-PENDING "
        );
    }

    #[test]
    fn nonzero_fmt_only_nonzero() {
        assert_eq!(nonzero_fmt(0, "x"), None);
        assert_eq!(nonzero_fmt(1, "x"), Some("x1".to_string()));
        assert_eq!(nonzero_fmt(42, "✘ "), Some("✘ 42".to_string()));
    }

    #[test]
    fn display_width_ascii_and_wide() {
        assert_eq!(display_width("abc"), 3);
        assert_eq!(display_width("中"), 2);
        assert_eq!(display_width("🔒"), 2);
        assert_eq!(display_width(""), 0);
    }

    #[test]
    fn total_width_empty() {
        assert_eq!(total_width(&[]), 0);
    }

    #[test]
    fn truncate_to_width_noop_when_fits() {
        assert_eq!(truncate_to_width("hello", 10), "hello");
    }

    #[test]
    fn truncate_to_width_adds_ellipsis() {
        assert_eq!(truncate_to_width("hello world", 8), "hello w…");
    }

    #[test]
    fn truncate_to_width_respects_target() {
        let s = "a very long path/file.rs";
        let out = truncate_to_width(s, 12);
        assert_eq!(unicode_width::UnicodeWidthStr::width(out.as_str()), 12);
        assert!(out.ends_with('…'));
    }

    #[test]
    fn truncate_to_width_wide_characters() {
        // "日本語" has display width 6; truncate to 5 should yield one char + ellipsis (2+1=3?).
        // Actually "日" width 2 + "…" width 1 = 3, which is <= 5.
        let out = truncate_to_width("日本語", 5);
        assert!(out.ends_with('…'));
        assert!(
            unicode_width::UnicodeWidthStr::width(out.as_str()) <= 5,
            "truncated width should not exceed target"
        );
    }

    #[test]
    fn truncate_to_width_zero_target() {
        // Should not produce output wider than the target.
        let out = truncate_to_width("abc", 0);
        assert_eq!(out, "");
    }

    #[test]
    fn truncate_to_width_one_target() {
        let out = truncate_to_width("abc", 1);
        assert_eq!(unicode_width::UnicodeWidthStr::width(out.as_str()), 1);
        assert_eq!(out, "…");
    }

    #[test]
    fn fit_segments_empty_left_right() {
        let mut left = vec![];
        let mut right = vec![];
        fit_segments(&mut left, &mut right, 10);
        assert!(left.is_empty());
        assert!(right.is_empty());
    }

    #[test]
    fn fit_segments_exact_fit() {
        let mut left = vec![StatuslineSegment {
            text: "hello".into(),
            fg: StatuslineColor::Normal,
            bg: StatuslineColor::Normal,
            bold: false,
            italic: false,
        }];
        let mut right = vec![StatuslineSegment {
            text: "world".into(),
            fg: StatuslineColor::Normal,
            bg: StatuslineColor::Normal,
            bold: false,
            italic: false,
        }];
        fit_segments(&mut left, &mut right, 10);
        assert_eq!(segment_text(&left), "hello");
        assert_eq!(segment_text(&right), "world");
    }

    #[test]
    fn fit_segments_drops_right_first() {
        let mut left = vec![StatuslineSegment {
            text: "left".into(),
            fg: StatuslineColor::Normal,
            bg: StatuslineColor::Normal,
            bold: false,
            italic: false,
        }];
        let mut right = vec![
            StatuslineSegment {
                text: "low".into(),
                fg: StatuslineColor::Normal,
                bg: StatuslineColor::Normal,
                bold: false,
                italic: false,
            },
            StatuslineSegment {
                text: "high".into(),
                fg: StatuslineColor::Normal,
                bg: StatuslineColor::Normal,
                bold: false,
                italic: false,
            },
        ];
        fit_segments(&mut left, &mut right, 8);
        // "left" (4) + "high" (4) = 8, "low" dropped.
        assert_eq!(segment_text(&left), "left");
        assert_eq!(right.len(), 1);
        assert_eq!(segment_text(&right), "high");
    }

    #[test]
    fn fit_segments_truncates_left_path() {
        let mut left = vec![
            StatuslineSegment {
                text: " MODE ".into(),
                fg: StatuslineColor::Normal,
                bg: StatuslineColor::Normal,
                bold: false,
                italic: false,
            },
            StatuslineSegment {
                text: " /long/path/file.rs ".into(),
                fg: StatuslineColor::Normal,
                bg: StatuslineColor::Normal,
                bold: false,
                italic: false,
            },
        ];
        let mut right = vec![];
        fit_segments(&mut left, &mut right, 15);
        assert_eq!(left.len(), 2);
        assert_eq!(left[0].text, " MODE ");
        assert!(left[1].text.contains('…'));
        assert_eq!(total_width(&left), 15);
    }

    #[test]
    fn fit_segments_drops_non_mode_left_as_last_resort() {
        let mut left = vec![
            StatuslineSegment {
                text: " MODE ".into(),
                fg: StatuslineColor::Normal,
                bg: StatuslineColor::Normal,
                bold: false,
                italic: false,
            },
            StatuslineSegment {
                text: " extra ".into(),
                fg: StatuslineColor::Normal,
                bg: StatuslineColor::Normal,
                bold: false,
                italic: false,
            },
        ];
        let mut right = vec![];
        fit_segments(&mut left, &mut right, 5);
        assert_eq!(left.len(), 1);
        // The remaining mode segment is truncated so the total fits within 5 columns.
        assert_eq!(left[0].text, " MOD…");
        assert_eq!(total_width(&left), 5);
    }

    use quickcheck::quickcheck;

    quickcheck! {
        fn render_never_exceeds_width(width: usize) -> bool {
            let sl = Statusline::new();
            let segments = sl.render(width);
            total_width(&segments) <= width
        }
    }

    quickcheck! {
        fn render_path_statusline_never_exceeds_width(path: String, width: usize) -> bool {
            let mut sl = Statusline::new();
            // Filter out control characters that would distort display width.
            sl.file_path = path.chars().filter(|c| !c.is_control()).collect();
            let segments = sl.render(width);
            total_width(&segments) <= width
        }
    }

    quickcheck! {
        fn truncate_to_width_never_exceeds_target(s: String, target: usize) -> bool {
            let out = truncate_to_width(&s, target);
            unicode_width::UnicodeWidthStr::width(out.as_str()) <= target
        }
    }

    quickcheck! {
        fn truncate_to_width_is_prefix_or_empty(s: String, target: usize) -> bool {
            let out = truncate_to_width(&s, target);
            out.is_empty() || out == s || (out.ends_with('…') && s.starts_with(out.trim_end_matches('…')))
        }
    }

    quickcheck! {
        fn nonzero_fmt_zero_always_none(n: usize) -> bool {
            (n == 0) == (nonzero_fmt(n, "x").is_none())
        }
    }
}
