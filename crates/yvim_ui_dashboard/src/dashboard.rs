use crate::{RecentFile, RenderedLine};
use chrono::Utc;
use std::io;
use std::path::{Path, PathBuf};
use unicode_width::UnicodeWidthStr;

/// Configurable startup dashboard.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Dashboard {
    /// Header text shown at the top.
    pub header: String,
    /// Footer text shown at the bottom.
    pub footer: String,
    /// Recently opened files.
    pub recent_files: Vec<RecentFile>,
    /// Shortcut bindings displayed as hints.
    pub shortcuts: Vec<(String, String)>,
}

impl Default for Dashboard {
    fn default() -> Self {
        Self {
            header: "YVIM".to_string(),
            footer: String::new(),
            recent_files: Vec::new(),
            shortcuts: Vec::new(),
        }
    }
}

impl Dashboard {
    /// Create a new dashboard with default settings.
    pub fn new() -> Self {
        Self::default()
    }

    /// Render the dashboard to fit inside `width` x `height`.
    pub fn render(&self, width: usize, height: usize) -> Vec<RenderedLine> {
        let mut lines = Vec::new();
        let mut row = 0usize;

        if !self.header.is_empty() && row < height {
            lines.push(RenderedLine {
                text: center(&self.header, width),
            });
            row += 1;
        }
        if row < height {
            lines.push(RenderedLine {
                text: String::new(),
            });
            row += 1;
        }
        if !self.recent_files.is_empty() && row < height {
            lines.push(RenderedLine {
                text: truncate("Recent files:", width),
            });
            row += 1;
        }
        for file in &self.recent_files {
            if row >= height {
                break;
            }
            let name = file.path.to_string_lossy();
            let label = if width >= 2 {
                format!("  {}", truncate(&name, width - 2))
            } else {
                truncate(&name, width)
            };
            lines.push(RenderedLine { text: label });
            row += 1;
        }
        if row < height {
            lines.push(RenderedLine {
                text: String::new(),
            });
            row += 1;
        }
        for (key, desc) in &self.shortcuts {
            if row >= height {
                break;
            }
            let text = format!("  {}  {}", key, desc);
            lines.push(RenderedLine {
                text: truncate(&text, width),
            });
            row += 1;
        }
        while row < height {
            lines.push(RenderedLine {
                text: String::new(),
            });
            row += 1;
        }
        if !self.footer.is_empty() && !lines.is_empty() {
            let idx = lines.len() - 1;
            // Preserve the header if the dashboard is only one line tall.
            if lines.len() >= 2 || self.header.is_empty() {
                lines[idx] = RenderedLine {
                    text: center(&self.footer, width),
                };
            }
        }
        lines
    }
}

impl Dashboard {
    /// Add a file to the top of the recent-files list, removing duplicates and
    /// enforcing `limit`.
    pub fn add_recent_file(&mut self, path: PathBuf, limit: usize) {
        self.recent_files.retain(|f| f.path != path);
        self.recent_files.insert(
            0,
            RecentFile {
                path,
                last_opened: Utc::now(),
            },
        );
        self.recent_files.truncate(limit);
    }

    /// Load recent files from a line-oriented file on disk.
    ///
    /// Each non-empty line is treated as a path. Files are loaded in the order
    /// they appear (most recent first). Existing in-memory entries are replaced.
    ///
    /// # Errors
    ///
    /// Returns [`io::Error`] if the file cannot be read.
    pub fn load_recent_files<P: AsRef<Path>>(&mut self, path: P, limit: usize) -> io::Result<()> {
        let contents = std::fs::read_to_string(path)?;
        self.recent_files.clear();
        for line in contents.lines() {
            let p = PathBuf::from(line);
            if !p.as_os_str().is_empty() {
                self.recent_files.push(RecentFile {
                    path: p,
                    last_opened: Utc::now(),
                });
            }
        }
        self.recent_files.truncate(limit);
        Ok(())
    }

    /// Render the dashboard into a rectangular region of `grid`.
    ///
    /// The dashboard is first laid out for the requested `width` and `height`,
    /// then each line is drawn at `(row, col)` and clipped to the grid bounds.
    /// Returns the number of rows drawn.
    #[allow(clippy::too_many_arguments)]
    pub fn render_to_grid(
        &self,
        grid: &mut yvim_renderer::Grid,
        row: usize,
        col: usize,
        width: usize,
        height: usize,
        fg: yvim_core::Color,
        bg: yvim_core::Color,
    ) -> usize {
        if width == 0 || height == 0 || row >= grid.height() || col >= grid.width() {
            return 0;
        }

        let lines = self.render(width, height);
        let attrs = yvim_core::CellAttributes::empty();
        let max_x = (col + width).min(grid.width());
        let max_y = (row + height).min(grid.height());

        for (i, line) in lines.iter().enumerate() {
            let y = row + i;
            if y >= max_y {
                break;
            }

            // Fill the row background so empty areas match.
            for x in col..max_x {
                grid.set(
                    y,
                    x,
                    yvim_core::Cell {
                        ch: ' ',
                        fg,
                        bg,
                        attrs,
                    },
                );
            }

            let text = truncate(&line.text, max_x - col);
            grid.put_str(y, col, &text, fg, bg, attrs);
        }

        lines.len().min(max_y - row)
    }

    /// Save the current recent-files list to a line-oriented file on disk.
    ///
    /// Parent directories are created if necessary.
    ///
    /// # Errors
    ///
    /// Returns [`io::Error`] if the file cannot be written.
    pub fn save_recent_files<P: AsRef<Path>>(&self, path: P) -> io::Result<()> {
        let path = path.as_ref();
        if let Some(parent) = path.parent() {
            std::fs::create_dir_all(parent)?;
        }
        let mut contents = String::new();
        for file in &self.recent_files {
            contents.push_str(&file.path.to_string_lossy());
            contents.push('\n');
        }
        std::fs::write(path, contents)
    }
}

fn center(text: &str, width: usize) -> String {
    let text = truncate(text, width);
    let visual_width = text.width();
    let padding = width.saturating_sub(visual_width) / 2;
    format!("{}{}", " ".repeat(padding), text)
}

fn truncate(text: &str, width: usize) -> String {
    let mut len = 0;
    let mut result = String::new();
    for ch in text.chars() {
        let w = unicode_width::UnicodeWidthChar::width(ch).unwrap_or(1);
        if len + w > width {
            break;
        }
        result.push(ch);
        len += w;
    }
    result
}

#[cfg(test)]
mod tests {
    use super::*;
    use quickcheck::quickcheck;
    use std::io::Write;
    use tempfile::TempDir;
    use unicode_width::UnicodeWidthStr;

    #[test]
    fn test_new_and_default() {
        let d = Dashboard::new();
        assert_eq!(d.header, "YVIM");
        assert!(d.footer.is_empty());
        assert!(d.recent_files.is_empty());
        assert!(d.shortcuts.is_empty());
        assert_eq!(Dashboard::default(), d);
    }

    #[test]
    fn test_render_empty_dashboard() {
        let mut d = Dashboard::new();
        d.header.clear();
        let lines = d.render(40, 10);
        assert_eq!(lines.len(), 10);
        assert!(lines.iter().all(|l| l.text.is_empty()));
    }

    #[test]
    fn test_render_zero_dimensions() {
        let d = sample_dashboard();
        let lines = d.render(0, 0);
        assert!(lines.is_empty());
    }

    #[test]
    fn test_render_zero_height() {
        let d = sample_dashboard();
        let lines = d.render(40, 0);
        assert!(lines.is_empty());
    }

    #[test]
    fn test_render_zero_width() {
        let d = sample_dashboard();
        let lines = d.render(0, 5);
        assert_eq!(lines.len(), 5);
        assert!(lines.iter().all(|l| l.text.is_empty()));
    }

    #[test]
    fn test_render_fits_height() {
        let d = sample_dashboard();
        let lines = d.render(40, 5);
        assert_eq!(lines.len(), 5);
    }

    #[test]
    fn test_render_header_centered() {
        let mut d = Dashboard::new();
        d.header = "YVIM".to_string();
        let lines = d.render(10, 5);
        assert_eq!(lines[0].text, "   YVIM");
    }

    #[test]
    fn test_render_long_header_truncated() {
        let mut d = Dashboard::new();
        d.header = "abcdefghijklmnopqrstuvwxyz".to_string();
        let lines = d.render(10, 5);
        assert_eq!(lines[0].text, "abcdefghij");
        assert_eq!(lines[0].text.width(), 10);
    }

    #[test]
    fn test_render_footer_at_bottom() {
        let mut d = Dashboard::new();
        d.header = "YVIM".to_string();
        d.footer = "v0.1.0".to_string();
        let lines = d.render(40, 10);
        assert_eq!(lines.last().unwrap().text, center("v0.1.0", 40));
        assert!(lines[0].text.contains("YVIM"));
    }

    #[test]
    fn test_render_footer_only() {
        let mut d = Dashboard::new();
        d.footer = "footer".to_string();
        let lines = d.render(40, 3);
        assert_eq!(lines.last().unwrap().text, center("footer", 40));
    }

    #[test]
    fn test_render_footer_preserved_when_single_line() {
        let mut d = Dashboard::new();
        d.header = "YVIM".to_string();
        d.footer = "foot".to_string();
        let lines = d.render(40, 1);
        assert_eq!(lines.len(), 1);
        assert!(lines[0].text.contains("YVIM"));
    }

    #[test]
    fn test_render_recent_files() {
        let d = sample_dashboard();
        let lines = d.render(40, 10);
        let text = lines
            .iter()
            .map(|l| l.text.as_str())
            .collect::<Vec<_>>()
            .join("\n");
        assert!(text.contains("Recent files"));
        assert!(text.contains("src/main.rs"));
    }

    #[test]
    fn test_render_recent_file_truncated() {
        let mut d = Dashboard::new();
        d.recent_files.push(RecentFile {
            path: PathBuf::from("/very/long/path/that/exceeds/width.rs"),
            last_opened: Utc::now(),
        });
        let lines = d.render(20, 10);
        let line = lines.iter().find(|l| l.text.contains("/very")).unwrap();
        assert_eq!(line.text.width(), 20);
    }

    #[test]
    fn test_render_shortcuts() {
        let d = sample_dashboard();
        let lines = d.render(40, 10);
        let text = lines
            .iter()
            .map(|l| l.text.as_str())
            .collect::<Vec<_>>()
            .join("\n");
        assert!(text.contains("New file"));
    }

    #[test]
    fn test_render_shortcut_truncated() {
        let mut d = Dashboard::new();
        d.shortcuts.push((
            "e".to_string(),
            "a very long description that exceeds width".to_string(),
        ));
        let lines = d.render(20, 5);
        let line = lines.iter().find(|l| l.text.contains("e  ")).unwrap();
        assert_eq!(line.text.width(), 20);
    }

    #[test]
    fn test_render_content_clipped_by_height() {
        let mut d = Dashboard::new();
        d.header = "YVIM".to_string();
        for i in 0..10 {
            d.recent_files.push(RecentFile {
                path: PathBuf::from(format!("/tmp/{i}")),
                last_opened: Utc::now(),
            });
        }
        d.shortcuts.push(("e".to_string(), "New file".to_string()));
        let lines = d.render(40, 6);
        assert_eq!(lines.len(), 6);
        let text = lines
            .iter()
            .map(|l| l.text.as_str())
            .collect::<Vec<_>>()
            .join("\n");
        assert!(text.contains("Recent files"));
        assert!(text.contains("/tmp/0"));
        assert!(!text.contains("New file"));
    }

    #[test]
    fn test_render_all_sections() {
        let mut d = Dashboard::new();
        d.header = "YVIM".to_string();
        d.footer = "foot".to_string();
        d.recent_files.push(RecentFile {
            path: PathBuf::from("/tmp/x"),
            last_opened: Utc::now(),
        });
        d.shortcuts.push(("e".to_string(), "New file".to_string()));
        let lines = d.render(40, 10);
        let text = lines
            .iter()
            .map(|l| l.text.as_str())
            .collect::<Vec<_>>()
            .join("\n");
        assert!(text.contains("YVIM"));
        assert!(text.contains("Recent files"));
        assert!(text.contains("/tmp/x"));
        assert!(text.contains("New file"));
        assert_eq!(lines.last().unwrap().text, center("foot", 40));
    }

    #[test]
    fn test_add_recent_file_moves_to_front() {
        let mut db = Dashboard::new();
        db.add_recent_file(PathBuf::from("/tmp/a"), 10);
        db.add_recent_file(PathBuf::from("/tmp/b"), 10);
        db.add_recent_file(PathBuf::from("/tmp/a"), 10);
        assert_eq!(db.recent_files.len(), 2);
        assert_eq!(db.recent_files[0].path, PathBuf::from("/tmp/a"));
        assert_eq!(db.recent_files[1].path, PathBuf::from("/tmp/b"));
    }

    #[test]
    fn test_add_recent_file_enforces_limit() {
        let mut db = Dashboard::new();
        db.add_recent_file(PathBuf::from("/tmp/a"), 2);
        db.add_recent_file(PathBuf::from("/tmp/b"), 2);
        db.add_recent_file(PathBuf::from("/tmp/c"), 2);
        assert_eq!(db.recent_files.len(), 2);
        assert_eq!(db.recent_files[0].path, PathBuf::from("/tmp/c"));
        assert_eq!(db.recent_files[1].path, PathBuf::from("/tmp/b"));
    }

    #[test]
    fn test_add_recent_file_limit_zero() {
        let mut db = Dashboard::new();
        db.add_recent_file(PathBuf::from("/tmp/a"), 0);
        assert!(db.recent_files.is_empty());
    }

    #[test]
    fn test_add_recent_file_updates_timestamp() {
        let mut db = Dashboard::new();
        db.add_recent_file(PathBuf::from("/tmp/a"), 10);
        let first = db.recent_files[0].last_opened;
        std::thread::sleep(std::time::Duration::from_millis(10));
        db.add_recent_file(PathBuf::from("/tmp/a"), 10);
        let second = db.recent_files[0].last_opened;
        assert!(second > first);
    }

    #[test]
    fn test_save_and_load_recent_files() {
        let mut db = Dashboard::new();
        db.add_recent_file(PathBuf::from("/tmp/first"), 10);
        db.add_recent_file(PathBuf::from("/tmp/second"), 10);

        let dir = TempDir::new().unwrap();
        let path = dir.path().join("recent");
        db.save_recent_files(&path).unwrap();

        let mut loaded = Dashboard::new();
        loaded.load_recent_files(&path, 10).unwrap();
        assert_eq!(loaded.recent_files.len(), 2);
        assert_eq!(loaded.recent_files[0].path, PathBuf::from("/tmp/second"));
        assert_eq!(loaded.recent_files[1].path, PathBuf::from("/tmp/first"));
    }

    #[test]
    fn test_save_recent_files_creates_parent_dirs() {
        let db = Dashboard::new();
        let dir = TempDir::new().unwrap();
        let path = dir.path().join("nested/deep/recent");
        db.save_recent_files(&path).unwrap();
        assert!(path.exists());
    }

    #[test]
    fn test_save_and_load_empty_recent_files() {
        let db = Dashboard::new();
        let dir = TempDir::new().unwrap();
        let path = dir.path().join("recent");
        db.save_recent_files(&path).unwrap();

        let mut loaded = Dashboard::new();
        loaded.recent_files.push(RecentFile {
            path: PathBuf::from("/tmp/stale"),
            last_opened: Utc::now(),
        });
        loaded.load_recent_files(&path, 10).unwrap();
        assert!(loaded.recent_files.is_empty());
    }

    #[test]
    fn test_load_recent_files_ignores_empty_lines() {
        let dir = TempDir::new().unwrap();
        let path = dir.path().join("recent");
        {
            let mut f = std::fs::File::create(&path).unwrap();
            writeln!(f, "/tmp/one").unwrap();
            writeln!(f).unwrap();
            writeln!(f, "/tmp/two").unwrap();
        }

        let mut db = Dashboard::new();
        db.load_recent_files(&path, 10).unwrap();
        assert_eq!(db.recent_files.len(), 2);
        assert_eq!(db.recent_files[0].path, PathBuf::from("/tmp/one"));
        assert_eq!(db.recent_files[1].path, PathBuf::from("/tmp/two"));
    }

    #[test]
    fn test_load_recent_files_preserves_whitespace_only_lines() {
        let dir = TempDir::new().unwrap();
        let path = dir.path().join("recent");
        std::fs::write(&path, "/tmp/one\n   \n/tmp/two\n").unwrap();

        let mut db = Dashboard::new();
        db.load_recent_files(&path, 10).unwrap();
        assert_eq!(db.recent_files.len(), 3);
        assert_eq!(db.recent_files[1].path, PathBuf::from("   "));
    }

    #[test]
    fn test_load_recent_files_limit_zero() {
        let dir = TempDir::new().unwrap();
        let path = dir.path().join("recent");
        std::fs::write(&path, "/tmp/one\n/tmp/two\n").unwrap();

        let mut db = Dashboard::new();
        db.load_recent_files(&path, 0).unwrap();
        assert!(db.recent_files.is_empty());
    }

    #[test]
    fn test_load_recent_files_missing_is_error() {
        let mut db = Dashboard::new();
        assert!(
            db.load_recent_files("/nonexistent/path/recent", 10)
                .is_err()
        );
    }

    #[test]
    fn test_load_recent_files_unicode_roundtrip() {
        let mut db = Dashboard::new();
        db.add_recent_file(PathBuf::from("/tmp/文件\u{1F600}.rs"), 10);

        let dir = TempDir::new().unwrap();
        let path = dir.path().join("recent");
        db.save_recent_files(&path).unwrap();

        let mut loaded = Dashboard::new();
        loaded.load_recent_files(&path, 10).unwrap();
        assert_eq!(loaded.recent_files.len(), 1);
        assert_eq!(
            loaded.recent_files[0].path,
            PathBuf::from("/tmp/文件\u{1F600}.rs")
        );
    }

    #[test]
    fn test_center_basic() {
        assert_eq!(center("YVIM", 10), "   YVIM");
        assert_eq!(center("YVIM", 4), "YVIM");
        assert_eq!(center("YVIM", 3), "YVI");
        assert_eq!(center("YVIM", 0), "");
    }

    #[test]
    fn test_center_odd_padding() {
        // width 9, text 4 -> padding 2
        assert_eq!(center("YVIM", 9), "  YVIM");
    }

    #[test]
    fn test_truncate_basic() {
        assert_eq!(truncate("hello", 3), "hel");
        assert_eq!(truncate("hello", 10), "hello");
        assert_eq!(truncate("hello", 0), "");
    }

    #[test]
    fn test_truncate_wide_chars() {
        // "文件" is four display columns wide.
        assert_eq!(truncate("文件", 3), "文");
        assert_eq!(truncate("文件", 4), "文件");
        assert_eq!(truncate("文件", 2), "文");
    }

    #[test]
    fn test_truncate_zero_width_char() {
        let text = "a\u{200B}b";
        // Zero-width characters are preserved but do not consume width budget.
        assert_eq!(truncate(text, 2), "a\u{200B}b");
        assert_eq!(truncate(text, 2).width(), 2);
    }

    #[test]
    fn prop_render_lines_count() {
        fn prop(width: u16, height: u8) -> bool {
            let d = sample_dashboard();
            let lines = d.render(width as usize, height as usize);
            lines.len() == height as usize
        }
        quickcheck(prop as fn(u16, u8) -> bool);
    }

    #[test]
    fn prop_render_lines_fit_width() {
        fn prop(width: u8, height: u8) -> bool {
            let d = sample_dashboard();
            let width = width as usize;
            let lines = d.render(width, height as usize);
            lines.iter().all(|l| l.text.width() <= width)
        }
        quickcheck(prop as fn(u8, u8) -> bool);
    }

    #[test]
    fn prop_truncate_width() {
        fn prop(text: String, width: u8) -> bool {
            let width = width as usize;
            truncate(&text, width).width() <= width
        }
        quickcheck(prop as fn(String, u8) -> bool);
    }

    #[test]
    fn prop_center_width() {
        fn prop(text: String, width: u8) -> bool {
            let width = width as usize;
            center(&text, width).width() <= width
        }
        quickcheck(prop as fn(String, u8) -> bool);
    }

    #[test]
    fn prop_truncate_idempotent() {
        fn prop(text: String, width: u8) -> bool {
            let width = width as usize;
            let once = truncate(&text, width);
            let twice = truncate(&once, width);
            once == twice
        }
        quickcheck(prop as fn(String, u8) -> bool);
    }

    #[test]
    fn prop_add_recent_file_respects_limit() {
        fn prop(limit: u8) -> bool {
            let mut db = Dashboard::new();
            for i in 0..20 {
                db.add_recent_file(PathBuf::from(format!("/tmp/{i}")), limit as usize);
            }
            db.recent_files.len() == (limit as usize).min(20)
        }
        quickcheck(prop as fn(u8) -> bool);
    }

    fn sample_dashboard() -> Dashboard {
        let mut d = Dashboard::new();
        d.header = "YVIM".to_string();
        d.recent_files.push(RecentFile {
            path: PathBuf::from("src/main.rs"),
            last_opened: Utc::now(),
        });
        d.shortcuts.push(("e".to_string(), "New file".to_string()));
        d
    }
}
