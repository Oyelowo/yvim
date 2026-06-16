//! Named register storage (a-z, A-Z append).

use std::collections::HashMap;

use crate::content::RegisterContent;

pub struct NamedRegisters {
    registers: HashMap<char, RegisterContent>,
}

impl Default for NamedRegisters {
    fn default() -> Self {
        Self::new()
    }
}

impl NamedRegisters {
    pub fn new() -> Self {
        Self {
            registers: HashMap::new(),
        }
    }

    pub fn get(&self, name: char) -> Option<&RegisterContent> {
        let lower = name.to_ascii_lowercase();
        self.registers.get(&lower)
    }

    pub fn get_owned(&self, name: char) -> Option<RegisterContent> {
        self.get(name).cloned()
    }

    pub fn set(&mut self, name: char, content: RegisterContent) {
        if name.is_ascii_uppercase() {
            let lower = name.to_ascii_lowercase();
            if let Some(existing) = self.registers.get_mut(&lower) {
                existing.append(&content);
            } else {
                self.registers.insert(lower, content);
            }
        } else {
            self.registers.insert(name, content);
        }
    }

    pub fn list(&self) -> Vec<(char, &RegisterContent)> {
        let mut regs: Vec<_> = self.registers.iter().map(|(&k, v)| (k, v)).collect();
        regs.sort_by_key(|&(k, _)| k);
        regs
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::types::RegisterType;

    #[test]
    fn test_named_get_set() {
        let mut regs = NamedRegisters::new();
        regs.set(
            'a',
            RegisterContent::from_str("alpha", RegisterType::Charwise),
        );
        assert_eq!(regs.get('a').unwrap().to_text(), "alpha");
    }

    #[test]
    fn test_named_uppercase_appends() {
        let mut regs = NamedRegisters::new();
        regs.set(
            'a',
            RegisterContent::from_str("alpha", RegisterType::Charwise),
        );
        regs.set(
            'A',
            RegisterContent::from_str("beta", RegisterType::Charwise),
        );
        assert_eq!(regs.get('a').unwrap().to_text(), "alphabeta");
    }

    #[test]
    fn test_named_uppercase_reads_lower() {
        let mut regs = NamedRegisters::new();
        regs.set(
            'a',
            RegisterContent::from_str("alpha", RegisterType::Charwise),
        );
        assert_eq!(regs.get('A').unwrap().to_text(), "alpha");
    }

    #[test]
    fn test_named_uppercase_creates_when_missing() {
        let mut regs = NamedRegisters::new();
        regs.set(
            'A',
            RegisterContent::from_str("alpha", RegisterType::Charwise),
        );
        assert_eq!(regs.get('a').unwrap().to_text(), "alpha");
        assert_eq!(regs.get('A').unwrap().to_text(), "alpha");
    }

    #[test]
    fn test_named_non_ascii_are_not_merged() {
        // Non-ASCII letters are not case-folded by `to_ascii_lowercase`, so
        // uppercase and lowercase variants are stored independently.
        let mut regs = NamedRegisters::new();
        regs.set(
            'é',
            RegisterContent::from_str("lower", RegisterType::Charwise),
        );
        regs.set(
            'É',
            RegisterContent::from_str("upper", RegisterType::Charwise),
        );
        assert_eq!(regs.get('é').unwrap().to_text(), "lower");
        assert_eq!(regs.get('É').unwrap().to_text(), "upper");
    }

    #[test]
    fn test_named_list_empty() {
        let regs = NamedRegisters::new();
        assert!(regs.list().is_empty());
    }

    #[test]
    fn test_named_list_sorted() {
        let mut regs = NamedRegisters::new();
        regs.set(
            'z',
            RegisterContent::from_str("zulu", RegisterType::Charwise),
        );
        regs.set(
            'a',
            RegisterContent::from_str("alpha", RegisterType::Charwise),
        );
        regs.set(
            'm',
            RegisterContent::from_str("middle", RegisterType::Charwise),
        );
        let keys: Vec<_> = regs.list().into_iter().map(|(k, _)| k).collect();
        assert_eq!(keys, vec!['a', 'm', 'z']);
    }

    #[test]
    fn test_named_get_owned_clones() {
        let mut regs = NamedRegisters::new();
        regs.set(
            'a',
            RegisterContent::from_str("alpha", RegisterType::Charwise),
        );
        let owned = regs.get_owned('a').unwrap();
        assert_eq!(owned.to_text(), "alpha");
    }

    #[test]
    fn test_named_get_missing_returns_none() {
        let regs = NamedRegisters::new();
        assert!(regs.get('a').is_none());
        assert!(regs.get_owned('a').is_none());
    }
}
