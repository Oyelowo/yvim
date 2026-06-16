//! Health report types and formatting.

use std::fmt;

/// Severity level for a health check.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Severity {
    /// Everything is fine.
    Ok,
    /// Something may be suboptimal but functional.
    Warning,
    /// Something is broken or missing.
    Error,
}

impl Severity {
    /// Return the severity as a colored string (for terminal output).
    pub fn colored(&self) -> &'static str {
        match self {
            Severity::Ok => "\x1b[32mOK\x1b[0m",        // green
            Severity::Warning => "\x1b[33mWARN\x1b[0m", // yellow
            Severity::Error => "\x1b[31mERROR\x1b[0m",  // red
        }
    }

    /// Return the severity as a plain uppercase string.
    pub fn as_str(&self) -> &'static str {
        match self {
            Severity::Ok => "OK",
            Severity::Warning => "WARN",
            Severity::Error => "ERROR",
        }
    }

    /// Return true if this severity is at least as severe as `other`.
    pub fn is_at_least(&self, other: Severity) -> bool {
        let rank = |s: &Severity| match s {
            Severity::Ok => 0,
            Severity::Warning => 1,
            Severity::Error => 2,
        };
        rank(self) >= rank(&other)
    }
}

impl fmt::Display for Severity {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.as_str())
    }
}

/// Result of a single health check.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct HealthCheck {
    /// Name of the check.
    pub name: String,
    /// Severity of the result.
    pub severity: Severity,
    /// Human-readable message.
    pub message: String,
    /// Optional suggestion for fixing issues.
    pub suggestion: Option<String>,
}

impl HealthCheck {
    /// Create a successful check.
    pub fn ok(name: impl Into<String>, message: impl Into<String>) -> Self {
        Self {
            name: name.into(),
            severity: Severity::Ok,
            message: message.into(),
            suggestion: None,
        }
    }

    /// Create a warning check.
    pub fn warn(
        name: impl Into<String>,
        message: impl Into<String>,
        suggestion: impl Into<String>,
    ) -> Self {
        Self {
            name: name.into(),
            severity: Severity::Warning,
            message: message.into(),
            suggestion: Some(suggestion.into()),
        }
    }

    /// Create an error check.
    pub fn error(
        name: impl Into<String>,
        message: impl Into<String>,
        suggestion: impl Into<String>,
    ) -> Self {
        Self {
            name: name.into(),
            severity: Severity::Error,
            message: message.into(),
            suggestion: Some(suggestion.into()),
        }
    }
}

/// Aggregated health report from multiple checks.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct HealthReport {
    /// Individual check results.
    pub checks: Vec<HealthCheck>,
}

impl HealthReport {
    /// Create a new empty report.
    pub fn new() -> Self {
        Self { checks: Vec::new() }
    }

    /// Add a check to the report.
    pub fn add(&mut self, check: HealthCheck) {
        self.checks.push(check);
    }

    /// Return the overall severity (worst of all checks).
    pub fn overall(&self) -> Severity {
        let mut worst = Severity::Ok;
        for check in &self.checks {
            if check.severity.is_at_least(Severity::Error) {
                return Severity::Error;
            }
            if check.severity.is_at_least(Severity::Warning) {
                worst = Severity::Warning;
            }
        }
        worst
    }

    /// Return only checks with errors.
    pub fn errors(&self) -> Vec<&HealthCheck> {
        self.checks
            .iter()
            .filter(|c| c.severity == Severity::Error)
            .collect()
    }

    /// Return only checks with warnings.
    pub fn warnings(&self) -> Vec<&HealthCheck> {
        self.checks
            .iter()
            .filter(|c| c.severity == Severity::Warning)
            .collect()
    }

    /// Return the number of checks.
    pub fn len(&self) -> usize {
        self.checks.len()
    }

    /// Check if there are no checks.
    pub fn is_empty(&self) -> bool {
        self.checks.is_empty()
    }

    /// Pretty-print the report.
    pub fn format_pretty(&self) -> String {
        let mut lines = Vec::new();
        lines.push(
            "==============================================================================="
                .to_string(),
        );
        lines.push("  YVIM Health Report".to_string());
        lines.push(format!("  Overall: {}\n", self.overall().colored()));

        for check in &self.checks {
            lines.push(format!(
                "  {:.<30} {}",
                check.name,
                check.severity.colored()
            ));
            lines.push(format!("    {}", check.message));
            if let Some(suggestion) = &check.suggestion {
                lines.push(format!("    Suggestion: {}", suggestion));
            }
            lines.push(String::new());
        }

        lines.push(
            "==============================================================================="
                .to_string(),
        );
        lines.join("\n")
    }

    /// Format the report in a Neovim `:checkhealth`-style layout.
    ///
    /// Each check becomes its own section with a header, status line, message,
    /// and optional recommendation. This is suitable for display in an editor
    /// health-check buffer.
    pub fn format_checkhealth(&self) -> String {
        let mut lines = Vec::new();
        lines.push("─".repeat(78));
        lines.push("YVIM :checkhealth".to_string());
        lines.push(format!("Overall status: {}", self.overall()));
        lines.push(String::new());

        for check in &self.checks {
            lines.push(format!("## {} check", check.name));
            lines.push(format!("  - OK?: {}", check.severity.as_str()));
            lines.push(format!("    - {}", check.message));
            if let Some(suggestion) = &check.suggestion {
                lines.push(format!("    - Advice: {}", suggestion));
            }
            lines.push(String::new());
        }

        lines.push("─".repeat(78));
        lines.join("\n")
    }
}

impl Default for HealthReport {
    fn default() -> Self {
        Self::new()
    }
}

impl fmt::Display for HealthReport {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.format_pretty())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_severity_ordering() {
        assert!(!Severity::Ok.is_at_least(Severity::Warning));
        assert!(Severity::Warning.is_at_least(Severity::Ok));
        assert!(Severity::Error.is_at_least(Severity::Warning));
        assert!(Severity::Error.is_at_least(Severity::Error));
    }

    #[test]
    fn test_severity_display_and_colored() {
        assert_eq!(Severity::Ok.as_str(), "OK");
        assert_eq!(Severity::Warning.as_str(), "WARN");
        assert_eq!(Severity::Error.as_str(), "ERROR");
        assert_eq!(format!("{}", Severity::Ok), "OK");
        assert_eq!(format!("{}", Severity::Warning), "WARN");
        assert_eq!(format!("{}", Severity::Error), "ERROR");
        assert!(Severity::Ok.colored().contains("OK"));
        assert!(Severity::Warning.colored().contains("WARN"));
        assert!(Severity::Error.colored().contains("ERROR"));
    }

    #[test]
    fn test_health_check_constructors() {
        let ok = HealthCheck::ok("Name", "msg");
        assert_eq!(ok.name, "Name");
        assert_eq!(ok.message, "msg");
        assert_eq!(ok.severity, Severity::Ok);
        assert_eq!(ok.suggestion, None);

        let warn = HealthCheck::warn("Name", "msg", "suggestion");
        assert_eq!(warn.severity, Severity::Warning);
        assert_eq!(warn.suggestion, Some("suggestion".into()));

        let err = HealthCheck::error("Name", "msg", "suggestion");
        assert_eq!(err.severity, Severity::Error);
        assert_eq!(err.suggestion, Some("suggestion".into()));
    }

    #[test]
    fn test_report_overall() {
        let mut report = HealthReport::new();
        assert_eq!(report.overall(), Severity::Ok);

        report.add(HealthCheck::ok("a", "fine"));
        assert_eq!(report.overall(), Severity::Ok);

        report.add(HealthCheck::warn("b", "meh", "fix it"));
        assert_eq!(report.overall(), Severity::Warning);

        report.add(HealthCheck::error("c", "bad", "fix now"));
        assert_eq!(report.overall(), Severity::Error);
    }

    #[test]
    fn test_report_filters() {
        let mut report = HealthReport::new();
        report.add(HealthCheck::ok("a", "fine"));
        report.add(HealthCheck::warn("b", "meh", "fix"));
        report.add(HealthCheck::error("c", "bad", "fix"));

        assert_eq!(report.errors().len(), 1);
        assert_eq!(report.warnings().len(), 1);
        assert_eq!(report.len(), 3);
    }

    #[test]
    fn test_empty_report() {
        let report = HealthReport::new();
        assert!(report.is_empty());
        assert_eq!(report.len(), 0);
        assert_eq!(report.overall(), Severity::Ok);
        assert!(report.errors().is_empty());
        assert!(report.warnings().is_empty());
        let pretty = report.format_pretty();
        assert!(pretty.contains("YVIM Health Report"));
        assert!(pretty.contains("Overall:"));
        assert!(pretty.contains("OK"));
        let checkhealth = report.format_checkhealth();
        assert!(checkhealth.contains("YVIM :checkhealth"));
        assert!(checkhealth.contains("Overall status: OK"));
    }

    #[test]
    fn test_pretty_format_includes_checks() {
        let mut report = HealthReport::new();
        report.add(HealthCheck::ok("lsp", "running"));
        let pretty = report.format_pretty();
        assert!(pretty.contains("lsp"));
        assert!(pretty.contains("OK"));
    }

    #[test]
    fn test_pretty_format_suggestion() {
        let mut report = HealthReport::new();
        report.add(HealthCheck::warn("X", "problem", "do this"));
        let pretty = report.format_pretty();
        assert!(pretty.contains("problem"));
        assert!(pretty.contains("Suggestion: do this"));
    }

    #[test]
    fn test_checkhealth_format_structure() {
        let mut report = HealthReport::new();
        report.add(HealthCheck::ok("Git", "git version 2.0"));
        report.add(HealthCheck::warn(
            "Clipboard",
            "no provider",
            "install xclip",
        ));

        let formatted = report.format_checkhealth();
        assert!(formatted.contains("YVIM :checkhealth"));
        assert!(formatted.contains("## Git check"));
        assert!(formatted.contains("## Clipboard check"));
        assert!(formatted.contains("OK"));
        assert!(formatted.contains("WARN"));
        assert!(formatted.contains("Advice: install xclip"));
        assert!(formatted.contains("Overall status: WARN"));
    }

    #[test]
    fn test_checkhealth_includes_error_status() {
        let mut report = HealthReport::new();
        report.add(HealthCheck::error("LSP", "missing", "install it"));

        let formatted = report.format_checkhealth();
        assert!(formatted.contains("ERROR"));
        assert!(formatted.contains("Overall status: ERROR"));
    }

    #[test]
    fn test_report_display_uses_pretty() {
        let mut report = HealthReport::new();
        report.add(HealthCheck::ok("Git", "works"));
        let display = format!("{}", report);
        assert_eq!(display, report.format_pretty());
    }

    #[test]
    fn test_default_impls() {
        let report: HealthReport = Default::default();
        assert!(report.checks.is_empty());
    }

    #[test]
    fn test_overall_error_wins_over_warning() {
        let mut report = HealthReport::new();
        report.add(HealthCheck::warn("w", "w", "w"));
        report.add(HealthCheck::error("e", "e", "e"));
        report.add(HealthCheck::ok("o", "o"));
        assert_eq!(report.overall(), Severity::Error);
    }

    #[test]
    fn test_severity_reflexivity_and_antisymmetry() {
        assert!(Severity::Ok.is_at_least(Severity::Ok));
        assert!(Severity::Warning.is_at_least(Severity::Warning));
        assert!(Severity::Error.is_at_least(Severity::Error));
        assert!(!Severity::Ok.is_at_least(Severity::Error));
        assert!(!Severity::Warning.is_at_least(Severity::Error));
    }

    #[test]
    fn quickcheck_severity_ordering_transitive() {
        fn prop(a: u8, b: u8, c: u8) -> bool {
            let sev = |n: u8| match n % 3 {
                0 => Severity::Ok,
                1 => Severity::Warning,
                _ => Severity::Error,
            };
            let sa = sev(a);
            let sb = sev(b);
            let sc = sev(c);
            // Transitivity: if a >= b and b >= c then a >= c
            !(sa.is_at_least(sb) && sb.is_at_least(sc)) || sa.is_at_least(sc)
        }
        quickcheck::quickcheck(prop as fn(u8, u8, u8) -> bool);
    }

    #[test]
    fn quickcheck_overall_matches_manual_severity() {
        fn prop(severities: Vec<u8>) -> bool {
            let mut report = HealthReport::new();
            let mut expected = Severity::Ok;
            for s in severities {
                let sev = match s % 3 {
                    0 => Severity::Ok,
                    1 => Severity::Warning,
                    _ => Severity::Error,
                };
                report.add(HealthCheck {
                    name: "q".into(),
                    severity: sev,
                    message: "m".into(),
                    suggestion: None,
                });
                if sev == Severity::Error {
                    expected = Severity::Error;
                } else if sev == Severity::Warning && expected != Severity::Error {
                    expected = Severity::Warning;
                }
            }
            report.overall() == expected
        }
        quickcheck::quickcheck(prop as fn(Vec<u8>) -> bool);
    }

    #[test]
    fn quickcheck_format_pretty_contains_all_checks() {
        fn prop(counts: (u8, u8, u8)) -> bool {
            let mut report = HealthReport::new();
            report.add(HealthCheck::ok("ok-check", "ok"));
            report.add(HealthCheck::warn("warn-check", "warn", "fix"));
            report.add(HealthCheck::error("error-check", "error", "fix"));
            let pretty = report.format_pretty();
            pretty.contains("ok-check")
                && pretty.contains("warn-check")
                && pretty.contains("error-check")
                && pretty.contains("OK")
                && pretty.contains("WARN")
                && pretty.contains("ERROR")
                // Ignores unused counts to keep the property stable.
                && { let _ = counts; true }
        }
        quickcheck::quickcheck(prop as fn((u8, u8, u8)) -> bool);
    }
}
