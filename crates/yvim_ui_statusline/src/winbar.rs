//! Winbar / breadcrumb navigation component.

/// Winbar state holding document symbol breadcrumbs.
pub struct Winbar {
    pub symbols: Vec<WinbarSymbol>,
}

/// A single symbol in the breadcrumb trail.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct WinbarSymbol {
    pub name: String,
    pub kind: String,
    pub icon: char,
}

impl Winbar {
    /// Create an empty winbar.
    pub fn new() -> Self {
        Self {
            symbols: Vec::new(),
        }
    }

    /// Render the winbar to a string.
    pub fn render(&self, _width: usize) -> String {
        self.symbols
            .iter()
            .map(|s| format!("{} {}", s.icon, s.name))
            .collect::<Vec<_>>()
            .join(" > ")
    }
}

impl Default for Winbar {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_winbar_render() {
        let mut wb = Winbar::new();
        wb.symbols.push(WinbarSymbol {
            name: "crate".into(),
            kind: "module".into(),
            icon: '📦',
        });
        wb.symbols.push(WinbarSymbol {
            name: "foo".into(),
            kind: "function".into(),
            icon: 'ƒ',
        });
        assert_eq!(wb.render(80), "📦 crate > ƒ foo");
    }

    #[test]
    fn test_winbar_empty() {
        let wb = Winbar::new();
        assert_eq!(wb.render(80), "");
    }

    #[test]
    fn test_winbar_default_is_empty() {
        let wb: Winbar = Default::default();
        assert!(wb.symbols.is_empty());
    }

    #[test]
    fn test_winbar_multiple_symbols() {
        let mut wb = Winbar::new();
        wb.symbols.push(WinbarSymbol {
            name: "mod".into(),
            kind: "module".into(),
            icon: '📦',
        });
        wb.symbols.push(WinbarSymbol {
            name: "bar".into(),
            kind: "function".into(),
            icon: 'ƒ',
        });
        wb.symbols.push(WinbarSymbol {
            name: "baz".into(),
            kind: "struct".into(),
            icon: '⊞',
        });
        assert_eq!(wb.render(200), "📦 mod > ƒ bar > ⊞ baz");
    }

    #[test]
    fn test_winbar_ignores_width_parameter() {
        // Current implementation does not truncate; ensure behavior is stable.
        let mut wb = Winbar::new();
        wb.symbols.push(WinbarSymbol {
            name: "very_long_symbol_name".into(),
            kind: "function".into(),
            icon: 'ƒ',
        });
        let rendered = wb.render(5);
        assert_eq!(rendered, "ƒ very_long_symbol_name");
    }

    #[test]
    fn test_winbar_unicode_names() {
        let mut wb = Winbar::new();
        wb.symbols.push(WinbarSymbol {
            name: "日本語".into(),
            kind: "function".into(),
            icon: 'ƒ',
        });
        assert_eq!(wb.render(80), "ƒ 日本語");
    }

    #[test]
    fn test_winbar_empty_name() {
        let mut wb = Winbar::new();
        wb.symbols.push(WinbarSymbol {
            name: "".into(),
            kind: "module".into(),
            icon: '📦',
        });
        assert_eq!(wb.render(80), "📦 ");
    }

    #[test]
    fn test_winbar_symbol_equality() {
        let a = WinbarSymbol {
            name: "foo".into(),
            kind: "function".into(),
            icon: 'ƒ',
        };
        let b = WinbarSymbol {
            name: "foo".into(),
            kind: "function".into(),
            icon: 'ƒ',
        };
        assert_eq!(a, b);
    }
}
