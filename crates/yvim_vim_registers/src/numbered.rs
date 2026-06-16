//! Numbered register storage (0-9).

use crate::content::RegisterContent;

pub struct NumberedRegisters {
    registers: [RegisterContent; 10],
}

impl Default for NumberedRegisters {
    fn default() -> Self {
        Self::new()
    }
}

impl NumberedRegisters {
    pub fn new() -> Self {
        Self {
            registers: std::array::from_fn(|_| RegisterContent::empty()),
        }
    }

    pub fn get(&self, idx: usize) -> Option<&RegisterContent> {
        self.registers.get(idx)
    }

    pub fn set(&mut self, idx: usize, content: RegisterContent) {
        if let Some(slot) = self.registers.get_mut(idx) {
            *slot = content;
        }
    }

    /// Push a deletion or yank into the numbered history.
    ///
    /// Yanks are stored only in register 0. Deletions shift registers 1-9 up
    /// (1->2, ... 8->9) and place the new content in register 1, matching Vim's
    /// numbered register semantics.
    pub fn push(&mut self, content: RegisterContent, is_yank: bool) {
        if is_yank {
            self.registers[0] = content;
        } else {
            for i in (2..=9).rev() {
                self.registers[i] = self.registers[i - 1].clone();
            }
            self.registers[1] = content;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::types::RegisterType;

    #[test]
    fn test_push_delete() {
        let mut regs = NumberedRegisters::new();
        regs.push(
            RegisterContent::from_str("first", RegisterType::Charwise),
            false,
        );
        regs.push(
            RegisterContent::from_str("second", RegisterType::Charwise),
            false,
        );
        assert_eq!(regs.get(1).unwrap().to_text(), "second");
        assert_eq!(regs.get(2).unwrap().to_text(), "first");
    }

    #[test]
    fn test_push_yank() {
        let mut regs = NumberedRegisters::new();
        regs.push(
            RegisterContent::from_str("yank", RegisterType::Charwise),
            true,
        );
        assert_eq!(regs.get(0).unwrap().to_text(), "yank");
        // Yanks do not rotate the delete history.
        assert!(regs.get(1).unwrap().is_empty());
    }

    #[test]
    fn test_yank_does_not_overwrite_delete_history() {
        let mut regs = NumberedRegisters::new();
        regs.push(
            RegisterContent::from_str("delete", RegisterType::Charwise),
            false,
        );
        regs.push(
            RegisterContent::from_str("yank", RegisterType::Charwise),
            true,
        );
        assert_eq!(regs.get(0).unwrap().to_text(), "yank");
        assert_eq!(regs.get(1).unwrap().to_text(), "delete");
    }

    #[test]
    fn test_push_delete_rotates_full_history() {
        let mut regs = NumberedRegisters::new();
        for i in 1..=10 {
            regs.push(
                RegisterContent::from_str(&format!("delete{i}"), RegisterType::Charwise),
                false,
            );
        }
        // Registers 1-9 contain the 9 most recent deletions, oldest at 9.
        assert_eq!(regs.get(1).unwrap().to_text(), "delete10");
        assert_eq!(regs.get(2).unwrap().to_text(), "delete9");
        assert_eq!(regs.get(9).unwrap().to_text(), "delete2");
        // The first deletion was pushed out of history.
        assert!(regs.get(0).unwrap().is_empty());
    }

    #[test]
    fn test_get_out_of_bounds() {
        let regs = NumberedRegisters::new();
        assert!(regs.get(10).is_none());
        assert!(regs.get(usize::MAX).is_none());
    }

    #[test]
    fn test_set_out_of_bounds_is_noop() {
        let mut regs = NumberedRegisters::new();
        regs.set(
            10,
            RegisterContent::from_str("ignored", RegisterType::Charwise),
        );
        for i in 0..=9 {
            assert!(regs.get(i).unwrap().is_empty());
        }
    }

    #[test]
    fn test_set_zero_directly() {
        let mut regs = NumberedRegisters::new();
        regs.set(
            0,
            RegisterContent::from_str("direct", RegisterType::Charwise),
        );
        assert_eq!(regs.get(0).unwrap().to_text(), "direct");
    }

    #[test]
    fn test_delete_after_yank_does_not_erase_yank_zero() {
        let mut regs = NumberedRegisters::new();
        regs.push(
            RegisterContent::from_str("yank", RegisterType::Charwise),
            true,
        );
        regs.push(
            RegisterContent::from_str("delete", RegisterType::Charwise),
            false,
        );
        assert_eq!(regs.get(0).unwrap().to_text(), "yank");
        assert_eq!(regs.get(1).unwrap().to_text(), "delete");
    }
}
