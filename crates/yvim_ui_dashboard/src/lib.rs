//! `yvim_ui_dashboard` — Startup dashboard (like Vim's startup screen).
//!
//! Displays recent files, quick actions, and key hints.

#![warn(missing_docs)]

mod dashboard;
mod error;
mod recent_file;
mod rendered_line;

pub use dashboard::Dashboard;
pub use error::Error;
pub use recent_file::RecentFile;
pub use rendered_line::RenderedLine;

#[cfg(test)]
mod tests {
    use super::*;
    use chrono::Utc;
    use std::path::PathBuf;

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

    #[test]
    fn test_render_header() {
        let d = sample_dashboard();
        let lines = d.render(40, 10);
        assert!(lines[0].text.contains("YVIM"));
    }

    #[test]
    fn test_render_recent_files() {
        let d = sample_dashboard();
        let lines = d.render(40, 10);
        let text: String = lines
            .iter()
            .map(|l| l.text.clone())
            .collect::<Vec<_>>()
            .join("\n");
        assert!(text.contains("Recent files"));
        assert!(text.contains("src/main.rs"));
    }

    #[test]
    fn test_render_shortcuts() {
        let d = sample_dashboard();
        let lines = d.render(40, 10);
        let text: String = lines
            .iter()
            .map(|l| l.text.clone())
            .collect::<Vec<_>>()
            .join("\n");
        assert!(text.contains("New file"));
    }

    #[test]
    fn test_render_fits_height() {
        let d = sample_dashboard();
        let lines = d.render(40, 5);
        assert_eq!(lines.len(), 5);
    }
}
