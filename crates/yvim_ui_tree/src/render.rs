//! File tree rendering to a terminal grid.

use yvim_core::{Cell, CellAttributes, Color};
use yvim_renderer::Grid;

use crate::{EntryType, FileTree, GitStatus, TreeEntry};

impl FileTree {
    /// Render the tree into a rectangular region of `grid`.
    ///
    /// The view is automatically scrolled so that the currently selected entry
    /// stays visible.  Directories, files, and symlinks can be tinted with
    /// separate foreground colors.  The selected row uses `selected_bg`.
    ///
    /// Returns the number of rows drawn.
    #[allow(clippy::too_many_arguments)]
    pub fn render_to_grid(
        &self,
        grid: &mut Grid,
        row: usize,
        col: usize,
        width: usize,
        height: usize,
        fg: Color,
        bg: Color,
        selected_bg: Color,
        dir_fg: Color,
        file_fg: Color,
        symlink_fg: Color,
    ) -> usize {
        if width == 0 || height == 0 || row >= grid.height() || col >= grid.width() {
            return 0;
        }

        let flat = self.flatten_entries();
        let max_offset = flat.len().saturating_sub(height);
        let offset = self
            .selected_index
            .saturating_sub(height / 2)
            .min(max_offset);

        let attrs = CellAttributes::empty();
        let max_x = (col + width).min(grid.width());
        let max_y = (row + height).min(grid.height());
        let mut drawn = 0;

        for (i, entry) in flat.iter().enumerate().skip(offset).take(height) {
            let y = row + drawn;
            if y >= max_y {
                break;
            }

            let is_selected = i == self.selected_index;
            let line_bg = if is_selected { selected_bg } else { bg };
            let entry_fg = match entry.entry_type {
                EntryType::Directory { .. } => dir_fg,
                EntryType::File { .. } => file_fg,
                EntryType::Symlink { .. } => symlink_fg,
            };

            let prefix = entry_prefix(entry);
            let status = entry.git_status.map(git_status_char).unwrap_or(' ');
            let mut line = format!("{}{} {}", prefix, entry.name, status);
            line = pad_or_truncate(&line, max_x - col);

            // Fill the row background first so empty cells match the line bg.
            for c in col..max_x {
                grid.set(
                    y,
                    c,
                    Cell {
                        ch: ' ',
                        fg,
                        bg: line_bg,
                        attrs,
                    },
                );
            }
            grid.put_str(y, col, &line, entry_fg, line_bg, attrs);

            drawn += 1;
        }

        drawn
    }
}

fn entry_prefix(entry: &TreeEntry) -> String {
    let indent = "  ".repeat(entry.depth);
    let icon = match entry.entry_type {
        EntryType::Directory { .. } => {
            if entry.expanded {
                "▼ "
            } else {
                "▶ "
            }
        }
        EntryType::Symlink { .. } => "↪ ",
        EntryType::File { .. } => "  ",
    };
    format!("{}{}", indent, icon)
}

fn git_status_char(status: GitStatus) -> char {
    match status {
        GitStatus::Added => '+',
        GitStatus::Modified => '~',
        GitStatus::Deleted => '×',
        GitStatus::Renamed => '»',
        GitStatus::Untracked => '?',
        GitStatus::Ignored => '!',
        GitStatus::Conflicted => '✗',
        GitStatus::Staged => '●',
    }
}

fn pad_or_truncate(text: &str, width: usize) -> String {
    use unicode_width::UnicodeWidthStr;
    if width == 0 {
        return String::new();
    }
    let mut result = text.to_string();
    while UnicodeWidthStr::width(&*result) > width && !result.is_empty() {
        result.pop();
    }
    while UnicodeWidthStr::width(&*result) < width {
        result.push(' ');
    }
    result
}

#[cfg(test)]
mod tests {
    use std::io::Write;

    use tempfile::TempDir;
    use yvim_core::Color;
    use yvim_renderer::Grid;

    use super::*;

    #[test]
    fn test_render_to_grid_shows_entries() {
        let tmp = TempDir::new().unwrap();
        std::fs::create_dir_all(tmp.path().join("a/b")).unwrap();
        std::fs::File::create(tmp.path().join("a/file.txt")).unwrap();

        let mut tree = FileTree::new(tmp.path());
        tree.toggle_expand(0);

        let mut grid = Grid::new(40, 10);
        let drawn = tree.render_to_grid(
            &mut grid,
            0,
            0,
            40,
            10,
            Color::Default,
            Color::Default,
            Color::Indexed(8),
            Color::Default,
            Color::Default,
            Color::Default,
        );
        assert!(drawn >= 3);

        let mut found = false;
        for r in 0..drawn {
            let row_text: String = (0..grid.width())
                .map(|c| grid.get(r, c).unwrap().ch)
                .collect();
            if row_text.contains("file.txt") {
                found = true;
                break;
            }
        }
        assert!(found, "file.txt should be visible after expanding");
    }

    #[test]
    fn test_render_to_grid_selected_row_highlighted() {
        let tmp = TempDir::new().unwrap();
        std::fs::File::create(tmp.path().join("x.txt")).unwrap();

        let tree = FileTree::new(tmp.path());
        let mut grid = Grid::new(40, 5);
        tree.render_to_grid(
            &mut grid,
            0,
            0,
            40,
            5,
            Color::Default,
            Color::Default,
            Color::Rgb(64, 64, 64),
            Color::Default,
            Color::Default,
            Color::Default,
        );

        let cell = grid.get(0, 2).unwrap();
        assert_eq!(cell.bg, Color::Rgb(64, 64, 64));
    }

    #[test]
    fn test_render_to_grid_scrolling() {
        let tmp = TempDir::new().unwrap();
        for i in 0..20 {
            std::fs::File::create(tmp.path().join(format!("file{}.txt", i))).unwrap();
        }

        let mut tree = FileTree::new(tmp.path());
        tree.selected_index = 15;
        let expected = tree.flatten_entries()[15].name.clone();

        let mut grid = Grid::new(40, 5);
        tree.render_to_grid(
            &mut grid,
            0,
            0,
            40,
            5,
            Color::Default,
            Color::Default,
            Color::Indexed(8),
            Color::Default,
            Color::Default,
            Color::Default,
        );

        let mut found = false;
        for r in 0..5 {
            let row_text: String = (0..grid.width())
                .map(|c| grid.get(r, c).unwrap().ch)
                .collect();
            if row_text.contains(&expected) {
                found = true;
                break;
            }
        }
        assert!(found, "selected entry '{}' should be visible", expected);
    }

    #[test]
    fn test_render_to_grid_symlink() {
        let tmp = TempDir::new().unwrap();
        let target = tmp.path().join("target.txt");
        let mut f = std::fs::File::create(&target).unwrap();
        f.write_all(b"hi").unwrap();
        #[cfg(unix)]
        std::os::unix::fs::symlink(&target, tmp.path().join("link.txt")).unwrap();
        #[cfg(windows)]
        std::os::windows::fs::symlink_file(&target, tmp.path().join("link.txt")).unwrap();

        let tree = FileTree::new(tmp.path());
        let mut grid = Grid::new(40, 5);
        tree.render_to_grid(
            &mut grid,
            0,
            0,
            40,
            5,
            Color::Default,
            Color::Default,
            Color::Indexed(8),
            Color::Default,
            Color::Default,
            Color::Default,
        );

        let row_text: String = (0..grid.width())
            .map(|c| grid.get(0, c).unwrap().ch)
            .collect();
        assert!(row_text.contains("link.txt"));
    }

    fn row_text(grid: &Grid, r: usize) -> String {
        (0..grid.width())
            .map(|c| grid.get(r, c).unwrap().ch)
            .collect()
    }

    fn fg_at(grid: &Grid, r: usize, c: usize) -> Color {
        grid.get(r, c).unwrap().fg
    }

    #[test]
    fn render_zero_width_or_height_returns_zero() {
        let tmp = tempfile::tempdir().unwrap();
        std::fs::File::create(tmp.path().join("x.txt")).unwrap();
        let tree = FileTree::new(tmp.path());
        let mut grid = Grid::new(10, 10);
        assert_eq!(
            tree.render_to_grid(
                &mut grid,
                0,
                0,
                0,
                10,
                Color::Default,
                Color::Default,
                Color::Indexed(8),
                Color::Default,
                Color::Default,
                Color::Default,
            ),
            0
        );
        assert_eq!(
            tree.render_to_grid(
                &mut grid,
                0,
                0,
                10,
                0,
                Color::Default,
                Color::Default,
                Color::Indexed(8),
                Color::Default,
                Color::Default,
                Color::Default,
            ),
            0
        );
    }

    #[test]
    fn render_out_of_bounds_start_returns_zero() {
        let tmp = tempfile::tempdir().unwrap();
        std::fs::File::create(tmp.path().join("x.txt")).unwrap();
        let tree = FileTree::new(tmp.path());
        let mut grid = Grid::new(10, 10);
        assert_eq!(
            tree.render_to_grid(
                &mut grid,
                10,
                0,
                10,
                10,
                Color::Default,
                Color::Default,
                Color::Indexed(8),
                Color::Default,
                Color::Default,
                Color::Default,
            ),
            0
        );
        assert_eq!(
            tree.render_to_grid(
                &mut grid,
                0,
                10,
                10,
                10,
                Color::Default,
                Color::Default,
                Color::Indexed(8),
                Color::Default,
                Color::Default,
                Color::Default,
            ),
            0
        );
    }

    #[test]
    fn render_clips_to_grid_bounds() {
        let tmp = tempfile::tempdir().unwrap();
        for i in 0..5 {
            std::fs::File::create(tmp.path().join(format!("file{i}.txt"))).unwrap();
        }
        let tree = FileTree::new(tmp.path());
        let mut grid = Grid::new(10, 3);
        let drawn = tree.render_to_grid(
            &mut grid,
            1,
            2,
            20,
            10,
            Color::Default,
            Color::Default,
            Color::Indexed(8),
            Color::Default,
            Color::Default,
            Color::Default,
        );
        assert_eq!(drawn, 2);
        assert!(row_text(&grid, 0).chars().all(|ch| ch == ' '));
        assert!(row_text(&grid, 1).trim_start().starts_with("file"));
    }

    #[test]
    fn render_selected_index_out_of_bounds_does_not_panic() {
        let tmp = tempfile::tempdir().unwrap();
        let mut tree = FileTree::new(tmp.path());
        tree.selected_index = 5;
        let mut grid = Grid::new(10, 10);
        assert_eq!(
            tree.render_to_grid(
                &mut grid,
                0,
                0,
                10,
                10,
                Color::Default,
                Color::Default,
                Color::Indexed(8),
                Color::Default,
                Color::Default,
                Color::Default,
            ),
            0
        );
    }

    #[test]
    fn render_uses_entry_specific_foreground() {
        let tmp = tempfile::tempdir().unwrap();
        std::fs::create_dir(tmp.path().join("adir")).unwrap();
        std::fs::File::create(tmp.path().join("adir/zfile.txt")).unwrap();
        let mut tree = FileTree::new(tmp.path());
        tree.toggle_expand(0);

        let mut grid = Grid::new(40, 5);
        tree.render_to_grid(
            &mut grid,
            0,
            0,
            40,
            5,
            Color::Default,
            Color::Default,
            Color::Indexed(8),
            Color::RED,
            Color::GREEN,
            Color::Default,
        );

        let dir_row = row_text(&grid, 0);
        let file_row = row_text(&grid, 1);
        let dir_name_col = dir_row.find('a').unwrap();
        let file_name_col = file_row.find('z').unwrap();
        assert_eq!(fg_at(&grid, 0, dir_name_col), Color::RED);
        assert_eq!(fg_at(&grid, 1, file_name_col), Color::GREEN);
    }

    #[test]
    fn render_wide_name_does_not_overflow() {
        let tmp = tempfile::tempdir().unwrap();
        std::fs::File::create(tmp.path().join("中中中中中.txt")).unwrap();
        let tree = FileTree::new(tmp.path());
        let mut grid = Grid::new(8, 3);
        tree.render_to_grid(
            &mut grid,
            0,
            0,
            8,
            3,
            Color::Default,
            Color::Default,
            Color::Indexed(8),
            Color::Default,
            Color::Default,
            Color::Default,
        );
        // The grid should contain exactly eight columns; no panic or out-of-bounds write.
        assert_eq!(grid.width(), 8);
        assert_eq!(grid.height(), 3);
    }

    #[test]
    fn git_status_chars() {
        use crate::GitStatus;
        assert_eq!(git_status_char(GitStatus::Added), '+');
        assert_eq!(git_status_char(GitStatus::Modified), '~');
        assert_eq!(git_status_char(GitStatus::Deleted), '×');
        assert_eq!(git_status_char(GitStatus::Renamed), '»');
        assert_eq!(git_status_char(GitStatus::Untracked), '?');
        assert_eq!(git_status_char(GitStatus::Ignored), '!');
        assert_eq!(git_status_char(GitStatus::Conflicted), '✗');
        assert_eq!(git_status_char(GitStatus::Staged), '●');
    }

    #[test]
    fn entry_prefix_icons_and_indentation() {
        use crate::entry::{EntryType, TreeEntry};
        let file = TreeEntry {
            path: std::path::PathBuf::from("/a.txt"),
            name: "a.txt".into(),
            entry_type: EntryType::File {
                size: 0,
                modified: std::time::UNIX_EPOCH,
            },
            expanded: false,
            children: vec![],
            depth: 0,
            git_status: None,
            diagnostics: vec![],
        };
        assert!(entry_prefix(&file).starts_with("  "));

        let mut dir = file.clone();
        dir.entry_type = EntryType::Directory { child_count: 0 };
        assert!(entry_prefix(&dir).starts_with("▶ "));

        dir.expanded = true;
        assert!(entry_prefix(&dir).starts_with("▼ "));

        let mut link = file.clone();
        link.entry_type = EntryType::Symlink {
            target: std::path::PathBuf::from("/target"),
        };
        assert!(entry_prefix(&link).starts_with("↪ "));

        let mut nested = file.clone();
        nested.depth = 2;
        assert!(entry_prefix(&nested).starts_with("    "));
    }

    #[test]
    fn pad_or_truncate_preserves_display_width() {
        use unicode_width::UnicodeWidthStr;
        fn prop(s: String, w: u8) -> bool {
            let width = w as usize;
            let out = pad_or_truncate(&s, width);
            let dw = UnicodeWidthStr::width(&*out);
            if width == 0 {
                out.is_empty() && dw == 0
            } else {
                dw == width
            }
        }
        quickcheck::quickcheck(prop as fn(String, u8) -> bool);
    }
}
