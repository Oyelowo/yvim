//! Health checker that orchestrates all diagnostic checks.

use crate::{HealthCheck, HealthReport, checks};
use std::fmt;
use std::sync::{Arc, Mutex};
use tracing::{info, instrument};

/// A registered health-check callback.
type CheckFn = Box<dyn Fn() -> HealthCheck + Send + Sync>;

/// Configurable health checker.
pub struct HealthChecker {
    callbacks: Vec<(String, CheckFn)>,
    lsp_servers: Arc<Mutex<Vec<String>>>,
}

impl fmt::Debug for HealthChecker {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("HealthChecker")
            .field(
                "callbacks",
                &self.callbacks.iter().map(|(n, _)| n).collect::<Vec<_>>(),
            )
            .field("lsp_servers", &self.lsp_servers)
            .finish()
    }
}

impl HealthChecker {
    /// Create a new checker with default settings and built-in checks registered.
    pub fn new() -> Self {
        let lsp_servers = Arc::new(Mutex::new(vec!["rust-analyzer".into()]));
        let mut checker = Self {
            callbacks: Vec::new(),
            lsp_servers: Arc::clone(&lsp_servers),
        };
        checker.register_defaults(lsp_servers);
        checker
    }

    /// Create a new checker with custom LSP servers to check.
    pub fn with_lsp_servers(servers: Vec<String>) -> Self {
        let lsp_servers = Arc::new(Mutex::new(servers));
        let mut checker = Self {
            callbacks: Vec::new(),
            lsp_servers: Arc::clone(&lsp_servers),
        };
        checker.register_defaults(lsp_servers);
        checker
    }

    /// Create a checker seeded from a [`yvim_config::Config`].
    ///
    /// LSP checks are derived from the configured, enabled servers in `config`
    /// instead of the default `rust-analyzer` entry.
    pub fn from_config(config: &yvim_config::Config) -> Self {
        let servers: Vec<String> = config
            .lsp_servers
            .iter()
            .filter(|s| s.enabled)
            .filter_map(|s| s.cmd.first().cloned())
            .collect();
        let lsp_servers = Arc::new(Mutex::new(servers));
        let mut checker = Self {
            callbacks: Vec::new(),
            lsp_servers: Arc::clone(&lsp_servers),
        };
        checker.register_defaults(lsp_servers);
        checker
    }

    /// Register a custom health check callback.
    ///
    /// The `name` is used to identify the check in reports and by
    /// [`HealthChecker::check_one`]. Duplicate names are allowed and will all
    /// run when [`HealthChecker::check_all`] is invoked.
    pub fn register(
        &mut self,
        name: impl Into<String>,
        check_fn: impl Fn() -> HealthCheck + Send + Sync + 'static,
    ) {
        self.callbacks.push((name.into(), Box::new(check_fn)));
    }

    /// Run all registered health checks and return an aggregated report.
    #[instrument]
    pub fn check_all(&self) -> HealthReport {
        let mut report = HealthReport::new();
        info!("running health checks");

        for (name, callback) in &self.callbacks {
            info!("running health check: {}", name);
            report.add(callback());
        }

        report
    }

    /// Run a single registered check by name.
    ///
    /// Returns `None` if no check with the given name is registered.
    pub fn check_one(&self, name: &str) -> Option<HealthCheck> {
        self.callbacks
            .iter()
            .find(|(n, _)| n == name)
            .map(|(_, callback)| callback())
    }

    /// Set the LSP servers to check.
    pub fn set_lsp_servers(&mut self, servers: Vec<String>) {
        if let Ok(mut guard) = self.lsp_servers.lock() {
            *guard = servers;
        }
    }

    /// Add an LSP server to the check list.
    pub fn add_lsp_server(&mut self, server: impl Into<String>) {
        if let Ok(mut guard) = self.lsp_servers.lock() {
            guard.push(server.into());
        }
    }

    fn register_defaults(&mut self, lsp_servers: Arc<Mutex<Vec<String>>>) {
        self.register("rust_toolchain", checks::check_rust_toolchain);
        self.register("git", checks::check_git);
        self.register("clipboard", checks::check_clipboard);

        let lsp_servers_for_check = Arc::clone(&lsp_servers);
        self.register("lsp", move || {
            let servers = lsp_servers_for_check
                .lock()
                .unwrap_or_else(|e| e.into_inner());
            let mut report = HealthReport::new();
            for server in servers.iter() {
                report.add(checks::check_lsp_server(server));
            }
            // Aggregate all LSP checks into a single HealthCheck so the
            // callback signature stays consistent.
            aggregate_lsp_check(report)
        });

        self.register("treesitter", checks::check_treesitter_parsers);
        self.register("terminal", checks::check_terminal);
        self.register("file_watcher", checks::check_file_watcher);
    }
}

impl Default for HealthChecker {
    fn default() -> Self {
        Self::new()
    }
}

fn aggregate_lsp_check(report: HealthReport) -> HealthCheck {
    if report.is_empty() {
        return HealthCheck::warn(
            "LSP",
            "no LSP servers configured",
            "add language servers to your configuration",
        );
    }

    let errors: Vec<_> = report.errors();
    let warnings: Vec<_> = report.warnings();

    if !errors.is_empty() {
        HealthCheck::error(
            "LSP",
            format!(
                "{} of {} configured server(s) missing",
                errors.len(),
                report.len()
            ),
            "install the missing language servers and ensure they are on PATH",
        )
    } else if !warnings.is_empty() {
        HealthCheck::warn(
            "LSP",
            format!("{} warning(s) among configured servers", warnings.len()),
            "review individual LSP server checks",
        )
    } else {
        HealthCheck::ok(
            "LSP",
            format!("{} configured server(s) available", report.len()),
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Severity;

    #[test]
    fn test_check_all_runs_checks() {
        let checker = HealthChecker::new();
        let report = checker.check_all();
        assert!(!report.is_empty());
    }

    #[test]
    fn test_register_custom_check() {
        let mut checker = HealthChecker::new();
        checker.register("custom", || HealthCheck::ok("Custom", "works"));
        let report = checker.check_all();
        assert!(report.checks.iter().any(|c| c.name == "Custom"));
    }

    #[test]
    fn test_check_one_valid() {
        let checker = HealthChecker::new();
        assert!(checker.check_one("git").is_some());
        assert!(checker.check_one("terminal").is_some());
    }

    #[test]
    fn test_check_one_invalid() {
        let checker = HealthChecker::new();
        assert!(checker.check_one("nope").is_none());
    }

    #[test]
    fn test_check_one_returns_first_match_for_duplicates() {
        let mut checker = HealthChecker::new();
        checker.register("dup", || HealthCheck::ok("First", "first"));
        checker.register("dup", || HealthCheck::error("Second", "second", "fix"));
        let result = checker.check_one("dup").expect("dup should exist");
        assert_eq!(result.name, "First");
        assert_eq!(result.severity, Severity::Ok);
    }

    #[test]
    fn test_duplicate_names_all_run_in_check_all() {
        let mut checker = HealthChecker::new();
        checker.register("dup", || HealthCheck::ok("A", "a"));
        checker.register("dup", || HealthCheck::ok("B", "b"));
        let report = checker.check_all();
        assert_eq!(report.checks.iter().filter(|c| c.name == "A").count(), 1);
        assert_eq!(report.checks.iter().filter(|c| c.name == "B").count(), 1);
    }

    #[test]
    fn test_custom_lsp_servers() {
        let checker = HealthChecker::with_lsp_servers(vec![
            "clangd".into(),
            "typescript-language-server".into(),
        ]);
        let report = checker.check_all();
        let lsp_check = report
            .checks
            .iter()
            .find(|c| c.name == "LSP")
            .expect("LSP check should exist");
        assert!(lsp_check.message.contains("2 configured"));
    }

    #[test]
    fn test_empty_lsp_servers_warns() {
        let checker = HealthChecker::with_lsp_servers(vec![]);
        let report = checker.check_all();
        let lsp_check = report
            .checks
            .iter()
            .find(|c| c.name == "LSP")
            .expect("LSP check should exist");
        assert_eq!(lsp_check.severity, Severity::Warning);
        assert!(lsp_check.message.contains("no LSP servers configured"));
    }

    #[test]
    fn test_add_lsp_server() {
        let mut checker = HealthChecker::new();
        checker.add_lsp_server("pyright");
        let report = checker.check_all();
        assert!(report.checks.iter().any(|c| c.name == "LSP"));
    }

    #[test]
    fn test_set_lsp_servers_replaces_existing() {
        let mut checker = HealthChecker::new();
        checker.set_lsp_servers(vec!["only-one".into()]);
        let report = checker.check_all();
        let lsp_check = report
            .checks
            .iter()
            .find(|c| c.name == "LSP")
            .expect("LSP check should exist");
        assert!(lsp_check.message.contains("1 configured"));
    }

    #[test]
    fn test_from_config_lsp_servers() {
        use yvim_config::{Config, LspServerConfig};

        let mut config = Config::new();
        config.lsp_servers.push(LspServerConfig {
            name: "rust-analyzer".into(),
            cmd: vec!["rust-analyzer".into()],
            filetypes: vec!["rust".into()],
            root_markers: vec!["Cargo.toml".into()],
            settings: std::collections::HashMap::new(),
            enabled: true,
        });
        config.lsp_servers.push(LspServerConfig {
            name: "disabled".into(),
            cmd: vec!["disabled-binary".into()],
            filetypes: vec![],
            root_markers: vec![],
            settings: std::collections::HashMap::new(),
            enabled: false,
        });

        let checker = HealthChecker::from_config(&config);
        let report = checker.check_all();
        let lsp_check = report
            .checks
            .iter()
            .find(|c| c.name == "LSP")
            .expect("LSP check should exist");
        assert!(lsp_check.message.contains("1 configured"));
    }

    #[test]
    fn test_from_config_no_enabled_servers_warns() {
        use yvim_config::{Config, LspServerConfig};

        let mut config = Config::new();
        config.lsp_servers.push(LspServerConfig {
            name: "disabled".into(),
            cmd: vec!["disabled-binary".into()],
            filetypes: vec![],
            root_markers: vec![],
            settings: std::collections::HashMap::new(),
            enabled: false,
        });

        let checker = HealthChecker::from_config(&config);
        let report = checker.check_all();
        let lsp_check = report
            .checks
            .iter()
            .find(|c| c.name == "LSP")
            .expect("LSP check should exist");
        assert_eq!(lsp_check.severity, Severity::Warning);
    }

    #[test]
    fn test_default_constructors_match() {
        let a = HealthChecker::new();
        let b: HealthChecker = Default::default();
        assert_eq!(a.check_all().len(), b.check_all().len());
    }

    #[test]
    fn test_debug_format() {
        let checker = HealthChecker::new();
        let dbg = format!("{:?}", checker);
        assert!(dbg.contains("HealthChecker"));
        assert!(dbg.contains("rust_toolchain") || dbg.contains("lsp"));
    }

    #[test]
    fn test_aggregate_lsp_check_empty() {
        let report = HealthReport::new();
        let check = aggregate_lsp_check(report);
        assert_eq!(check.name, "LSP");
        assert_eq!(check.severity, Severity::Warning);
        assert!(check.message.contains("no LSP servers configured"));
    }

    #[test]
    fn test_aggregate_lsp_check_all_ok() {
        let mut report = HealthReport::new();
        report.add(HealthCheck::ok("LSP: a", "ok"));
        report.add(HealthCheck::ok("LSP: b", "ok"));
        let check = aggregate_lsp_check(report);
        assert_eq!(check.severity, Severity::Ok);
        assert!(check.message.contains("2 configured"));
    }

    #[test]
    fn test_aggregate_lsp_check_some_errors() {
        let mut report = HealthReport::new();
        report.add(HealthCheck::error("LSP: a", "missing", "fix"));
        report.add(HealthCheck::ok("LSP: b", "ok"));
        let check = aggregate_lsp_check(report);
        assert_eq!(check.severity, Severity::Error);
        assert!(check.message.contains("1 of 2"));
    }

    #[test]
    fn test_aggregate_lsp_check_warnings_only() {
        let mut report = HealthReport::new();
        report.add(HealthCheck::warn("LSP: a", "warn", "fix"));
        let check = aggregate_lsp_check(report);
        assert_eq!(check.severity, Severity::Warning);
        assert!(check.message.contains("1 warning"));
    }
}
