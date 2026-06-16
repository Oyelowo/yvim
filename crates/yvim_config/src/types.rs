//! Core configuration data types.

use std::collections::HashMap;
use std::path::PathBuf;

/// Editor configuration.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Config {
    /// Editor options (`vim.opt.*`).
    pub options: EditorOptions,
    /// Keymaps (`vim.keymap.set`).
    pub keymaps: Vec<KeymapConfig>,
    /// Active colorscheme name.
    pub colorscheme: String,
    /// Plugin declarations.
    pub plugins: Vec<PluginConfig>,
    /// LSP server configurations.
    pub lsp_servers: Vec<LspServerConfig>,
    /// Auto-command declarations.
    pub auto_commands: Vec<AutoCommandConfig>,
    /// Arbitrary user settings.
    pub user_settings: HashMap<String, ConfigValue>,
}

impl Default for Config {
    fn default() -> Self {
        Self::new()
    }
}

impl Config {
    /// Create a new configuration with all defaults.
    pub fn new() -> Self {
        Self {
            options: EditorOptions::default(),
            keymaps: Vec::new(),
            colorscheme: "default".to_string(),
            plugins: Vec::new(),
            lsp_servers: Vec::new(),
            auto_commands: Vec::new(),
            user_settings: HashMap::new(),
        }
    }
}

/// A dynamically-typed user setting value.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ConfigValue {
    /// Boolean value.
    Bool(bool),
    /// Integer value.
    Int(i64),
    /// String value.
    String(String),
    /// List value.
    List(Vec<ConfigValue>),
    /// Table value.
    Table(HashMap<String, ConfigValue>),
}

/// Buffer/editor options.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct EditorOptions {
    /// Number of spaces a tab counts for.
    pub tabstop: usize,
    /// Number of spaces used for autoindent.
    pub shiftwidth: usize,
    /// Use spaces instead of tabs.
    pub expandtab: bool,
    /// Copy indent from current line.
    pub autoindent: bool,
    /// Smart autoindenting.
    pub smartindent: bool,
    /// Maximum width for automatic line breaking.
    pub textwidth: usize,
    /// Wrap long lines.
    pub wrap: bool,
    /// Break at word boundaries.
    pub linebreak: bool,
    /// Show line numbers.
    pub number: bool,
    /// Show relative line numbers.
    pub relativenumber: bool,
    /// Highlight current line.
    pub cursorline: bool,
    /// Highlight current column.
    pub cursorcolumn: bool,
    /// Highlight columns.
    pub colorcolumn: Vec<usize>,
    /// Sign column mode.
    pub signcolumn: String,
    /// Enable folding.
    pub foldenable: bool,
    /// Conceal level.
    pub conceallevel: u8,
    /// Show whitespace characters.
    pub list: bool,
    /// Enable spell checking.
    pub spell: bool,
    /// Maximum number of undo steps.
    pub undolevels: isize,
    /// Clipboard integration mode.
    pub clipboard: String,
    /// Mouse support mode.
    pub mouse: String,
    /// Ignore case in search.
    pub ignorecase: bool,
    /// Smart case in search.
    pub smartcase: bool,
    /// Highlight search matches.
    pub hlsearch: bool,
    /// Incremental search.
    pub incsearch: bool,
    /// Show partial command.
    pub showcmd: bool,
    /// Show current mode.
    pub showmode: bool,
    /// Timeout for keymap sequences (ms).
    pub timeoutlen: u64,
    /// Idle time before triggering events (ms).
    pub updatetime: u64,
    /// Minimum lines above/below cursor.
    pub scrolloff: usize,
    /// Minimum columns left/right of cursor.
    pub sidescrolloff: usize,
    /// Use 24-bit colors.
    pub termguicolors: bool,
    /// Background color preference.
    pub background: String,
    /// Completion options.
    pub completeopt: Vec<String>,
    /// Command-line completion mode.
    pub wildmode: Vec<String>,
}

impl Default for EditorOptions {
    fn default() -> Self {
        Self {
            tabstop: 4,
            shiftwidth: 4,
            expandtab: true,
            autoindent: true,
            smartindent: true,
            textwidth: 0,
            wrap: false,
            linebreak: true,
            number: true,
            relativenumber: false,
            cursorline: true,
            cursorcolumn: false,
            colorcolumn: Vec::new(),
            signcolumn: "auto".to_string(),
            foldenable: true,
            conceallevel: 0,
            list: false,
            spell: false,
            undolevels: 1000,
            clipboard: "unnamedplus".to_string(),
            mouse: "a".to_string(),
            ignorecase: true,
            smartcase: true,
            hlsearch: true,
            incsearch: true,
            showcmd: true,
            showmode: true,
            timeoutlen: 300,
            updatetime: 300,
            scrolloff: 8,
            sidescrolloff: 8,
            termguicolors: true,
            background: "dark".to_string(),
            completeopt: vec!["menu".into(), "menuone".into(), "noselect".into()],
            wildmode: vec!["longest:full".into(), "full".into()],
        }
    }
}

/// A single keymap declaration.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct KeymapConfig {
    /// Target mode(s).
    pub mode: String,
    /// Key sequence.
    pub keys: String,
    /// Action command/keys/lua.
    pub action: String,
    /// Optional description.
    pub description: Option<String>,
    /// Suppress echo.
    pub silent: bool,
    /// Do not recursively map.
    pub noremap: bool,
    /// Do not wait for more input.
    pub nowait: bool,
}

/// Plugin source specification.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum PluginSource {
    /// Install from a git remote.
    Git {
        /// Repository URL.
        url: String,
        /// Branch or tag.
        branch: Option<String>,
    },
    /// Load from a local path.
    Local {
        /// Filesystem path.
        path: PathBuf,
    },
    /// Built into the editor.
    Builtin,
}

/// Plugin declaration.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PluginConfig {
    /// Plugin name.
    pub name: String,
    /// Installation source.
    pub source: PluginSource,
    /// Whether the plugin is enabled.
    pub enabled: bool,
    /// Plugin options.
    pub opts: HashMap<String, ConfigValue>,
}

/// LSP server configuration.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct LspServerConfig {
    /// Server name.
    pub name: String,
    /// Command to start the server.
    pub cmd: Vec<String>,
    /// Associated filetypes.
    pub filetypes: Vec<String>,
    /// Files/directories identifying the project root.
    pub root_markers: Vec<String>,
    /// Server-specific settings.
    pub settings: HashMap<String, ConfigValue>,
    /// Whether the server is enabled.
    pub enabled: bool,
}

/// Auto-command declaration.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct AutoCommandConfig {
    /// Trigger events.
    pub events: Vec<String>,
    /// File pattern.
    pub pattern: String,
    /// Command to run.
    pub command: String,
    /// Optional group name.
    pub group: Option<String>,
    /// Run only once.
    pub once: bool,
    /// Allow nested autocmds.
    pub nested: bool,
}

#[cfg(test)]
mod tests {
    use super::*;
    use quickcheck::{Arbitrary, quickcheck};

    impl Arbitrary for ConfigValue {
        fn arbitrary(g: &mut quickcheck::Gen) -> Self {
            fn arb_value(g: &mut quickcheck::Gen, depth: u8) -> ConfigValue {
                if depth == 0 {
                    match u8::arbitrary(g) % 3 {
                        0 => ConfigValue::Bool(bool::arbitrary(g)),
                        1 => ConfigValue::Int(i64::arbitrary(g)),
                        _ => ConfigValue::String(String::arbitrary(g)),
                    }
                } else {
                    match u8::arbitrary(g) % 5 {
                        0 => ConfigValue::Bool(bool::arbitrary(g)),
                        1 => ConfigValue::Int(i64::arbitrary(g)),
                        2 => ConfigValue::String(String::arbitrary(g)),
                        3 => {
                            let len = usize::arbitrary(g) % 4;
                            ConfigValue::List((0..len).map(|_| arb_value(g, depth - 1)).collect())
                        }
                        _ => {
                            let len = usize::arbitrary(g) % 4;
                            ConfigValue::Table(
                                (0..len)
                                    .map(|_| (String::arbitrary(g), arb_value(g, depth - 1)))
                                    .collect(),
                            )
                        }
                    }
                }
            }
            arb_value(g, 3)
        }
    }

    #[test]
    fn test_config_default_equivalent_to_new() {
        let a = Config::default();
        let b = Config::new();
        assert_eq!(a.options, b.options);
        assert_eq!(a.colorscheme, b.colorscheme);
        assert_eq!(a.keymaps, b.keymaps);
    }

    #[test]
    fn test_editor_options_default_invariants() {
        let opts = EditorOptions::default();
        assert!(opts.tabstop > 0);
        assert_eq!(opts.tabstop, opts.shiftwidth);
        assert!(opts.undolevels >= 0);
        assert!(!opts.completeopt.is_empty());
        assert!(!opts.wildmode.is_empty());
    }

    quickcheck! {
        fn config_value_equality_reflexive(v: ConfigValue) -> bool {
            v == v
        }
    }

    quickcheck! {
        fn config_clone_preserves_equality(v: ConfigValue) -> bool {
            v.clone() == v
        }
    }
}
