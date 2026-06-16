//! Configuration loading and option parsing.

use std::path::PathBuf;

use crate::error::ConfigError;
use crate::keymap_parser::parse_keymap_line;
use crate::types::{Config, ConfigValue};
use crate::value::{
    parse_bool, parse_csv_strings, parse_csv_usize, parse_isize, parse_u8, parse_u64, parse_usize,
    strip_lua_value,
};

impl Config {
    /// Load configuration from a Lua file.
    ///
    /// Returns a default config if the file does not exist.
    pub fn load_from_file(path: impl Into<PathBuf>) -> Result<Self, ConfigError> {
        let path = path.into();
        if !path.exists() {
            return Ok(Self::new());
        }
        let content = std::fs::read_to_string(&path)?;
        Self::from_lua(&content)
    }

    /// Parse a Lua-like configuration string.
    pub fn from_lua(content: &str) -> Result<Self, ConfigError> {
        let mut config = Self::new();
        for line in content.lines() {
            let line = line.trim();
            if line.is_empty() || line.starts_with("--") {
                continue;
            }

            if let Some(rest) = line.strip_prefix("vim.opt.") {
                if let Some(eq) = rest.find('=') {
                    let key = rest[..eq].trim();
                    let raw = rest[eq + 1..].trim();
                    let val = strip_lua_value(raw);
                    config.set_opt(key, val)?;
                }
            } else if line.starts_with("vim.keymap.set(") {
                if let Some(km) = parse_keymap_line(line) {
                    config.keymaps.push(km);
                }
            } else if let Some(rest) = line.strip_prefix("vim.g.")
                && let Some(eq) = rest.find('=')
            {
                let key = rest[..eq].trim();
                let raw = rest[eq + 1..].trim();
                let value = crate::value::parse_value(raw)?;
                config.user_settings.insert(key.to_string(), value);
            }
        }
        Ok(config)
    }

    /// Set an editor option from a string value.
    ///
    /// # Errors
    ///
    /// Returns [`ConfigError::Parse`] if the value cannot be parsed for the
    /// requested option type.
    pub fn set_opt(&mut self, key: &str, val: &str) -> Result<(), ConfigError> {
        let val = val.trim();
        match key {
            "tabstop" | "shiftwidth" | "textwidth" | "scrolloff" | "sidescrolloff" => {
                let n = parse_usize(val, key)?;
                match key {
                    "tabstop" => self.options.tabstop = n,
                    "shiftwidth" => self.options.shiftwidth = n,
                    "textwidth" => self.options.textwidth = n,
                    "scrolloff" => self.options.scrolloff = n,
                    "sidescrolloff" => self.options.sidescrolloff = n,
                    _ => {}
                }
            }
            "timeoutlen" | "updatetime" => {
                let n = parse_u64(val, key)?;
                match key {
                    "timeoutlen" => self.options.timeoutlen = n,
                    "updatetime" => self.options.updatetime = n,
                    _ => {}
                }
            }
            "undolevels" => self.options.undolevels = parse_isize(val, key)?,
            "conceallevel" => self.options.conceallevel = parse_u8(val, key)?,
            "expandtab" | "autoindent" | "smartindent" | "wrap" | "linebreak" | "number"
            | "relativenumber" | "cursorline" | "cursorcolumn" | "foldenable" | "list"
            | "spell" | "ignorecase" | "smartcase" | "hlsearch" | "incsearch" | "showcmd"
            | "showmode" | "termguicolors" => {
                let b = parse_bool(val, key)?;
                match key {
                    "expandtab" => self.options.expandtab = b,
                    "autoindent" => self.options.autoindent = b,
                    "smartindent" => self.options.smartindent = b,
                    "wrap" => self.options.wrap = b,
                    "linebreak" => self.options.linebreak = b,
                    "number" => self.options.number = b,
                    "relativenumber" => self.options.relativenumber = b,
                    "cursorline" => self.options.cursorline = b,
                    "cursorcolumn" => self.options.cursorcolumn = b,
                    "foldenable" => self.options.foldenable = b,
                    "list" => self.options.list = b,
                    "spell" => self.options.spell = b,
                    "ignorecase" => self.options.ignorecase = b,
                    "smartcase" => self.options.smartcase = b,
                    "hlsearch" => self.options.hlsearch = b,
                    "incsearch" => self.options.incsearch = b,
                    "showcmd" => self.options.showcmd = b,
                    "showmode" => self.options.showmode = b,
                    "termguicolors" => self.options.termguicolors = b,
                    _ => {}
                }
            }
            "background" => self.options.background = val.to_string(),
            "clipboard" => self.options.clipboard = val.to_string(),
            "mouse" => self.options.mouse = val.to_string(),
            "signcolumn" => self.options.signcolumn = val.to_string(),
            "colorscheme" => self.colorscheme = val.to_string(),
            "colorcolumn" => self.options.colorcolumn = parse_csv_usize(val, key)?,
            "completeopt" => self.options.completeopt = parse_csv_strings(val),
            "wildmode" => self.options.wildmode = parse_csv_strings(val),
            _ => {
                self.user_settings
                    .insert(key.to_string(), ConfigValue::String(val.to_string()));
            }
        }
        Ok(())
    }

    /// Get a user setting by key.
    pub fn get(&self, key: &str) -> Option<&ConfigValue> {
        self.user_settings.get(key)
    }

    /// Set a user setting.
    pub fn set(&mut self, key: impl Into<String>, value: ConfigValue) {
        self.user_settings.insert(key.into(), value);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use quickcheck::quickcheck;

    #[test]
    fn test_parse_lua_config() {
        let lua = r#"
            vim.opt.tabstop = 2
            vim.opt.number = true
            vim.opt.background = "light"
        "#;
        let c = Config::from_lua(lua).unwrap();
        assert_eq!(c.options.tabstop, 2);
        assert!(c.options.number);
        assert_eq!(c.options.background, "light");
    }

    #[test]
    fn test_set_opt_invalid_number() {
        let mut c = Config::new();
        assert!(c.set_opt("tabstop", "not_a_number").is_err());
        assert_eq!(c.options.tabstop, 4);
    }

    #[test]
    fn test_set_opt_boolean_variants() {
        let mut c = Config::new();
        c.set_opt("number", "1").unwrap();
        assert!(c.options.number);
        c.set_opt("number", "yes").unwrap();
        assert!(c.options.number);
        c.set_opt("number", "false").unwrap();
        assert!(!c.options.number);
    }

    #[test]
    fn test_set_opt_invalid_boolean() {
        let mut c = Config::new();
        assert!(c.set_opt("number", "maybe").is_err());
    }

    #[test]
    fn test_set_opt_unknown_key() {
        let mut c = Config::new();
        c.set_opt("custom_setting", "hello").unwrap();
        assert_eq!(
            c.get("custom_setting"),
            Some(&ConfigValue::String("hello".into()))
        );
    }

    #[test]
    fn test_user_settings() {
        let mut c = Config::new();
        c.set("my_key", ConfigValue::Int(42));
        c.set("my_bool", ConfigValue::Bool(true));
        assert_eq!(c.get("my_key"), Some(&ConfigValue::Int(42)));
        assert_eq!(c.get("my_bool"), Some(&ConfigValue::Bool(true)));
        assert_eq!(c.get("missing"), None);
    }

    #[test]
    fn test_load_from_missing_file() {
        let c = Config::load_from_file("/nonexistent/path/12345/config.lua").unwrap();
        assert_eq!(c.options.tabstop, 4);
    }

    #[test]
    fn test_parse_completeopt_and_colorcolumn() {
        let mut c = Config::new();
        c.set_opt("completeopt", "menu,menuone,noselect").unwrap();
        c.set_opt("colorcolumn", "80,120").unwrap();
        assert_eq!(c.options.completeopt, vec!["menu", "menuone", "noselect"]);
        assert_eq!(c.options.colorcolumn, vec![80, 120]);
    }

    #[test]
    fn test_load_from_existing_file() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("init.lua");
        std::fs::write(&path, "vim.opt.tabstop = 2\nvim.opt.number = false\n").unwrap();
        let c = Config::load_from_file(&path).unwrap();
        assert_eq!(c.options.tabstop, 2);
        assert!(!c.options.number);
    }

    #[test]
    fn test_from_lua_with_comments_and_blank_lines() {
        let lua = r#"
            -- this is a comment
            vim.opt.tabstop = 8

            -- another comment
            vim.opt.wrap = true
        "#;
        let c = Config::from_lua(lua).unwrap();
        assert_eq!(c.options.tabstop, 8);
        assert!(c.options.wrap);
    }

    #[test]
    fn test_from_lua_with_vim_g() {
        let lua = r#"
            vim.g.mapleader = " "
            vim.g.loaded_netrw = 1
            vim.g.my_flag = false
        "#;
        let c = Config::from_lua(lua).unwrap();
        assert_eq!(c.get("mapleader"), Some(&ConfigValue::String(" ".into())));
        assert_eq!(c.get("loaded_netrw"), Some(&ConfigValue::Int(1)));
        assert_eq!(c.get("my_flag"), Some(&ConfigValue::Bool(false)));
    }

    #[test]
    fn test_from_lua_with_multiple_keymaps() {
        let lua = r#"
            vim.keymap.set("n", "gd", "lua vim.lsp.buf.definition()")
            vim.keymap.set("i", "<C-s>", "<cmd>w<cr>", { desc = "Save", silent = true })
        "#;
        let c = Config::from_lua(lua).unwrap();
        assert_eq!(c.keymaps.len(), 2);
        assert_eq!(c.keymaps[0].mode, "n");
        assert_eq!(c.keymaps[1].description, Some("Save".into()));
    }

    #[test]
    fn test_from_lua_invalid_opt_line_ignored() {
        // Missing '=' means it should be skipped without error.
        let lua = "vim.opt.tabstop\n";
        let c = Config::from_lua(lua).unwrap();
        assert_eq!(c.options.tabstop, 4);
    }

    #[test]
    fn test_set_opt_all_bool_options() {
        let mut c = Config::new();
        let bools = [
            "expandtab",
            "autoindent",
            "smartindent",
            "wrap",
            "linebreak",
            "number",
            "relativenumber",
            "cursorline",
            "cursorcolumn",
            "foldenable",
            "list",
            "spell",
            "ignorecase",
            "smartcase",
            "hlsearch",
            "incsearch",
            "showcmd",
            "showmode",
            "termguicolors",
        ];
        for key in bools {
            c.set_opt(key, "true").unwrap();
            c.set_opt(key, "false").unwrap();
            c.set_opt(key, "1").unwrap();
            c.set_opt(key, "0").unwrap();
        }
        // Each bool option was exercised; final value for each is false.
        assert!(!c.options.expandtab);
        assert!(!c.options.wrap);
    }

    #[test]
    fn test_set_opt_all_usize_options() {
        let mut c = Config::new();
        c.set_opt("tabstop", "2").unwrap();
        c.set_opt("shiftwidth", "2").unwrap();
        c.set_opt("textwidth", "80").unwrap();
        c.set_opt("scrolloff", "5").unwrap();
        c.set_opt("sidescrolloff", "10").unwrap();
        assert_eq!(c.options.tabstop, 2);
        assert_eq!(c.options.shiftwidth, 2);
        assert_eq!(c.options.textwidth, 80);
        assert_eq!(c.options.scrolloff, 5);
        assert_eq!(c.options.sidescrolloff, 10);
    }

    #[test]
    fn test_set_opt_all_u64_options() {
        let mut c = Config::new();
        c.set_opt("timeoutlen", "500").unwrap();
        c.set_opt("updatetime", "1000").unwrap();
        assert_eq!(c.options.timeoutlen, 500);
        assert_eq!(c.options.updatetime, 1000);
    }

    #[test]
    fn test_set_opt_conceallevel_and_undolevels() {
        let mut c = Config::new();
        c.set_opt("conceallevel", "2").unwrap();
        c.set_opt("undolevels", "-1").unwrap();
        assert_eq!(c.options.conceallevel, 2);
        assert_eq!(c.options.undolevels, -1);
    }

    #[test]
    fn test_set_opt_string_options() {
        let mut c = Config::new();
        c.set_opt("background", "light").unwrap();
        c.set_opt("clipboard", "unnamed").unwrap();
        c.set_opt("mouse", "nvi").unwrap();
        c.set_opt("signcolumn", "yes").unwrap();
        c.set_opt("colorscheme", "gruvbox").unwrap();
        assert_eq!(c.options.background, "light");
        assert_eq!(c.options.clipboard, "unnamed");
        assert_eq!(c.options.mouse, "nvi");
        assert_eq!(c.options.signcolumn, "yes");
        assert_eq!(c.colorscheme, "gruvbox");
    }

    #[test]
    fn test_set_opt_negative_usize_rejected() {
        let mut c = Config::new();
        assert!(c.set_opt("tabstop", "-1").is_err());
        assert_eq!(c.options.tabstop, 4);
    }

    #[test]
    fn test_set_opt_conceallevel_out_of_range() {
        let mut c = Config::new();
        assert!(c.set_opt("conceallevel", "256").is_err());
        assert!(c.set_opt("conceallevel", "-1").is_err());
        assert_eq!(c.options.conceallevel, 0);
    }

    #[test]
    fn test_set_opt_override() {
        let mut c = Config::new();
        c.set_opt("tabstop", "2").unwrap();
        c.set_opt("tabstop", "8").unwrap();
        assert_eq!(c.options.tabstop, 8);
    }

    #[test]
    fn test_get_set_override() {
        let mut c = Config::new();
        c.set("key", ConfigValue::Int(1));
        assert_eq!(c.get("key"), Some(&ConfigValue::Int(1)));
        c.set("key", ConfigValue::Int(2));
        assert_eq!(c.get("key"), Some(&ConfigValue::Int(2)));
    }

    quickcheck! {
        fn set_opt_usize_roundtrip(key: String, n: usize) -> bool {
            let mut c = Config::new();
            match key.as_str() {
                "tabstop" | "shiftwidth" | "textwidth" | "scrolloff" | "sidescrolloff" => {
                    c.set_opt(&key, &n.to_string()).unwrap();
                    let actual = match key.as_str() {
                        "tabstop" => c.options.tabstop,
                        "shiftwidth" => c.options.shiftwidth,
                        "textwidth" => c.options.textwidth,
                        "scrolloff" => c.options.scrolloff,
                        "sidescrolloff" => c.options.sidescrolloff,
                        _ => unreachable!(),
                    };
                    actual == n
                }
                _ => true, // skip irrelevant keys
            }
        }
    }
}
