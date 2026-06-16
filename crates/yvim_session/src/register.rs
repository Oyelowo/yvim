//! Serializable register state.

use serde::{Deserialize, Serialize};

/// A saved register.
#[derive(Serialize, Deserialize, Debug, Clone, PartialEq, Eq)]
pub struct RegisterState {
    /// Register name character.
    pub name: char,
    /// Register contents (joined by newlines).
    pub content: String,
    /// Register type: `"charwise"`, `"linewise"`, or `"blockwise"`.
    pub reg_type: String,
    /// For blockwise registers, the width.
    pub block_width: Option<usize>,
}

impl From<&yvim_vim_registers::RegisterContent> for RegisterState {
    fn from(reg: &yvim_vim_registers::RegisterContent) -> Self {
        let (reg_type, block_width) = match reg.reg_type {
            yvim_vim_registers::RegisterType::Charwise => ("charwise".into(), None),
            yvim_vim_registers::RegisterType::Linewise => ("linewise".into(), None),
            yvim_vim_registers::RegisterType::Blockwise { width } => {
                ("blockwise".into(), Some(width))
            }
        };
        Self {
            name: '"', // default, caller should overwrite
            content: reg.to_text(),
            reg_type,
            block_width,
        }
    }
}

impl RegisterState {
    /// Convert this saved state back into register content.
    #[must_use]
    pub fn to_content(&self) -> yvim_vim_registers::RegisterContent {
        let reg_type = match self.reg_type.as_str() {
            "linewise" => yvim_vim_registers::RegisterType::Linewise,
            "blockwise" => yvim_vim_registers::RegisterType::Blockwise {
                width: self.block_width.unwrap_or(0),
            },
            _ => yvim_vim_registers::RegisterType::Charwise,
        };
        yvim_vim_registers::RegisterContent::from_str(&self.content, reg_type)
    }

    /// Apply this saved register to a register manager.
    pub fn apply_to(&self, manager: &mut yvim_vim_registers::RegisterManager) {
        manager.set(self.name, self.to_content());
    }
}

/// Collect all serializable registers from a register manager.
#[must_use]
pub fn collect_registers(manager: &yvim_vim_registers::RegisterManager) -> Vec<RegisterState> {
    let mut regs = Vec::new();

    regs.push(RegisterState {
        name: '"',
        content: manager.get_unnamed().to_text(),
        reg_type: register_type_name(manager.get_unnamed().reg_type),
        block_width: block_width(manager.get_unnamed().reg_type),
    });
    regs.push(RegisterState {
        name: '-',
        content: manager.get_small_delete().to_text(),
        reg_type: register_type_name(manager.get_small_delete().reg_type),
        block_width: block_width(manager.get_small_delete().reg_type),
    });

    for i in 0..=9 {
        if let Some(content) = manager.get_numbered(i) {
            regs.push(RegisterState {
                name: (b'0' + i as u8) as char,
                content: content.to_text(),
                reg_type: register_type_name(content.reg_type),
                block_width: block_width(content.reg_type),
            });
        }
    }

    for (name, content) in manager.list_named() {
        regs.push(RegisterState {
            name,
            content: content.to_text(),
            reg_type: register_type_name(content.reg_type),
            block_width: block_width(content.reg_type),
        });
    }

    for name in [':', '.', '%', '#', '=', '/', '*', '+'] {
        if let Some(content) = manager.get(name) {
            regs.push(RegisterState {
                name,
                content: content.to_text(),
                reg_type: register_type_name(content.reg_type),
                block_width: block_width(content.reg_type),
            });
        }
    }

    regs
}

fn register_type_name(reg_type: yvim_vim_registers::RegisterType) -> String {
    match reg_type {
        yvim_vim_registers::RegisterType::Charwise => "charwise".to_string(),
        yvim_vim_registers::RegisterType::Linewise => "linewise".to_string(),
        yvim_vim_registers::RegisterType::Blockwise { .. } => "blockwise".to_string(),
    }
}

fn block_width(reg_type: yvim_vim_registers::RegisterType) -> Option<usize> {
    match reg_type {
        yvim_vim_registers::RegisterType::Blockwise { width } => Some(width),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_register_state_to_content() {
        let state = RegisterState {
            name: 'a',
            content: "line1\nline2".to_string(),
            reg_type: "linewise".to_string(),
            block_width: None,
        };
        let content = state.to_content();
        assert_eq!(content.reg_type, yvim_vim_registers::RegisterType::Linewise);
        assert!(content.to_text().ends_with('\n'));
    }

    #[test]
    fn test_register_roundtrip() {
        let mut manager = yvim_vim_registers::RegisterManager::new();
        manager.set(
            'a',
            yvim_vim_registers::RegisterContent::from_str(
                "hello",
                yvim_vim_registers::RegisterType::Charwise,
            ),
        );
        manager.set(
            '"',
            yvim_vim_registers::RegisterContent::from_str(
                "unnamed",
                yvim_vim_registers::RegisterType::Charwise,
            ),
        );

        let states = collect_registers(&manager);
        assert!(states.iter().any(|r| r.name == 'a' && r.content == "hello"));
        assert!(
            states
                .iter()
                .any(|r| r.name == '"' && r.content == "unnamed")
        );

        let mut restored = yvim_vim_registers::RegisterManager::new();
        for state in states {
            state.apply_to(&mut restored);
        }
        assert_eq!(restored.get('a').unwrap().to_text(), "hello");
        assert_eq!(restored.get('"').unwrap().to_text(), "unnamed");
    }

    #[test]
    fn test_collect_registers_includes_all_kinds() {
        let mut manager = yvim_vim_registers::RegisterManager::new();
        manager.set_unnamed(
            yvim_vim_registers::RegisterContent::from_str(
                "unnamed",
                yvim_vim_registers::RegisterType::Charwise,
            ),
            false,
            false,
        );
        manager.set(
            '-',
            yvim_vim_registers::RegisterContent::from_str(
                "small",
                yvim_vim_registers::RegisterType::Charwise,
            ),
        );
        manager.push_numbered(
            yvim_vim_registers::RegisterContent::from_str(
                "zero",
                yvim_vim_registers::RegisterType::Linewise,
            ),
            true,
        );
        manager.set(
            'z',
            yvim_vim_registers::RegisterContent::from_str(
                "named",
                yvim_vim_registers::RegisterType::Charwise,
            ),
        );
        manager.set(
            ':',
            yvim_vim_registers::RegisterContent::from_str(
                "cmd",
                yvim_vim_registers::RegisterType::Charwise,
            ),
        );
        manager.set(
            '/',
            yvim_vim_registers::RegisterContent::from_str(
                "pattern",
                yvim_vim_registers::RegisterType::Charwise,
            ),
        );

        let states = collect_registers(&manager);
        let names: Vec<char> = states.iter().map(|r| r.name).collect();
        assert!(names.contains(&'"'));
        assert!(names.contains(&'-'));
        assert!(names.contains(&'0'));
        assert!(names.contains(&'z'));
        assert!(names.contains(&':'));
        assert!(names.contains(&'/'));
    }

    #[test]
    fn test_register_state_blockwise_width() {
        let state = RegisterState {
            name: 'b',
            content: "abc\ndef".to_string(),
            reg_type: "blockwise".to_string(),
            block_width: Some(3),
        };
        let content = state.to_content();
        assert_eq!(
            content.reg_type,
            yvim_vim_registers::RegisterType::Blockwise { width: 3 }
        );
    }

    #[test]
    fn test_register_state_unknown_type_defaults_charwise() {
        let state = RegisterState {
            name: 'c',
            content: "text".to_string(),
            reg_type: "not-a-type".to_string(),
            block_width: None,
        };
        let content = state.to_content();
        assert_eq!(content.reg_type, yvim_vim_registers::RegisterType::Charwise);
    }

    #[test]
    fn test_register_state_apply_overwrites() {
        let mut manager = yvim_vim_registers::RegisterManager::new();
        manager.set(
            'x',
            yvim_vim_registers::RegisterContent::from_str(
                "old",
                yvim_vim_registers::RegisterType::Charwise,
            ),
        );

        let state = RegisterState {
            name: 'x',
            content: "new".to_string(),
            reg_type: "charwise".to_string(),
            block_width: None,
        };
        state.apply_to(&mut manager);
        assert_eq!(manager.get('x').unwrap().to_text(), "new");
    }

    #[test]
    fn test_register_state_readonly_roundtrip() {
        let mut manager = yvim_vim_registers::RegisterManager::new();
        manager.set(
            '%',
            yvim_vim_registers::RegisterContent::from_str(
                "/file",
                yvim_vim_registers::RegisterType::Charwise,
            ),
        );
        manager.set(
            '=',
            yvim_vim_registers::RegisterContent::from_str(
                "expr",
                yvim_vim_registers::RegisterType::Charwise,
            ),
        );

        let states = collect_registers(&manager);
        let mut restored = yvim_vim_registers::RegisterManager::new();
        for state in states {
            state.apply_to(&mut restored);
        }

        assert_eq!(restored.get('%').unwrap().to_text(), "/file");
        assert_eq!(restored.get('=').unwrap().to_text(), "expr");
    }

    #[test]
    fn test_register_state_serde_roundtrip() {
        fn prop(state: RegisterState) -> bool {
            let json = serde_json::to_string(&state).unwrap();
            let restored: RegisterState = serde_json::from_str(&json).unwrap();
            state == restored
        }
        quickcheck::quickcheck(prop as fn(RegisterState) -> bool);
    }
}
