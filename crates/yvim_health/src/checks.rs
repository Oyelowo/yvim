//! Individual health check implementations.

use crate::HealthCheck;
use std::process::Command;
use yvim_config::Config;
use yvim_treesitter::{Language, TreeSitterParser};

/// Check if an LSP server binary is available on `$PATH`.
pub fn check_lsp_server(server_name: &str) -> HealthCheck {
    match which(server_name) {
        Some(path) => HealthCheck::ok(
            format!("LSP: {}", server_name),
            format!("found at {}", path),
        ),
        None => HealthCheck::error(
            format!("LSP: {}", server_name),
            format!("{} not found on PATH", server_name),
            format!("install {} and ensure it is on your PATH", server_name),
        ),
    }
}

/// Check all LSP server binaries configured in a [`Config`].
pub fn check_lsp_servers_from_config(config: &Config) -> Vec<HealthCheck> {
    config
        .lsp_servers
        .iter()
        .filter(|server| server.enabled)
        .filter_map(|server| server.cmd.first())
        .map(|binary| check_lsp_server(binary))
        .collect()
}

/// Check tree-sitter parser availability for each supported language.
pub fn check_treesitter_parsers() -> HealthCheck {
    let languages = [
        Language::Rust,
        Language::Python,
        Language::JavaScript,
        Language::TypeScript,
        Language::C,
        Language::Cpp,
        Language::Go,
    ];

    let mut available = Vec::new();
    let mut missing = Vec::new();

    for language in languages {
        let parser = TreeSitterParser::new(language);
        let name = format!("{:?}", language);
        if parser.is_available() {
            available.push(name);
        } else {
            missing.push(name);
        }
    }

    if missing.is_empty() {
        HealthCheck::ok(
            "Tree-sitter",
            format!("all parsers available: {}", available.join(", ")),
        )
    } else if available.is_empty() {
        HealthCheck::error(
            "Tree-sitter",
            "no tree-sitter parsers are available",
            "ensure the yvim_treesitter crate is built with grammar support",
        )
    } else {
        HealthCheck::warn(
            "Tree-sitter",
            format!(
                "available: {}; missing: {}",
                available.join(", "),
                missing.join(", ")
            ),
            "install or enable grammars for the missing languages",
        )
    }
}

/// Check if the git executable is available.
pub fn check_git() -> HealthCheck {
    match which("git") {
        Some(path) => {
            let version = Command::new(&path)
                .args(["--version"])
                .output()
                .ok()
                .and_then(|o| String::from_utf8(o.stdout).ok())
                .map(|s| s.trim().to_string())
                .unwrap_or_default();
            HealthCheck::ok("Git", version)
        }
        None => HealthCheck::error(
            "Git",
            "git executable not found on PATH",
            "install git to use version-control features",
        ),
    }
}

/// Check clipboard support and report the detected provider.
pub fn check_clipboard() -> HealthCheck {
    let provider = detect_clipboard_provider();

    match provider {
        Some(name) => HealthCheck::ok("Clipboard", format!("{} provider available", name)),
        None => HealthCheck::warn(
            "Clipboard",
            "no clipboard provider found",
            "install xclip or wl-clipboard on Linux",
        ),
    }
}

fn detect_clipboard_provider() -> Option<&'static str> {
    #[cfg(target_os = "macos")]
    {
        if which("pbcopy").is_some() && which("pbpaste").is_some() {
            return Some("pbcopy/pbpaste");
        }
    }
    #[cfg(target_os = "linux")]
    {
        if which("wl-copy").is_some() && which("wl-paste").is_some() {
            return Some("wl-clipboard");
        }
        if which("xclip").is_some() {
            return Some("xclip");
        }
        if which("xsel").is_some() {
            return Some("xsel");
        }
    }
    #[cfg(target_os = "windows")]
    {
        return Some("Windows clipboard");
    }
    None
}

/// Check terminal capabilities from environment variables.
pub fn check_terminal() -> HealthCheck {
    let term = std::env::var("TERM").unwrap_or_default();
    let colorterm = std::env::var("COLORTERM").unwrap_or_default();
    check_terminal_with(&term, &colorterm)
}

/// Core terminal-capability check; testable without mutating global env.
pub(crate) fn check_terminal_with(term: &str, colorterm: &str) -> HealthCheck {
    let known_term = term.starts_with("xterm")
        || term.starts_with("screen")
        || term.starts_with("tmux")
        || term.starts_with("alacritty")
        || term.starts_with("kitty")
        || term.starts_with("wezterm")
        || term.starts_with("foot")
        || term.starts_with("ghostty");

    let known_colorterm = matches!(colorterm.to_lowercase().as_str(), "truecolor" | "24bit");

    if term == "dumb" {
        HealthCheck::warn(
            "Terminal",
            format!("dumb terminal: TERM={}", term),
            "set TERM to a capable terminal emulator (e.g. xterm-256color)",
        )
    } else if known_term || known_colorterm {
        HealthCheck::ok(
            "Terminal",
            format!("TERM={}, COLORTERM={}", term, colorterm),
        )
    } else {
        HealthCheck::warn(
            "Terminal",
            format!("unknown terminal: TERM={}", term),
            "use a modern terminal emulator for best experience",
        )
    }
}

/// Check that the Rust toolchain (`rustc` and `cargo`) is available.
pub fn check_rust_toolchain() -> HealthCheck {
    let rustc_version = command_version("rustc", &["--version"]);
    let cargo_version = command_version("cargo", &["--version"]);

    match (rustc_version, cargo_version) {
        (Some(rustc), Some(cargo)) => {
            HealthCheck::ok("Rust toolchain", format!("{}, {}", rustc, cargo))
        }
        (Some(rustc), None) => HealthCheck::warn(
            "Rust toolchain",
            format!("{} found, but cargo is missing", rustc),
            "install cargo to build plugins or run tasks",
        ),
        (None, Some(cargo)) => HealthCheck::warn(
            "Rust toolchain",
            format!("{} found, but rustc is missing", cargo),
            "install rustc to compile Rust plugins",
        ),
        (None, None) => HealthCheck::error(
            "Rust toolchain",
            "rustc and cargo not found on PATH",
            "install Rust from https://rustup.rs",
        ),
    }
}

/// Check that a file watcher backend can be initialized.
pub fn check_file_watcher() -> HealthCheck {
    match notify::recommended_watcher(|_: notify::Result<notify::Event>| {}) {
        Ok(_) => HealthCheck::ok(
            "File watcher",
            "notify file watcher backend initialized successfully",
        ),
        Err(err) => HealthCheck::error(
            "File watcher",
            format!("failed to initialize file watcher: {}", err),
            "ensure your platform supports inotify/FSEvents/kqueue file watching",
        ),
    }
}

/// Run `command` with `args` and return its trimmed stdout if it succeeds.
fn command_version(command: &str, args: &[&str]) -> Option<String> {
    which(command).and_then(|path| {
        Command::new(&path)
            .args(args)
            .output()
            .ok()
            .and_then(|o| String::from_utf8(o.stdout).ok())
            .map(|s| s.trim().to_string())
            .filter(|s| !s.is_empty())
    })
}

/// Locate an executable on `$PATH`.
fn which(name: &str) -> Option<String> {
    if name.is_empty() {
        return None;
    }

    // If the name already contains a path separator, treat it as a relative or
    // absolute path and check it directly, matching the behavior of standard
    // `which` utilities.
    if name.contains(std::path::is_separator) {
        let candidate = std::path::Path::new(name);
        #[cfg(target_os = "windows")]
        let candidate = candidate.with_extension("exe");
        return is_executable(candidate).then(|| candidate.display().to_string());
    }

    let path_var = std::env::var("PATH").unwrap_or_default();
    let separator = if cfg!(target_os = "windows") {
        ";"
    } else {
        ":"
    };

    for dir in path_var.split(separator) {
        let candidate = std::path::Path::new(dir).join(name);
        #[cfg(target_os = "windows")]
        let candidate = candidate.with_extension("exe");

        if is_executable(&candidate) {
            return Some(candidate.display().to_string());
        }
    }

    // Fallback to common system directories so health checks still work when
    // the test runner is launched with a restricted PATH.
    #[cfg(unix)]
    {
        for dir in ["/bin", "/usr/bin", "/usr/local/bin", "/sbin", "/usr/sbin"] {
            let candidate = std::path::Path::new(dir).join(name);
            if is_executable(&candidate) {
                return Some(candidate.display().to_string());
            }
        }
    }

    None
}

/// Return `true` if `path` is a regular file that can be executed.
#[cfg(unix)]
fn is_executable(path: &std::path::Path) -> bool {
    use std::os::unix::fs::PermissionsExt;
    path.is_file()
        && path
            .metadata()
            .map(|m| m.permissions().mode() & 0o111 != 0)
            .unwrap_or(false)
}

#[cfg(not(unix))]
fn is_executable(path: &std::path::Path) -> bool {
    path.is_file()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Severity;

    #[test]
    fn test_check_git() {
        let result = check_git();
        // git should be available in most CI/dev environments
        assert!(!result.name.is_empty());
    }

    #[test]
    fn test_check_terminal() {
        let result = check_terminal();
        assert_eq!(result.name, "Terminal");
        // Should at least return Ok or Warning
        assert!(result.severity == Severity::Ok || result.severity == Severity::Warning);
    }

    #[test]
    fn test_check_clipboard() {
        let result = check_clipboard();
        assert_eq!(result.name, "Clipboard");
    }

    #[test]
    fn test_check_treesitter() {
        let result = check_treesitter_parsers();
        assert_eq!(result.name, "Tree-sitter");
        // The stub parser always reports languages as available.
        assert_eq!(result.severity, Severity::Ok);
    }

    #[test]
    fn test_check_lsp_missing() {
        let result = check_lsp_server("this_binary_does_not_exist_12345");
        assert_eq!(result.severity, Severity::Error);
        assert!(result.suggestion.is_some());
    }

    #[test]
    fn test_check_lsp_found() {
        // `sh` exists on Unix; on Windows the lookup checks for .exe.
        let result = check_lsp_server("sh");
        assert_eq!(result.name, "LSP: sh");
        #[cfg(not(target_os = "windows"))]
        assert_eq!(result.severity, Severity::Ok);
    }

    #[test]
    fn test_check_lsp_servers_from_config() {
        let mut config = Config::new();
        config.lsp_servers.push(yvim_config::LspServerConfig {
            name: "rust-analyzer".into(),
            cmd: vec!["rust-analyzer".into()],
            filetypes: vec!["rust".into()],
            root_markers: vec!["Cargo.toml".into()],
            settings: std::collections::HashMap::new(),
            enabled: true,
        });

        let checks = check_lsp_servers_from_config(&config);
        assert_eq!(checks.len(), 1);
        assert_eq!(checks[0].name, "LSP: rust-analyzer");
    }

    #[test]
    fn test_check_lsp_servers_from_config_skips_disabled() {
        let mut config = Config::new();
        config.lsp_servers.push(yvim_config::LspServerConfig {
            name: "disabled-server".into(),
            cmd: vec!["disabled-server-binary".into()],
            filetypes: vec!["txt".into()],
            root_markers: vec![],
            settings: std::collections::HashMap::new(),
            enabled: false,
        });

        let checks = check_lsp_servers_from_config(&config);
        assert!(checks.is_empty());
    }

    #[test]
    fn test_check_lsp_servers_from_config_skips_empty_cmd() {
        let mut config = Config::new();
        config.lsp_servers.push(yvim_config::LspServerConfig {
            name: "empty-cmd".into(),
            cmd: vec![],
            filetypes: vec!["txt".into()],
            root_markers: vec![],
            settings: std::collections::HashMap::new(),
            enabled: true,
        });

        let checks = check_lsp_servers_from_config(&config);
        assert!(checks.is_empty());
    }

    #[test]
    fn test_check_rust_toolchain() {
        let result = check_rust_toolchain();
        assert_eq!(result.name, "Rust toolchain");
        // In a Rust project test environment rustc/cargo should be present.
        assert_eq!(result.severity, Severity::Ok);
    }

    #[test]
    fn test_check_file_watcher() {
        let result = check_file_watcher();
        assert_eq!(result.name, "File watcher");
        // File watching should be available on macOS/Linux/Windows.
        assert_eq!(result.severity, Severity::Ok);
    }

    #[test]
    fn test_which_finds_common_binaries() {
        // These should exist on most Unix systems
        #[cfg(not(target_os = "windows"))]
        {
            assert!(which("sh").is_some());
            assert!(which("cat").is_some());
        }
        assert!(which("this_should_not_exist_12345").is_none());
    }

    #[test]
    fn test_which_empty_name() {
        assert!(which("").is_none());
    }

    #[test]
    fn test_which_empty_path() {
        let original = std::env::var("PATH").unwrap_or_default();
        unsafe {
            std::env::set_var("PATH", "");
        }
        // An empty PATH must not resolve a name that does not exist on the
        // fallback system directories.
        assert!(which("definitely_not_a_real_command_12345").is_none());
        unsafe {
            std::env::set_var("PATH", original);
        }
    }

    #[test]
    #[cfg(unix)]
    fn test_which_ignores_non_executable_file() {
        use std::os::unix::fs::PermissionsExt;

        let tmp = tempfile::tempdir().unwrap();
        let name = "not_really_an_executable";
        let path = tmp.path().join(name);
        std::fs::write(&path, "#!/bin/sh\necho no").unwrap();
        std::fs::set_permissions(&path, std::fs::Permissions::from_mode(0o644)).unwrap();

        // Prepend our temp directory to PATH so the lookup finds the file.
        let original = std::env::var("PATH").unwrap_or_default();
        unsafe {
            std::env::set_var("PATH", format!("{}:{}", tmp.path().display(), original));
        }

        assert!(which(name).is_none());

        // Restore PATH.
        unsafe {
            std::env::set_var("PATH", original);
        }
    }

    #[test]
    #[cfg(unix)]
    fn test_which_finds_executable_in_custom_path() {
        use std::os::unix::fs::PermissionsExt;

        let tmp = tempfile::tempdir().unwrap();
        let name = "my_test_binary";
        let path = tmp.path().join(name);
        std::fs::write(&path, "#!/bin/sh\necho yes").unwrap();
        std::fs::set_permissions(&path, std::fs::Permissions::from_mode(0o755)).unwrap();

        let original = std::env::var("PATH").unwrap_or_default();
        unsafe {
            std::env::set_var("PATH", format!("{}:{}", tmp.path().display(), original));
        }

        let found = which(name).expect("should find executable in custom PATH");
        assert!(found.contains(tmp.path().to_str().unwrap()));

        unsafe {
            std::env::set_var("PATH", original);
        }
    }

    #[test]
    #[cfg(unix)]
    fn test_which_respects_path_separator() {
        use std::os::unix::fs::PermissionsExt;

        let tmp = tempfile::tempdir().unwrap();
        let path = tmp.path().join("direct_executable");
        std::fs::write(&path, "#!/bin/sh\necho yes").unwrap();
        std::fs::set_permissions(&path, std::fs::Permissions::from_mode(0o755)).unwrap();

        let relative = format!("{}/direct_executable", tmp.path().display());
        let found = which(&relative).expect("should resolve relative path directly");
        assert_eq!(found, relative);

        assert!(which("/nonexistent/path/direct_executable").is_none());
    }

    #[test]
    fn test_check_terminal_known() {
        // xterm-256color should always be considered OK.
        let result = check_terminal_with("xterm-256color", "");
        assert_eq!(result.severity, Severity::Ok);
    }

    #[test]
    fn test_check_terminal_dumb() {
        let result = check_terminal_with("dumb", "");
        assert_eq!(result.severity, Severity::Warning);
    }

    #[test]
    fn test_check_terminal_truecolor() {
        let result = check_terminal_with("unknown", "truecolor");
        assert_eq!(result.severity, Severity::Ok);
    }

    #[test]
    fn test_check_terminal_truecolor_case_insensitive() {
        let result = check_terminal_with("unknown", "TRUECOLOR");
        assert_eq!(result.severity, Severity::Ok);
        let result = check_terminal_with("unknown", "TrueColor");
        assert_eq!(result.severity, Severity::Ok);
    }

    #[test]
    fn test_check_terminal_empty_term_with_truecolor() {
        let result = check_terminal_with("", "truecolor");
        assert_eq!(result.severity, Severity::Ok);
    }

    #[test]
    fn test_check_terminal_unknown() {
        let result = check_terminal_with("vt100", "");
        assert_eq!(result.severity, Severity::Warning);
    }

    #[test]
    fn test_command_version_missing_command() {
        assert!(command_version("definitely_not_a_real_command_12345", &["--version"]).is_none());
    }

    #[test]
    fn test_command_version_existing_command() {
        let version = command_version("rustc", &["--version"]);
        assert!(version.is_some());
        let version = version.unwrap();
        assert!(!version.is_empty());
        assert!(version.starts_with("rustc"));
    }

    #[test]
    fn test_detect_clipboard_provider_returns_some_on_macos() {
        #[cfg(target_os = "macos")]
        {
            // pbcopy/pbpaste are part of macOS.
            let provider = detect_clipboard_provider();
            assert_eq!(provider, Some("pbcopy/pbpaste"));
        }
    }

    #[test]
    fn quickcheck_which_arbitrary_missing_name() {
        fn prop(name: String) -> quickcheck::TestResult {
            // Filter out names that might accidentally exist on PATH.
            if name.is_empty() || name.contains('/') || name.contains('\\') {
                return quickcheck::TestResult::discard();
            }
            // Very long random names are extremely unlikely to exist.
            if name.len() < 20 {
                return quickcheck::TestResult::discard();
            }
            quickcheck::TestResult::from_bool(which(&name).is_none())
        }
        quickcheck::quickcheck(prop as fn(String) -> quickcheck::TestResult);
    }

    #[test]
    fn quickcheck_check_terminal_with_unknown_term_warns() {
        fn prop(term: String, colorterm: String) -> bool {
            let known = term.starts_with("xterm")
                || term.starts_with("screen")
                || term.starts_with("tmux")
                || term.starts_with("alacritty")
                || term.starts_with("kitty")
                || term.starts_with("wezterm")
                || term.starts_with("foot")
                || term.starts_with("ghostty")
                || term.eq_ignore_ascii_case("dumb")
                || colorterm.eq_ignore_ascii_case("truecolor")
                || colorterm.eq_ignore_ascii_case("24bit");
            let result = check_terminal_with(&term, &colorterm);
            if known {
                true
            } else {
                result.severity == Severity::Warning
            }
        }
        quickcheck::quickcheck(prop as fn(String, String) -> bool);
    }
}
