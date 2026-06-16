//! yvim_config — Configuration system with Lua support.

pub mod error;
pub mod loader;
pub mod types;

pub(crate) mod keymap_parser;
pub(crate) mod value;

pub use error::ConfigError;
pub use types::Config;
pub use types::{
    AutoCommandConfig, ConfigValue, EditorOptions, KeymapConfig, LspServerConfig, PluginConfig,
    PluginSource,
};

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::HashMap;

    #[test]
    fn test_default_config() {
        let c = Config::new();
        assert_eq!(c.options.tabstop, 4);
        assert!(c.options.expandtab);
    }

    #[test]
    fn test_config_value_variants() {
        let v1 = ConfigValue::Bool(true);
        let v2 = ConfigValue::Int(-5);
        let v3 = ConfigValue::String("test".into());
        let v4 = ConfigValue::List(vec![ConfigValue::Int(1), ConfigValue::Int(2)]);
        let mut map = HashMap::new();
        map.insert("a".into(), ConfigValue::Bool(false));
        let v5 = ConfigValue::Table(map);

        assert_ne!(v1, v2);
        assert_eq!(v1, ConfigValue::Bool(true));
        assert_eq!(v3, ConfigValue::String("test".into()));
        assert_eq!(v4.clone(), v4);
        assert_eq!(v5.clone(), v5);
    }

    #[test]
    fn test_editor_options_default() {
        let opts = EditorOptions::default();
        assert_eq!(opts.tabstop, 4);
        assert_eq!(opts.shiftwidth, 4);
        assert!(opts.expandtab);
        assert!(opts.autoindent);
        assert!(opts.smartindent);
        assert_eq!(opts.textwidth, 0);
        assert!(!opts.wrap);
        assert!(opts.linebreak);
        assert!(opts.number);
        assert!(!opts.relativenumber);
        assert!(opts.cursorline);
        assert!(!opts.cursorcolumn);
        assert!(opts.foldenable);
        assert_eq!(opts.conceallevel, 0);
        assert!(!opts.list);
        assert!(!opts.spell);
        assert_eq!(opts.undolevels, 1000);
        assert_eq!(opts.clipboard, "unnamedplus");
        assert_eq!(opts.mouse, "a");
        assert!(opts.ignorecase);
        assert!(opts.smartcase);
        assert!(opts.hlsearch);
        assert!(opts.incsearch);
        assert!(opts.showcmd);
        assert!(opts.showmode);
        assert_eq!(opts.timeoutlen, 300);
        assert_eq!(opts.updatetime, 300);
        assert_eq!(opts.scrolloff, 8);
        assert_eq!(opts.sidescrolloff, 8);
        assert!(opts.termguicolors);
        assert_eq!(opts.background, "dark");
        assert_eq!(opts.completeopt, vec!["menu", "menuone", "noselect"]);
        assert_eq!(opts.wildmode, vec!["longest:full", "full"]);
    }

    #[test]
    fn test_config_error_display() {
        let e = ConfigError::Parse("bad syntax".into());
        assert_eq!(e.to_string(), "Parse error: bad syntax");
        let e2 = ConfigError::Io("not found".into());
        assert_eq!(e2.to_string(), "IO error: not found");
    }

    #[test]
    fn test_config_clone() {
        let c1 = Config::new();
        let c2 = c1.clone();
        assert_eq!(c1.options.tabstop, c2.options.tabstop);
        assert_eq!(c1.colorscheme, c2.colorscheme);
    }

    #[test]
    fn test_keymap_config() {
        let km = KeymapConfig {
            mode: "n".into(),
            keys: "gd".into(),
            action: "lua vim.lsp.buf.definition()".into(),
            description: Some("Go to definition".into()),
            silent: false,
            noremap: true,
            nowait: false,
        };
        assert!(km.noremap);
        assert!(!km.nowait);
    }

    #[test]
    fn test_plugin_config() {
        let p = PluginConfig {
            name: "telescope".into(),
            source: PluginSource::Git {
                url: "https://github.com/nvim-telescope/telescope.nvim".into(),
                branch: Some("main".into()),
            },
            enabled: true,
            opts: HashMap::new(),
        };
        assert!(p.enabled);
        assert!(matches!(p.source, PluginSource::Git { .. }));
    }

    #[test]
    fn test_lsp_server_config() {
        let lsp = LspServerConfig {
            name: "rust-analyzer".into(),
            cmd: vec!["rust-analyzer".into()],
            filetypes: vec!["rust".into()],
            root_markers: vec!["Cargo.toml".into()],
            settings: HashMap::new(),
            enabled: true,
        };
        assert_eq!(lsp.filetypes[0], "rust");
    }

    #[test]
    fn test_auto_command_config() {
        let ac = AutoCommandConfig {
            events: vec!["BufWritePre".into()],
            pattern: "*.rs".into(),
            command: "lua vim.lsp.buf.format()".into(),
            group: Some("lsp".into()),
            once: false,
            nested: false,
        };
        assert!(!ac.once);
        assert!(!ac.nested);
    }
}
