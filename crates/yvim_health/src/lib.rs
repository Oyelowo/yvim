//! `yvim_health` — Health check diagnostics for YVIM.
//!
//! Checks LSP servers, tree-sitter parsers, git, clipboard, terminal
//! capabilities, the Rust toolchain, and file watcher backends and produces a
//! pretty-printed [`HealthReport`].

#![warn(missing_docs)]

pub mod checker;
pub mod checks;
pub mod report;

pub use checker::HealthChecker;
pub use report::{HealthCheck, HealthReport, Severity};

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_end_to_end_health_check() {
        let checker = HealthChecker::new();
        let report = checker.check_all();
        println!("{}", report.format_pretty());
        assert!(!report.is_empty());
    }

    #[test]
    fn test_end_to_end_checkhealth_format() {
        let checker = HealthChecker::new();
        let report = checker.check_all();
        let formatted = report.format_checkhealth();
        println!("{}", formatted);
        assert!(formatted.contains("YVIM :checkhealth"));
        assert!(formatted.contains("Overall status"));
    }
}
